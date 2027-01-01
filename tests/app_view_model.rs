//! View-model tests for the GUI: derivations, routing, skills, and intents.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eso_weave::app::{
    app_state_label, auto_potion_view, beacon_light, beacon_primary_action, beacon_signal_line,
    combat_view, dashboard_layout, default_delay_for, effective_dashboard_layout, fishing_label,
    life_state_view, menu_view, modal_extent, movement_view, override_edit_for, quickslot_view,
    resource_view, resource_view_with_watch, roll_dodge_view, route_game_observation,
    route_reader_event, route_reader_observation, route_reader_safety_gate, skill_rows,
    status_line_app, status_line_beacon, status_line_fishing, travel_state_view, ultimate_view,
    ultimate_view_for_world, uninstall_enabled, weapon_bar_view, world_state_view, AppModel,
    BeaconCondition, BeaconPrimaryAction, DashboardLayout, ResourcePresentation, SkillEdit,
    StatusRole, UiIntent, UltimatePresentation,
};
use eso_weave::beacon::{self, BeaconPrefs, Environment};
use eso_weave::config::{LevelName, LoggingPrefs, Settings};
use eso_weave::fishing::{
    FishingConfig, FishingController, FishingState, MockFishingSink, StopReason,
};
use eso_weave::game::{
    FocusObservation, GameState, Presence, ProcessObservation, SurfaceObservation,
};
use eso_weave::input::bindings::BindingTable;
use eso_weave::input::{
    InputEngine, KeyboardControl, ModifierSet, NativeAction, NativeBindingSet, NativeBindingState,
    NativeChord, NativeControl,
};
use eso_weave::logging;
use eso_weave::pixelbus::{
    ActiveBar, BlockSamples, BusLayout, CombatSignal, LayoutState, LifeState, LiveReaderConfig,
    MenuSurface, MovementSignal, PixelBusEvent, PixelBusReader, QuickslotClassification,
    QuickslotNonPotionKind, QuickslotPotionAvailability, QuickslotState,
    QuickslotUnavailableReason, ReaderConfig, ResourceLevel, ResourceSet, Rgb, RollDodgeState,
    SlotCooldown, TravelState, UltimateTelemetry, UltimateValue, WeaponBarSignal, WeaponClass,
    WorldState,
};
use eso_weave::weave::{LatencyConfig, WeaveConfig, WeaveEngine, WeaveType};

use eso_weave::potion::{
    AutoPotionResource, AutoPotionState, BlockReason, DormantReason, ResourceWatch, TriggerCause,
};

#[test]
fn ultimate_view_selects_exact_active_bar_cost_and_readiness() {
    let telemetry = UltimateTelemetry {
        current: UltimateValue::Points(185),
        maximum: UltimateValue::Points(500),
        front_cost: UltimateValue::Points(200),
        back_cost: UltimateValue::Points(125),
    };
    let front = ultimate_view(telemetry, ActiveBar::Front);
    assert_eq!(front.text, "185/500");
    assert_eq!(front.active_cost, Some(200));
    assert_eq!(front.ready, Some(false));
    assert_eq!(front.threshold_fraction(), Some(0.4));

    let back = ultimate_view(telemetry, ActiveBar::Back);
    assert_eq!(back.active_cost, Some(125));
    assert_eq!(back.ready, Some(true));
    assert!(back.accessibility.ends_with("Ready"));

    let unknown = ultimate_view(telemetry, ActiveBar::Unknown);
    assert_eq!(unknown.active_cost, None);
    assert_eq!(unknown.ready, None);
}

#[test]
fn fragcap_applies_to_the_worker_before_the_settings_flush() {
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 120);
    let control = eso_weave::fragcap::Control::default();
    harness.model.attach_fragcap(control.clone());
    let mut form = harness.model.settings_form();
    form.fragcap_enabled = true;
    assert_eq!(control.status().label(), "Off");
    let before = harness.model.current_session_state();
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert_eq!(control.status().label(), "Waiting");
    assert_eq!(harness.model.current_session_state(), before);
    let saved = harness
        .model
        .maybe_flush(Instant::now() + Duration::from_secs(1));
    assert!(saved.wrote && saved.notify);
    assert!(
        eso_weave::config::load(root.path())
            .settings
            .fragcap_enabled
    );

    let mut form = harness.model.settings_form();
    form.fragcap_enabled = false;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert_eq!(control.status().label(), "Off");
    assert_eq!(harness.model.current_session_state(), before);
    harness.model.flush_session_now();
    assert!(
        !eso_weave::config::load(root.path())
            .settings
            .fragcap_enabled
    );
}

#[test]
fn fishing_departure_preference_is_saved_independently_of_the_feed() {
    let root = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(root.path());
    let control = eso_weave::fragcap::Control::default();
    model.attach_fragcap(control.clone());
    let mut form = model.settings_form();
    assert!(!form.fishing.stop_on_departure);
    model.apply_intent(UiIntent::SetFishing(true));
    form.fishing.stop_on_departure = true;
    model.apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert!(model.runtime_fishing_config().stop_on_departure);
    assert_eq!(control.status(), eso_weave::fragcap::Status::Off);
    assert!(!model.fishing_on());
    assert_eq!(
        model.view().fishing_line.state_text,
        "Idle (settings changed)"
    );

    model.apply_intent(UiIntent::SetFishing(true));
    for enabled in [true, false] {
        let mut form = model.settings_form();
        form.fragcap_enabled = enabled;
        model.apply_intent(UiIntent::ApplySettings(Box::new(form)));
        assert!(model.fishing_on());
        assert!(model.runtime_fishing_config().stop_on_departure);
    }
    assert!(
        model
            .maybe_flush(Instant::now() + Duration::from_secs(1))
            .wrote
    );
    let saved = eso_weave::config::load(root.path()).settings;
    assert_eq!(saved.fishing["stop_on_departure"], true);
    assert!(!saved.fragcap_enabled);
    assert!(
        reconstruct(saved, root.path())
            .settings_form()
            .fishing
            .stop_on_departure
    );
}

#[test]
fn fishing_departure_explains_why_the_player_can_start_again() {
    let reason = Some(StopReason::LeftFishingSpot);
    let line = status_line_fishing(FishingState::Disabled, reason);
    assert_eq!(line.state_text, "Idle (left fishing spot)");
    assert_eq!(line.role, StatusRole::Warning);
    let label = fishing_label(FishingState::Disabled, reason);
    assert_eq!(label.indicator, line.state_text);
    assert_eq!(label.button, "Go Fish");
}

#[test]
fn fragcap_startup_uses_the_persisted_preference_without_the_api_server() {
    let root = tempfile::tempdir().unwrap();
    let settings = Settings {
        fragcap_enabled: true,
        ..Settings::default()
    };
    eso_weave::config::save(root.path(), &settings).unwrap();
    let mut model = reconstruct(eso_weave::config::load(root.path()).settings, root.path());
    let control = eso_weave::fragcap::Control::default();
    model.attach_fragcap(control.clone());
    assert_eq!(control.status().label(), "Waiting");
    assert!(!model.settings_form().local_service_enabled);
}

#[test]
fn data_optouts_persist_immediately_and_absence_rejects_stale_form_changes() {
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 120);
    let control = harness.model.data_maintenance_control();
    control.set_presence(true);
    let mut form = harness.model.settings_form();
    form.data_maintenance.catalog_disabled = true;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert!(
        eso_weave::config::load(root.path())
            .settings
            .data_maintenance
            .catalog_disabled
    );
    assert!(!control.preferences().native_processing_disabled);
    control.set_presence(false);
    let mut stale = harness.model.settings_form();
    stale.data_maintenance.catalog_disabled = false;
    stale.data_maintenance.native_processing_disabled = true;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(stale)));
    assert!(control.preferences().catalog_disabled);
    assert!(!control.preferences().native_processing_disabled);
}

#[test]
fn data_optout_failed_disable_remains_stopped_and_failed_enable_cannot_restart() {
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 120);
    let control = harness.model.data_maintenance_control();
    control.set_presence(true);
    std::fs::create_dir(root.path().join("config.json")).unwrap();
    let mut form = harness.model.settings_form();
    form.data_maintenance.catalog_disabled = true;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert!(control.preferences().catalog_disabled);
    assert!(!control.persisted());
    let mut enable = harness.model.settings_form();
    enable.data_maintenance.catalog_disabled = false;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(enable)));
    assert!(control.preferences().catalog_disabled);
    assert!(
        harness
            .model
            .settings_form()
            .data_maintenance
            .catalog_disabled
    );
}

#[test]
fn ultimate_view_treats_zero_current_as_observed_and_zero_max_as_unavailable() {
    let observed = ultimate_view(
        UltimateTelemetry {
            current: UltimateValue::Points(0),
            maximum: UltimateValue::Points(500),
            front_cost: UltimateValue::Points(0),
            back_cost: UltimateValue::Unknown,
        },
        ActiveBar::Front,
    );
    assert_eq!(observed.text, "0/500");
    assert_eq!(observed.fraction(), Some(0.0));
    assert_eq!(observed.ready, None);

    let unavailable = ultimate_view(
        UltimateTelemetry {
            current: UltimateValue::Points(5),
            maximum: UltimateValue::Points(0),
            front_cost: UltimateValue::Points(5),
            back_cost: UltimateValue::Points(5),
        },
        ActiveBar::Front,
    );
    assert_eq!(unavailable.presentation, UltimatePresentation::Unavailable);
}

#[test]
fn ultimate_view_hides_stale_values_until_world_is_active() {
    let telemetry = UltimateTelemetry {
        current: UltimateValue::Points(185),
        maximum: UltimateValue::Points(500),
        front_cost: UltimateValue::Points(125),
        back_cost: UltimateValue::Points(200),
    };
    for world in [WorldState::Unknown, WorldState::Transitioning] {
        let view = ultimate_view_for_world(telemetry, ActiveBar::Front, world);
        assert_eq!(view.presentation, UltimatePresentation::Unavailable);
        assert_eq!(view.text, "Signal unavailable");
        assert_eq!(view.active_bar, ActiveBar::Unknown);
        assert_eq!(view.active_cost, None);
        assert_eq!(view.ready, None);
    }
    assert_eq!(
        ultimate_view_for_world(telemetry, ActiveBar::Front, WorldState::Active),
        ultimate_view(telemetry, ActiveBar::Front)
    );
}

fn active_fishing_controller() -> FishingController {
    let mut controller = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    controller.set_game_environment(true, true, 0, &mut sink);
    controller.set_life_state(LifeState::Alive);
    controller.set_world_state(WorldState::Active);
    controller.set_travel_state(TravelState::Inactive);
    controller.set_gated(false, 0, &mut sink);
    controller
}

// Derivations.

#[test]
fn app_state_label_reflects_suspend() {
    assert_eq!(app_state_label(false).indicator, "Running");
    assert_eq!(app_state_label(false).button, "Suspend");
    assert_eq!(app_state_label(true).indicator, "Suspended");
    assert_eq!(app_state_label(true).button, "Resume");
}

#[test]
fn dashboard_breakpoint_is_exact_and_point_based() {
    assert_eq!(dashboard_layout(879.9), DashboardLayout::Narrow);
    assert_eq!(dashboard_layout(880.0), DashboardLayout::Wide);
    assert_eq!(dashboard_layout(f32::NAN), DashboardLayout::Narrow);
}

#[test]
fn collapsed_system_state_overrides_the_dashboard_breakpoint() {
    for width in [560.0, 760.0, 879.9, 880.0, 1200.0, 2000.0, f32::NAN] {
        assert_eq!(
            effective_dashboard_layout(width, false),
            DashboardLayout::Narrow,
            "collapsed layout was not stacked at {width} points"
        );
    }
    assert_eq!(
        effective_dashboard_layout(880.0, true),
        DashboardLayout::Wide
    );
    assert_eq!(
        effective_dashboard_layout(879.9, true),
        DashboardLayout::Narrow
    );
    assert_eq!(
        effective_dashboard_layout(f32::NAN, true),
        DashboardLayout::Narrow
    );
}

#[test]
fn life_state_view_names_every_protocol_state() {
    for (state, text, role) in [
        (LifeState::Unknown, "Not detected", StatusRole::Muted),
        (LifeState::Alive, "Alive", StatusRole::Healthy),
        (LifeState::Dead, "Dead", StatusRole::Warning),
        (
            LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::Ghost),
            "Recovering (ghost)",
            StatusRole::Warning,
        ),
        (
            LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::WorldActivation),
            "Recovering (world activation)",
            StatusRole::Warning,
        ),
        (
            LifeState::Recovering(eso_weave::pixelbus::RecoveryPath::NoLoad),
            "Recovering (no load)",
            StatusRole::Warning,
        ),
    ] {
        let view = life_state_view(state);
        assert_eq!(view.state, text);
        assert_eq!(view.role, role);
    }
}

#[test]
fn world_state_view_names_every_protocol_state() {
    for (state, text, role) in [
        (WorldState::Unknown, "Not detected", StatusRole::Muted),
        (
            WorldState::Transitioning,
            "Transitioning",
            StatusRole::Warning,
        ),
        (WorldState::Active, "Active", StatusRole::Healthy),
    ] {
        let view = world_state_view(state);
        assert_eq!(view.state, text);
        assert_eq!(view.role, role);
    }
}

#[test]
fn travel_state_view_names_every_protocol_state() {
    for (state, text, role) in [
        (TravelState::Unknown, "Not detected", StatusRole::Warning),
        (TravelState::Inactive, "Inactive", StatusRole::Muted),
        (TravelState::Pending, "Pending", StatusRole::Warning),
    ] {
        let view = travel_state_view(state);
        assert_eq!(view.state, text);
        assert_eq!(view.role, role);
    }
}

#[test]
fn roll_dodge_view_names_every_protocol_state() {
    for (state, text, role) in [
        (RollDodgeState::Unknown, "Not detected", StatusRole::Warning),
        (RollDodgeState::Inactive, "Inactive", StatusRole::Muted),
        (RollDodgeState::Active, "Active", StatusRole::Warning),
    ] {
        let view = roll_dodge_view(state);
        assert_eq!(view.state, text);
        assert_eq!(view.role, role);
    }
}

#[test]
fn fishing_label_uses_plain_language_and_stop_reason() {
    // Idle with no reason.
    let idle = fishing_label(FishingState::Disabled, None);
    assert_eq!(idle.indicator, "Idle");
    assert_eq!(idle.button, "Go Fish");

    // Working states read as plain language, never an internal state name.
    assert_eq!(
        fishing_label(FishingState::Armed, None).indicator,
        "Casting"
    );
    assert_eq!(
        fishing_label(FishingState::Waiting, None).indicator,
        "Fishing (waiting for a bite)"
    );
    assert_eq!(
        fishing_label(FishingState::Reeling, None).indicator,
        "Reeling in"
    );
    assert_eq!(
        fishing_label(FishingState::Recast, None).indicator,
        "Recasting"
    );
    assert_eq!(
        fishing_label(FishingState::Armed, None).button,
        "Stop Fishing"
    );

    // Idle explains why it stopped.
    assert_eq!(
        fishing_label(FishingState::Disabled, Some(StopReason::UserStop)).indicator,
        "Idle"
    );
    assert_eq!(
        fishing_label(FishingState::Disabled, Some(StopReason::NoCastDetected)).indicator,
        "Idle (no cast detected)"
    );
    assert_eq!(
        fishing_label(FishingState::Disabled, Some(StopReason::SignalLost)).indicator,
        "Idle (signal lost)"
    );

    // No indicator is ever a raw debug state name.
    for (state, reason) in [
        (FishingState::Armed, None),
        (FishingState::Waiting, None),
        (FishingState::Reeling, None),
        (FishingState::Recast, None),
        (FishingState::Disabled, Some(StopReason::SignalLost)),
    ] {
        let indicator = fishing_label(state, reason).indicator;
        assert_ne!(indicator, format!("{state:?}"));
    }
}

#[test]
fn beacon_light_maps_every_condition() {
    let current = beacon_light(BeaconCondition::InstalledCurrent);
    assert!(current.green);
    assert_eq!(current.tooltip, "installed and current");

    let outdated = beacon_light(BeaconCondition::InstalledOutdated);
    assert!(!outdated.green);
    assert_eq!(outdated.tooltip, "installed but outdated");

    let unmanaged = beacon_light(BeaconCondition::Unmanaged);
    assert!(!unmanaged.green);
    assert_eq!(
        unmanaged.tooltip,
        "unmanaged; files not modified; move or remove PixelBeacon manually"
    );

    assert_eq!(
        beacon_light(BeaconCondition::NotInstalled).tooltip,
        "not installed"
    );
    assert!(!beacon_light(BeaconCondition::NotInstalled).green);

    assert_eq!(
        beacon_light(BeaconCondition::AddonsNotFound).tooltip,
        "AddOns directory not found"
    );

    assert!(uninstall_enabled(BeaconCondition::InstalledCurrent));
    assert!(uninstall_enabled(BeaconCondition::InstalledOutdated));
    assert!(!uninstall_enabled(BeaconCondition::Unmanaged));
    assert!(!uninstall_enabled(BeaconCondition::NotInstalled));
    assert!(!uninstall_enabled(BeaconCondition::AddonsNotFound));
}

#[test]
fn skill_rows_label_ultimate_and_synergy() {
    let rows = skill_rows(
        &WeaveConfig::default(),
        eso_weave::pixelbus::CooldownSet::new_unknown(),
    );
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[0].label, "Skill 1");
    assert_eq!(rows[5].label, "Ultimate");
    assert_eq!(rows[6].label, "Synergy");
}

// Status-line derivations (US1).

#[test]
fn status_line_app_reflects_suspend() {
    let running = status_line_app(false);
    assert_eq!(running.title, "ESO Weave");
    assert_eq!(running.state_text, "Active");
    assert_eq!(running.role, StatusRole::Healthy);

    let suspended = status_line_app(true);
    assert_eq!(suspended.state_text, "Suspended");
    assert_eq!(suspended.role, StatusRole::Warning);
}

#[test]
fn beacon_signal_is_independent_from_addon_installation() {
    use eso_weave::game::{BeaconFreshness, GameRuntime};

    let inactive = beacon_signal_line(GameRuntime::Inactive, BeaconFreshness::NeverObserved);
    assert_eq!(inactive.title, "PixelBeacon Signal");
    assert_eq!(inactive.state_text, "Game not active");
    assert_eq!(inactive.role, StatusRole::Muted);

    let waiting = beacon_signal_line(GameRuntime::Active, BeaconFreshness::NeverObserved);
    assert_eq!(waiting.state_text, "Not detected");
    assert_eq!(waiting.role, StatusRole::Warning);

    let fresh = beacon_signal_line(GameRuntime::Active, BeaconFreshness::Fresh);
    assert_eq!(fresh.state_text, "Signal detected");
    assert_eq!(fresh.role, StatusRole::Healthy);

    let lost = beacon_signal_line(GameRuntime::Active, BeaconFreshness::Lost);
    assert_eq!(lost.state_text, "Signal lost");
    assert_eq!(lost.role, StatusRole::Error);
}

#[test]
fn status_line_fishing_reflects_state_and_reason() {
    let idle = status_line_fishing(FishingState::Disabled, None);
    assert_eq!(idle.title, "Fishing");
    assert_eq!(idle.state_text, "Idle");
    assert_eq!(idle.role, StatusRole::Muted);

    let waiting = status_line_fishing(FishingState::Waiting, None);
    assert_eq!(waiting.state_text, "Fishing (waiting for a bite)");
    assert_eq!(waiting.role, StatusRole::Active);

    // A clean user stop stays muted; a fault-stop is warned.
    assert_eq!(
        status_line_fishing(FishingState::Disabled, Some(StopReason::UserStop)).role,
        StatusRole::Muted
    );
    let no_cast = status_line_fishing(FishingState::Disabled, Some(StopReason::NoCastDetected));
    assert_eq!(no_cast.state_text, "Idle (no cast detected)");
    assert_eq!(no_cast.role, StatusRole::Warning);
    let lost = status_line_fishing(FishingState::Disabled, Some(StopReason::SignalLost));
    assert_eq!(lost.state_text, "Idle (signal lost)");
    assert_eq!(lost.role, StatusRole::Warning);
}

#[test]
fn status_line_beacon_maps_conditions() {
    assert_eq!(
        status_line_beacon(BeaconCondition::InstalledCurrent).role,
        StatusRole::Healthy
    );
    assert_eq!(
        status_line_beacon(BeaconCondition::InstalledOutdated).role,
        StatusRole::Warning
    );
    let unmanaged = status_line_beacon(BeaconCondition::Unmanaged);
    assert_eq!(unmanaged.state_text, "Unmanaged (not modified)");
    assert_eq!(unmanaged.role, StatusRole::Warning);
    assert!(unmanaged.tooltip.contains("Back it up"));
    assert_eq!(
        status_line_beacon(BeaconCondition::NotInstalled).role,
        StatusRole::Muted
    );
    assert_eq!(
        status_line_beacon(BeaconCondition::AddonsNotFound).role,
        StatusRole::Error
    );
    assert_eq!(
        status_line_beacon(BeaconCondition::InstalledCurrent).title,
        "PixelBeacon"
    );
}

#[test]
fn beacon_primary_action_matches_the_current_installation_need() {
    assert_eq!(
        beacon_primary_action(BeaconCondition::NotInstalled),
        Some(BeaconPrimaryAction::Install)
    );
    assert_eq!(beacon_primary_action(BeaconCondition::AddonsNotFound), None);
    assert_eq!(
        beacon_primary_action(BeaconCondition::InstalledOutdated),
        Some(BeaconPrimaryAction::Update)
    );
    assert_eq!(beacon_primary_action(BeaconCondition::Unmanaged), None);
    assert_eq!(
        beacon_primary_action(BeaconCondition::InstalledCurrent),
        None
    );
}

// Skill effective-delay display (US1).

#[test]
fn skill_row_shows_inherited_default_when_no_override() {
    let config = WeaveConfig::default();
    let rows = skill_rows(&config, eso_weave::pixelbus::CooldownSet::new_unknown());
    // Default slots are light attacks; the effective delay is the global d_weave
    // default, and the row is not marked as overridden (so it is shown muted,
    // never as a literal zero).
    assert!(!rows[0].is_override);
    assert_eq!(rows[0].effective_delay, config.timing.d_weave);
    assert_eq!(
        default_delay_for(&config.timing, WeaveType::LightAttack),
        config.timing.d_weave
    );
}

#[test]
fn skill_override_targets_the_rows_weave_type() {
    // A heavy-attack override edits d_heavy, not d_weave.
    assert_eq!(
        override_edit_for(WeaveType::HeavyAttack, Some(640)),
        SkillEdit::OverrideDHeavy(Some(640))
    );
    assert_eq!(
        override_edit_for(WeaveType::BashAttack, Some(125)),
        SkillEdit::OverrideDBash(Some(125))
    );
    assert_eq!(
        override_edit_for(WeaveType::LightAttack, Some(50)),
        SkillEdit::OverrideDWeave(Some(50))
    );

    let mut config = WeaveConfig::default();
    config.slots[0].weave_type = WeaveType::HeavyAttack;
    config.slots[0].overrides.d_heavy = Some(700);
    let rows = skill_rows(&config, eso_weave::pixelbus::CooldownSet::new_unknown());
    assert!(rows[0].is_override);
    assert_eq!(rows[0].effective_delay, 700);
}

// Reader-event routing.

#[test]
fn routing_directs_events_to_the_right_subsystems() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    weave.set_latency_config(LatencyConfig {
        enabled: true,
        k: 0.25,
    });
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    fishing.set_enabled(true, 0, &mut sink); // Armed
    assert_eq!(fishing.state(), FishingState::Armed);

    route_reader_event(
        PixelBusEvent::Latency(120),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.current_latency(), Some(120));
    assert_eq!(
        fishing.state(),
        FishingState::Armed,
        "latency does not touch fishing"
    );

    route_reader_event(
        PixelBusEvent::FishingStarted,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    assert_eq!(fishing.state(), FishingState::Waiting);

    route_reader_event(
        PixelBusEvent::BiteDetected,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        3,
        &mut sink,
    );
    assert_eq!(fishing.state(), FishingState::Reeling);

    route_reader_event(
        PixelBusEvent::SignalLost,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    assert_eq!(
        fishing.state(),
        FishingState::Disabled,
        "signal loss disables fishing"
    );
    assert_eq!(
        weave.current_latency(),
        None,
        "signal loss clears weave latency"
    );

    route_reader_event(
        PixelBusEvent::Heartbeat,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        5,
        &mut sink,
    );
    assert_eq!(
        fishing.state(),
        FishingState::Disabled,
        "heartbeat is a no-op"
    );
}

#[test]
fn routing_life_state_updates_every_synthesis_consumer() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    route_reader_event(
        PixelBusEvent::Life(LifeState::Alive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    route_reader_event(
        PixelBusEvent::World(WorldState::Active),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    route_reader_event(
        PixelBusEvent::Travel(TravelState::Inactive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    assert_eq!(weave.life(), LifeState::Alive);
    assert!(!input.is_life_gated());
    assert_eq!(potion.life_state(), LifeState::Alive);

    fishing.set_enabled(true, 2, &mut sink);
    assert_eq!(fishing.state(), FishingState::Armed);
    route_reader_event(
        PixelBusEvent::Life(LifeState::Dead),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        3,
        &mut sink,
    );
    assert_eq!(weave.life(), LifeState::Dead);
    assert!(input.is_life_gated());
    assert_eq!(fishing.state(), FishingState::Disabled);
    assert_eq!(fishing.stop_reason(), Some(StopReason::PlayerUnavailable));
    assert_eq!(potion.life_state(), LifeState::Dead);
}

#[test]
fn routing_world_state_updates_shared_game_observations_and_signal_loss_clears_it() {
    let game = eso_weave::game::GameState::default();
    route_game_observation(PixelBusEvent::World(WorldState::Transitioning), &game, 0);
    assert_eq!(game.snapshot().world, WorldState::Transitioning);
    route_game_observation(PixelBusEvent::World(WorldState::Active), &game, 0);
    assert_eq!(game.snapshot().world, WorldState::Active);
    route_game_observation(PixelBusEvent::SignalLost, &game, 0);
    assert_eq!(game.snapshot().world, WorldState::Unknown);
}

#[test]
fn combined_worker_routing_invalidates_game_state_and_subsystems_together() {
    let game = GameState::default();
    game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Focused,
        },
        0,
    );
    game.observe_heartbeat(0);
    game.observe_surface(SurfaceObservation::Observed(MenuSurface::None), 0);

    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    route_reader_observation(
        PixelBusEvent::MenuGate(None),
        &game,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1_234,
        &mut sink,
    );

    let (observations, loss_at_ms) = game.presentation_snapshot();
    assert_eq!(observations.surface, SurfaceObservation::Unavailable);
    assert_eq!(loss_at_ms, Some(1_234));
    assert!(input.is_menu_gated());
}

#[test]
fn safety_preroute_closes_input_without_waiting_for_controller_access() {
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_life_gated(false);
    assert!(!input.is_life_gated());

    route_reader_safety_gate(PixelBusEvent::Life(LifeState::Dead), &input);
    assert!(input.is_life_gated());

    route_reader_safety_gate(PixelBusEvent::Life(LifeState::Alive), &input);
    assert!(input.is_life_gated());
    route_reader_safety_gate(PixelBusEvent::SignalLost, &input);
    assert!(input.is_life_gated());
    assert!(input.is_menu_gated());
}

#[test]
fn s101_safety_preroute_replaces_and_revokes_native_bindings_before_controller_access() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let mut bindings = NativeBindingSet::new_unavailable();
    bindings.set(
        NativeAction::Skill1,
        NativeBindingState::Valid(NativeChord {
            primary: NativeControl::Keyboard(KeyboardControl::K),
            modifiers: ModifierSet::CONTROL,
        }),
    );

    let before_update = input.authorization_epoch();
    route_reader_safety_gate(PixelBusEvent::Bindings(bindings), &input);
    assert_ne!(input.authorization_epoch(), before_update);
    assert_eq!(input.native_bindings(), bindings);

    let before_loss = input.authorization_epoch();
    route_reader_safety_gate(PixelBusEvent::SignalLost, &input);
    assert_ne!(input.authorization_epoch(), before_loss);
    assert_eq!(input.native_bindings(), NativeBindingSet::new_unavailable());
}

#[test]
fn s060_safety_preroute_closes_menu_before_controller_access() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    assert!(input.is_menu_gated());

    route_reader_safety_gate(
        PixelBusEvent::MenuGate(Some(MenuSurface::ChatEntry)),
        &input,
    );

    assert!(input.is_menu_gated());
    route_reader_safety_gate(PixelBusEvent::MenuGate(Some(MenuSurface::None)), &input);
    assert!(
        input.is_menu_gated(),
        "recovery waits for controller synchronization"
    );
}

#[test]
fn safety_preroute_defers_recovery_until_worker_state_is_synchronized() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_life_gated(true);
    input.set_roll_gated(true);

    route_reader_safety_gate(PixelBusEvent::Life(LifeState::Alive), &input);
    route_reader_safety_gate(PixelBusEvent::RollDodge(RollDodgeState::Inactive), &input);

    assert!(input.is_life_gated());
    assert!(input.is_roll_gated());
}

#[test]
fn tolerance_resynchronization_routes_menu_before_fishing_recovery() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let samples = BlockSamples {
        status: Some(Rgb::new(255, 0, 255)),
        fishing: Some(Rgb::new(0, 0x80, 255)),
        menu: Some(Rgb::new(0, 0xD2, 255)),
        life: Some(Rgb::new(0x20, 0x89, 0xDF)),
        world: Some(Rgb::new(0xE0, 0xCC, 0x1F)),
        roll_dodge: Some(Rgb::new(0x80, 0xF9, 0x7F)),
        travel: Some(Rgb::new(0x80, 0x13, 0x7F)),
        ..Default::default()
    };
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(Default::default());
    let mut sink = MockFishingSink::new();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 8);
    fishing.set_enabled(true, 0, &mut sink);

    for event in reader.observe(samples, 0) {
        route_reader_event(
            event,
            &mut weave,
            &mut fishing,
            &mut potion,
            &input,
            0,
            &mut sink,
        );
    }
    assert_eq!(fishing.state(), FishingState::Waiting);

    let update = LiveReaderConfig {
        tolerance: 3,
        ..LiveReaderConfig::from(ReaderConfig::default())
    };
    for event in reader.apply_live_config(update).unwrap() {
        route_reader_event(
            event,
            &mut weave,
            &mut fishing,
            &mut potion,
            &input,
            1,
            &mut sink,
        );
    }
    assert!(fishing.enabled());
    assert_eq!(fishing.state(), FishingState::Disabled);

    let refreshed = reader.observe(samples, 2);
    let menu_index = refreshed
        .iter()
        .position(|event| *event == PixelBusEvent::MenuGate(Some(MenuSurface::None)))
        .unwrap();
    let fishing_index = refreshed
        .iter()
        .position(|event| *event == PixelBusEvent::FishingStarted)
        .unwrap();
    assert!(menu_index < fishing_index);
    for event in refreshed {
        route_reader_event(
            event,
            &mut weave,
            &mut fishing,
            &mut potion,
            &input,
            2,
            &mut sink,
        );
        if event == PixelBusEvent::FishingStarted {
            assert_eq!(
                fishing.state(),
                FishingState::Waiting,
                "FishingStarted was ignored with request={}, reason={:?}",
                fishing.enabled(),
                fishing.stop_reason()
            );
        }
    }
    assert_eq!(fishing.state(), FishingState::Waiting);
}

#[test]
fn routing_roll_dodge_updates_hook_and_worker_and_signal_loss_closes_both() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(Default::default());
    let mut sink = MockFishingSink::new();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);

    route_reader_event(
        PixelBusEvent::RollDodge(RollDodgeState::Inactive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        0,
        &mut sink,
    );
    assert_eq!(weave.roll_dodge(), RollDodgeState::Inactive);
    assert!(!input.is_roll_gated());

    route_reader_event(
        PixelBusEvent::RollDodge(RollDodgeState::Active),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert!(input.is_roll_gated());

    route_reader_event(
        PixelBusEvent::SignalLost,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    assert_eq!(weave.roll_dodge(), RollDodgeState::Unknown);
    assert!(input.is_roll_gated());
}

#[test]
fn routing_travel_updates_every_consumer_and_recovery_opens_hook_last() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 8);
    input.set_travel_gated(false);

    route_reader_safety_gate(PixelBusEvent::Travel(TravelState::Pending), &input);
    assert!(input.is_travel_gated());
    route_reader_event(
        PixelBusEvent::Travel(TravelState::Pending),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.travel(), TravelState::Pending);
    assert!(input.is_travel_gated());

    route_reader_safety_gate(PixelBusEvent::Travel(TravelState::Inactive), &input);
    assert!(
        input.is_travel_gated(),
        "pre-route recovery must leave the hook closed"
    );
    route_reader_event(
        PixelBusEvent::Travel(TravelState::Inactive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    assert_eq!(weave.travel(), TravelState::Inactive);
    assert!(!input.is_travel_gated());
}

#[test]
fn routing_movement_updates_display_and_auto_potion_from_one_signal() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(Default::default());
    let mut sink = MockFishingSink::new();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);

    route_reader_event(
        PixelBusEvent::Movement(MovementSignal::Sprinting),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.movement(), MovementSignal::Sprinting);
    assert_eq!(potion.movement(), MovementSignal::Sprinting);

    route_reader_event(
        PixelBusEvent::SignalLost,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    assert_eq!(weave.movement(), MovementSignal::Unknown);
    assert_eq!(potion.movement(), MovementSignal::Unknown);
}

#[test]
fn weapon_bar_view_shows_detected_and_unknown() {
    let detected = weapon_bar_view(
        ActiveBar::Back,
        WeaponClass::DualWield,
        WeaponClass::RestorationStaff,
    );
    assert!(detected.detected);
    assert_eq!(detected.active_bar, "Back");
    assert_eq!(detected.front, "Dual Wield");
    assert_eq!(detected.back, "Restoration Staff");
    assert_eq!(detected.role, StatusRole::Active);

    let none = weapon_bar_view(
        ActiveBar::Unknown,
        WeaponClass::Unknown,
        WeaponClass::Unknown,
    );
    assert!(!none.detected);
    assert_eq!(none.role, StatusRole::Muted);
}

#[test]
fn routing_a_weapon_bar_event_updates_the_engine() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    route_reader_event(
        PixelBusEvent::WeaponBar(WeaponBarSignal {
            bar: ActiveBar::Back,
            front: WeaponClass::DualWield,
            back: WeaponClass::RestorationStaff,
        }),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );

    assert_eq!(weave.active_bar(), ActiveBar::Back);
    assert_eq!(
        weave.weapon_classes(),
        (WeaponClass::DualWield, WeaponClass::RestorationStaff)
    );
}

// AppModel intents.

fn model_with_beacon_root(root: &std::path::Path) -> AppModel {
    model_with_clock(root, Instant::now())
}

fn model_with_clock(root: &std::path::Path, clock: Instant) -> AppModel {
    model_with_clock_and_potion(root, clock).0
}

fn model_with_clock_and_potion(
    root: &std::path::Path,
    clock: Instant,
) -> (
    AppModel,
    Arc<Mutex<eso_weave::potion::AutoPotionController>>,
    std::sync::mpsc::Receiver<LiveReaderConfig>,
    tracing::Dispatch,
) {
    let (engine, _rx) = InputEngine::new(BindingTable::default(), 16);
    engine.set_game_active(true);
    engine.set_life_gated(false);
    engine.set_world_gated(false);
    engine.set_travel_gated(false);
    engine.set_menu_gated(false);
    let mut weave_engine = WeaveEngine::new(WeaveConfig::default());
    weave_engine.set_life(LifeState::Alive);
    weave_engine.set_world(WorldState::Active);
    weave_engine.set_travel(TravelState::Inactive);
    let weave = Arc::new(Mutex::new(weave_engine));
    let mut fishing_controller = FishingController::new(FishingConfig::default());
    let mut init_sink = MockFishingSink::new();
    fishing_controller.set_game_environment(true, true, 0, &mut init_sink);
    fishing_controller.set_life_state(LifeState::Alive);
    fishing_controller.set_world_state(WorldState::Active);
    fishing_controller.set_travel_state(TravelState::Inactive);
    fishing_controller.set_gated(false, 0, &mut init_sink);
    let fishing = Arc::new(Mutex::new(fishing_controller));
    let (dispatch, log) = logging::build(&LoggingPrefs::default(), PathBuf::from("."));

    let prefs = BeaconPrefs {
        path_override: Some(root.to_path_buf()),
        environment: Environment::Live,
    };
    let settings = Settings {
        beacon: beacon::prefs_to_value(&prefs),
        ..Settings::default()
    };

    let mut potion_controller = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    potion_controller.set_life_state(LifeState::Alive);
    potion_controller.set_world_state(WorldState::Active);
    potion_controller.set_travel_state(TravelState::Inactive);
    let potion = Arc::new(Mutex::new(potion_controller));
    let (reader_update_tx, reader_update_rx) = std::sync::mpsc::channel();
    let model = AppModel::new(
        Arc::new(engine),
        weave,
        fishing,
        Box::new(MockFishingSink::new()),
        potion.clone(),
        log,
        reader_update_tx,
        settings,
        Some(root.to_path_buf()),
        clock,
    );
    (model, potion, reader_update_rx, dispatch)
}

struct RetentionHarness {
    model: AppModel,
    game: GameState,
    input: Arc<InputEngine>,
    weave: Arc<Mutex<WeaveEngine>>,
    fishing: Arc<Mutex<FishingController>>,
    potion: Arc<Mutex<eso_weave::potion::AutoPotionController>>,
    _dispatch: tracing::Dispatch,
    log: eso_weave::logging::LogHandle,
}

#[test]
fn canonical_state_marks_retained_hud_values_stale_or_dormant() {
    let root = tempfile::tempdir().unwrap();
    let harness = retention_harness(root.path(), 10);
    harness.model.view_at(0);
    let publisher = harness.model.player_state_publisher();
    let active = publisher.current().document(3);
    assert_eq!(active["player"]["resources"]["health"]["value"], 73);
    assert_eq!(
        active["player"]["resources"]["health"]["freshness"],
        "fresh"
    );

    harness.game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Unfocused,
        },
        1_000,
    );
    let retained = harness.model.view_at(1_000);
    assert_eq!(retained.resources.health.text, "73%");
    let unfocused = publisher.current().document(3);
    assert_eq!(unfocused["game"]["focus"]["value"], "unfocused");
    assert_eq!(unfocused["player"]["resources"]["health"]["value"], 73);
    assert_eq!(
        unfocused["player"]["resources"]["health"]["freshness"],
        "stale"
    );

    harness.game.update_processes(
        ProcessObservation {
            game: Presence::Absent,
            launcher: Presence::Absent,
            focus: FocusObservation::Unknown,
        },
        2_000,
    );
    harness.model.view_at(2_000);
    let inactive = publisher.current().document(3);
    assert_eq!(
        inactive["player"]["resources"]["health"]["knowledge"],
        "dormant"
    );
    assert!(inactive["player"]["resources"]["health"]
        .get("value")
        .is_none());
}

fn retention_harness(root: &std::path::Path, seconds: u16) -> RetentionHarness {
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);
    let input = Arc::new(input);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_roll_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    input.set_menu_gated(false);

    let mut engine = WeaveEngine::new(WeaveConfig::default());
    engine.set_weapon_bar(WeaponBarSignal {
        bar: ActiveBar::Front,
        front: WeaponClass::DualWield,
        back: WeaponClass::RestorationStaff,
    });
    engine.set_combat(CombatSignal::InCombat);
    engine.set_movement(MovementSignal::OnFoot);
    engine.set_life(LifeState::Alive);
    engine.set_roll_dodge(RollDodgeState::Inactive);
    engine.set_world(WorldState::Active);
    engine.set_travel(TravelState::Inactive);
    engine.set_resources(ResourceSet {
        health: ResourceLevel::Percent(73),
        stamina: ResourceLevel::Percent(61),
        magicka: ResourceLevel::Percent(42),
    });
    engine.set_ultimate(UltimateTelemetry {
        current: UltimateValue::Points(185),
        maximum: UltimateValue::Points(500),
        front_cost: UltimateValue::Points(125),
        back_cost: UltimateValue::Points(250),
    });
    let weave = Arc::new(Mutex::new(engine));

    let mut fishing_controller = FishingController::new(FishingConfig::default());
    let mut init_sink = MockFishingSink::new();
    fishing_controller.set_game_environment(true, true, 0, &mut init_sink);
    fishing_controller.set_life_state(LifeState::Alive);
    fishing_controller.set_world_state(WorldState::Active);
    fishing_controller.set_travel_state(TravelState::Inactive);
    fishing_controller.set_gated(false, 0, &mut init_sink);
    let fishing = Arc::new(Mutex::new(fishing_controller));

    let mut potion_controller = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    potion_controller.set_game_active(true);
    potion_controller.set_focused(true);
    potion_controller.set_life_state(LifeState::Alive);
    potion_controller.set_world_state(WorldState::Active);
    potion_controller.set_travel_state(TravelState::Inactive);
    potion_controller.on_heartbeat();
    potion_controller.set_enabled(true);
    let potion = Arc::new(Mutex::new(potion_controller));

    let game = GameState::default();
    game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Focused,
        },
        0,
    );
    game.observe_heartbeat(0);
    game.observe_surface(SurfaceObservation::Observed(MenuSurface::None), 0);
    game.observe_world(WorldState::Active);

    let prefs = BeaconPrefs {
        path_override: Some(root.to_path_buf()),
        environment: Environment::Live,
    };
    let settings = Settings {
        beacon: beacon::prefs_to_value(&prefs),
        ui: serde_json::json!({
            "stale_retention_seconds": seconds
        }),
        ..Settings::default()
    };
    let (dispatch, log) = logging::build(&LoggingPrefs::default(), PathBuf::from("."));
    let (reader_update_tx, _reader_update_rx) = std::sync::mpsc::channel();
    let model = AppModel::new_with_game(
        input.clone(),
        weave.clone(),
        fishing.clone(),
        Box::new(MockFishingSink::new()),
        potion.clone(),
        game.clone(),
        log.clone(),
        reader_update_tx,
        settings,
        Some(root.to_path_buf()),
        Instant::now(),
    );
    RetentionHarness {
        model,
        game,
        input,
        weave,
        fishing,
        potion,
        _dispatch: dispatch,
        log,
    }
}

#[test]
fn s120_compatibility_is_separate_from_cached_client_and_survives_restart() {
    use eso_weave::beacon::api_check::{ApiCheckOutcome, GameVersion, VersionEvidence};
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 3);
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let evidence = VersionEvidence {
        environment: Environment::Live,
        game_version: GameVersion::new([12, 1, 5, 0]),
        api_version: 101099,
        source_revision: [1; 20],
        source_updated_at: now,
        checked_at: now,
    };
    let outcome = ApiCheckOutcome {
        evidence: Some(evidence),
        last_known_api_version: 101099,
        last_seen_game_version: Some(evidence.game_version),
        fresh: true,
    };
    harness.model.apply_api_check(outcome);
    assert!(harness
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("not supported"));
    let state = serde_json::from_str(
        &serde_json::to_string(&harness.model.current_session_state()).unwrap(),
    )
    .unwrap();
    let mut restarted = retention_harness(root.path(), 3);
    restarted.model.restore_session(state);
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("last API 101099 not supported"));
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("Unknown"));
    restarted.model.apply_api_check(outcome);
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("not supported"));
    assert_eq!(
        restarted.model.effective_api_version(),
        beacon::DEFAULT_API_VERSION
    );
    let supported = ApiCheckOutcome {
        evidence: Some(VersionEvidence {
            api_version: 101051,
            ..evidence
        }),
        ..outcome
    };
    restarted.model.apply_api_check(supported);
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("Bundled addons support API"));
    for bad in [
        VersionEvidence {
            environment: Environment::Pts,
            ..evidence
        },
        VersionEvidence {
            source_updated_at: now - 31 * 86400,
            ..evidence
        },
        VersionEvidence {
            checked_at: now + 86_400,
            ..evidence
        },
    ] {
        restarted.model.apply_api_check(ApiCheckOutcome {
            evidence: Some(bad),
            ..outcome
        });
        assert!(restarted
            .model
            .view()
            .addon_api_line
            .state_text
            .contains("Unknown"));
    }
    restarted.model.apply_api_check(ApiCheckOutcome {
        evidence: None,
        fresh: false,
        ..outcome
    });
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("Unknown"));
    let mut form = restarted.model.settings_form();
    form.beacon.environment = Environment::Pts;
    restarted
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    restarted.model.apply_api_check(ApiCheckOutcome {
        evidence: Some(VersionEvidence {
            environment: Environment::Pts,
            api_version: 101051,
            ..evidence
        }),
        ..outcome
    });
    assert!(restarted
        .model
        .view()
        .addon_api_line
        .state_text
        .contains("(pts, client 12.1.5)"));
}

#[test]
fn s120_api_history_preserves_both_environments_across_offline_restarts() {
    use eso_weave::beacon::api_check::{ApiCheckOutcome, GameVersion, VersionEvidence};
    use eso_weave::config::state::SessionState;
    for legacy_cache in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut harness = retention_harness(root.path(), 3);
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let live = VersionEvidence {
            environment: Environment::Live,
            game_version: GameVersion::new([12, 1, 5, 0]),
            api_version: 101099,
            source_revision: [1; 20],
            source_updated_at: now,
            checked_at: now,
        };
        let outcome = ApiCheckOutcome {
            evidence: Some(live),
            last_known_api_version: 101099,
            last_seen_game_version: Some(live.game_version),
            fresh: true,
        };
        if legacy_cache {
            // Upgrade from the original single-observation state format.
            let state: SessionState = serde_json::from_value(serde_json::json!({
                "api_version": {"evidence": live}
            }))
            .unwrap();
            harness.model.restore_session(state);
        } else {
            harness.model.apply_api_check(outcome);
        }
        let mut form = harness.model.settings_form();
        form.beacon.environment = Environment::Pts;
        harness
            .model
            .apply_intent(UiIntent::ApplySettings(Box::new(form)));
        harness.model.apply_api_check(ApiCheckOutcome {
            evidence: Some(VersionEvidence {
                environment: Environment::Pts,
                api_version: 101098,
                ..live
            }),
            ..outcome
        });
        let state: SessionState = serde_json::from_str(
            &serde_json::to_string(&harness.model.current_session_state()).unwrap(),
        )
        .unwrap();
        let mut restarted = retention_harness(root.path(), 3);
        restarted.model.restore_session(state);
        let offline = ApiCheckOutcome {
            evidence: None,
            fresh: false,
            ..outcome
        };
        restarted.model.apply_api_check(offline);
        assert!(restarted
            .model
            .view()
            .addon_api_line
            .state_text
            .contains("last API 101099 not supported"));
        let mut form = restarted.model.settings_form();
        form.beacon.environment = Environment::Pts;
        restarted
            .model
            .apply_intent(UiIntent::ApplySettings(Box::new(form)));
        restarted.model.apply_api_check(offline);
        assert!(restarted
            .model
            .view()
            .addon_api_line
            .state_text
            .contains("last API 101098 not supported"));
        restarted.model.apply_api_check(ApiCheckOutcome {
            evidence: Some(VersionEvidence {
                environment: Environment::Pts,
                api_version: 101051,
                ..live
            }),
            ..outcome
        });
        let state: SessionState = serde_json::from_str(
            &serde_json::to_string(&restarted.model.current_session_state()).unwrap(),
        )
        .unwrap();
        restarted.model.restore_session(state);
        restarted.model.apply_api_check(offline);
        assert!(!restarted
            .model
            .view()
            .addon_api_line
            .state_text
            .contains("not supported"));
        let mut form = restarted.model.settings_form();
        form.beacon.environment = Environment::Live;
        restarted
            .model
            .apply_intent(UiIntent::ApplySettings(Box::new(form)));
        restarted.model.apply_api_check(offline);
        assert!(restarted
            .model
            .view()
            .addon_api_line
            .state_text
            .contains("last API 101099 not supported"));
    }
}

#[test]
fn s120_hud_logs_transitions_once_including_expiry_and_zero_retention() {
    for seconds in [0, 3] {
        let root = tempfile::tempdir().unwrap();
        let harness = retention_harness(root.path(), seconds);
        tracing::dispatcher::with_default(&harness._dispatch, || {
            harness.model.view_at(0);
            harness.game.signal_lost(1_000);
            for now in [1_000, 2_000, 3_000, 4_000, 5_000] {
                harness.model.view_at(now);
            }
            harness.game.observe_heartbeat(6_000);
            harness
                .game
                .observe_surface(SurfaceObservation::Observed(MenuSurface::None), 6_000);
            harness.game.observe_world(WorldState::Active);
            harness.model.view_at(6_000);
            harness.model.view_at(6_001);
        });
        let logs = harness
            .log
            .recent(100)
            .into_iter()
            .filter(|event| event.target == "eso_weave::hud")
            .collect::<Vec<_>>();
        assert_eq!(logs.len(), if seconds == 0 { 2 } else { 3 });
        assert!(logs[0].message.contains("unavailable"));
        assert!(logs.last().unwrap().message.contains("recovered"));
        if seconds != 0 {
            assert!(logs[1].message.contains("expired"));
        }
    }
}

fn assert_retained_hud(view: &eso_weave::app::AppView, cause: &str, age_seconds: u64) {
    assert_eq!(view.resources.health.text, "73%");
    assert_eq!(view.resources.stamina.text, "61%");
    assert_eq!(view.resources.magicka.text, "42%");
    assert_eq!(view.ultimate.text, "185/500");
    assert_eq!(view.combat.state, "In combat");
    assert_eq!(view.movement.state, "On foot");
    assert_eq!(view.life.state, "Alive");
    assert_eq!(view.roll_dodge.state, "Inactive");
    assert_eq!(view.world.state, "Active");
    assert_eq!(view.travel.state, "Inactive");
    assert_eq!(view.menu.state, "Gameplay");
    assert_eq!(view.weapon_bar.active_bar, "Front");
    let freshness = view.hud_freshness.as_ref().expect("stale status");
    assert!(freshness.state_text.contains("Stale"));
    assert!(freshness.state_text.contains(cause));
    assert!(freshness.state_text.contains(&format!("{age_seconds}s")));
}

#[test]
fn s098_retains_one_coherent_snapshot_for_inactive_focus_and_signal_losses() {
    let root = tempfile::tempdir().unwrap();

    let inactive = retention_harness(root.path(), 120);
    assert!(inactive.model.view_at(0).hud_freshness.is_none());
    inactive.game.update_processes(
        ProcessObservation {
            game: Presence::Absent,
            launcher: Presence::Absent,
            focus: FocusObservation::Unknown,
        },
        0,
    );
    inactive.input.set_game_active(false);
    inactive.weave.lock().unwrap().clear_game_observations();
    inactive.potion.lock().unwrap().set_game_active(false);
    assert_retained_hud(&inactive.model.view_at(0), "game inactive", 0);
    assert_retained_hud(&inactive.model.view_at(1_000), "game inactive", 1);
    assert!(!inactive.input.is_game_active());
    assert!(matches!(
        inactive.potion.lock().unwrap().state(),
        AutoPotionState::Dormant(DormantReason::GameInactive)
    ));

    let unfocused = retention_harness(root.path(), 120);
    assert!(unfocused.model.view_at(10).hud_freshness.is_none());
    unfocused.game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Unfocused,
        },
        10,
    );
    unfocused.input.set_focused(false);
    unfocused.potion.lock().unwrap().set_focused(false);
    assert_retained_hud(&unfocused.model.view_at(10), "focus lost", 0);
    assert_retained_hud(&unfocused.model.view_at(2_010), "focus lost", 2);
    assert!(matches!(
        unfocused.potion.lock().unwrap().state(),
        AutoPotionState::Dormant(DormantReason::Unfocused)
    ));

    let signal = retention_harness(root.path(), 120);
    assert!(signal.model.view_at(100).hud_freshness.is_none());
    route_game_observation(PixelBusEvent::SignalLost, &signal.game, 100);
    {
        let mut weave = signal.weave.lock().unwrap();
        let mut fishing = signal.fishing.lock().unwrap();
        let mut potion = signal.potion.lock().unwrap();
        let mut sink = MockFishingSink::new();
        route_reader_event(
            PixelBusEvent::SignalLost,
            &mut weave,
            &mut fishing,
            &mut potion,
            &signal.input,
            100,
            &mut sink,
        );
        weave.clear_game_observations();
    }
    assert_retained_hud(&signal.model.view_at(100), "signal unavailable", 0);
    assert_retained_hud(&signal.model.view_at(3_100), "signal unavailable", 3);
    assert!(signal.input.is_life_gated());
    assert!(signal.input.is_roll_gated());
    assert!(signal.input.is_world_gated());
    assert!(signal.input.is_travel_gated());
    assert!(matches!(
        signal.potion.lock().unwrap().state(),
        AutoPotionState::Blocked(BlockReason::BeaconUnavailable)
    ));
    assert_eq!(
        signal.weave.lock().unwrap().resources(),
        ResourceSet::new_unknown()
    );
}

#[test]
fn s098_unknown_evidence_is_named_truthfully_without_extending_the_interval() {
    let root = tempfile::tempdir().unwrap();
    let harness = retention_harness(root.path(), 5);
    assert!(harness.model.view_at(1_000).hud_freshness.is_none());
    harness.game.update_processes(
        ProcessObservation {
            game: Presence::Unknown,
            launcher: Presence::Unknown,
            focus: FocusObservation::Unknown,
        },
        2_000,
    );
    assert_retained_hud(&harness.model.view_at(2_000), "runtime unavailable", 0);
    assert_retained_hud(&harness.model.view_at(3_000), "runtime unavailable", 1);

    harness.game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Unknown,
        },
        4_000,
    );
    assert_retained_hud(&harness.model.view_at(4_000), "focus unavailable", 2);
    assert!(harness.model.view_at(7_000).hud_freshness.is_none());
}

#[test]
fn s098_zero_no_snapshot_and_expiry_use_existing_fallback_idempotently() {
    let root = tempfile::tempdir().unwrap();
    let zero = retention_harness(root.path(), 0);
    assert!(zero.model.view_at(0).hud_freshness.is_none());
    zero.game.signal_lost(1);
    let cleared = zero.model.view_at(1);
    assert!(cleared.hud_freshness.is_none());
    assert_ne!(cleared.resources.health.text, "73%");

    let no_snapshot = retention_harness(root.path(), 3);
    no_snapshot.game.signal_lost(0);
    let unavailable = no_snapshot.model.view_at(0);
    assert!(unavailable.hud_freshness.is_none());

    let expiring = retention_harness(root.path(), 3);
    assert!(expiring.model.view_at(100).hud_freshness.is_none());
    expiring.game.signal_lost(100);
    assert_retained_hud(&expiring.model.view_at(100), "signal unavailable", 0);
    assert_retained_hud(&expiring.model.view_at(3_099), "signal unavailable", 2);
    for now in [3_100, 3_101, 9_000] {
        let expired = expiring.model.view_at(now);
        assert!(expired.hud_freshness.is_none());
        assert_ne!(expired.resources.health.text, "73%");
    }
}

#[test]
fn s098_fresh_recovery_replaces_and_cancels_the_stale_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let harness = retention_harness(root.path(), 5);
    assert!(harness.model.view_at(0).hud_freshness.is_none());
    harness.game.signal_lost(1_000);
    assert_retained_hud(&harness.model.view_at(1_000), "signal unavailable", 0);
    assert_retained_hud(&harness.model.view_at(2_000), "signal unavailable", 1);

    harness.weave.lock().unwrap().set_resources(ResourceSet {
        health: ResourceLevel::Percent(88),
        stamina: ResourceLevel::Percent(77),
        magicka: ResourceLevel::Percent(66),
    });
    harness.game.observe_heartbeat(2_000);
    harness
        .game
        .observe_surface(SurfaceObservation::Observed(MenuSurface::None), 2_000);
    harness.game.observe_world(WorldState::Active);
    let recovered = harness.model.view_at(2_000);
    assert!(recovered.hud_freshness.is_none());
    assert_eq!(recovered.resources.health.text, "88%");
    assert_eq!(harness.model.view_at(9_000).resources.health.text, "88%");

    harness.game.signal_lost(10_000);
    assert_eq!(harness.model.view_at(10_000).resources.health.text, "88%");
    assert!(harness.model.view_at(14_999).hud_freshness.is_some());
    assert!(harness.model.view_at(15_000).hud_freshness.is_none());
}

#[test]
fn s098_live_interval_edits_reuse_the_original_loss_time() {
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 10);
    assert!(harness.model.view_at(0).hud_freshness.is_none());
    harness.game.signal_lost(1_000);
    assert_retained_hud(&harness.model.view_at(1_000), "signal unavailable", 0);

    let mut form = harness.model.settings_form();
    form.ui.stale_retention_seconds = 2;
    assert!(harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)))
        .is_empty());
    assert_retained_hud(&harness.model.view_at(2_999), "signal unavailable", 1);
    assert!(harness.model.view_at(3_000).hud_freshness.is_none());

    let mut form = harness.model.settings_form();
    form.ui.stale_retention_seconds = 999;
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert!(
        harness.model.view_at(4_000).hud_freshness.is_none(),
        "an expired snapshot must not be resurrected by a longer setting"
    );

    let mut extended = retention_harness(root.path(), 10);
    assert!(extended.model.view_at(0).hud_freshness.is_none());
    extended.game.signal_lost(1_000);
    assert_retained_hud(&extended.model.view_at(1_000), "signal unavailable", 0);
    let mut form = extended.model.settings_form();
    form.ui.stale_retention_seconds = 999;
    assert!(extended
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(form)))
        .is_empty());
    assert_retained_hud(&extended.model.view_at(10_999), "signal unavailable", 9);
    assert!(
        extended.model.view_at(11_000).hud_freshness.is_none(),
        "a longer setting must not extend the deadline captured at loss"
    );
}

#[test]
fn s098_loss_age_starts_at_the_observation_even_without_an_intervening_view() {
    let root = tempfile::tempdir().unwrap();
    let harness = retention_harness(root.path(), 10);
    assert!(harness.model.view_at(0).hud_freshness.is_none());
    harness.game.signal_lost(1_000);

    assert_retained_hud(&harness.model.view_at(6_000), "signal unavailable", 5);
    assert_retained_hud(&harness.model.view_at(10_999), "signal unavailable", 9);
    assert!(harness.model.view_at(11_000).hud_freshness.is_none());
}

#[test]
fn model_uses_the_injected_clock_not_its_own() {
    // The model must stamp fishing time on the shared clock it is given (the same
    // origin the pixel-bus worker evaluates against), not on a clock it creates
    // itself. A model built with an origin 500 ms in the past reports at least
    // 500 ms elapsed immediately.
    let dir = tempfile::tempdir().unwrap();
    let past = Instant::now() - Duration::from_millis(500);
    let model = model_with_clock(dir.path(), past);
    assert!(
        model.now_ms() >= 500,
        "now_ms {} should reflect the injected origin",
        model.now_ms()
    );
}

#[test]
fn model_projects_runtime_context_and_dormant_live_fields_truthfully() {
    use eso_weave::game::{
        FocusObservation, GameRuntime, Presence, ProcessObservation, SurfaceObservation,
    };

    let root = tempfile::tempdir().unwrap();
    let model = model_with_beacon_root(root.path());
    let initial = model.view();
    assert_eq!(initial.runtime_line.state_text, "Unknown");
    assert_eq!(initial.menu.state, "Unknown");
    assert_eq!(initial.combat.state, "Game not active");
    assert_eq!(initial.resources.health.text, "Game not active");
    assert_eq!(
        initial.resources.health.presentation,
        ResourcePresentation::Dormant
    );
    assert_eq!(initial.beacon_signal_line.state_text, "Unknown");
    assert_eq!(initial.weapon_bar.active_bar, "Game not active");
    assert_eq!(initial.world.state, "Game not active");
    assert!(initial
        .skills
        .iter()
        .all(|skill| skill.cooldown.text == "Game not active"));

    let game = model.game_state();
    game.update_processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Present,
            focus: FocusObservation::Focused,
        },
        0,
    );
    assert_eq!(game.snapshot().runtime, GameRuntime::Active);
    let unavailable = model.view();
    assert_eq!(unavailable.menu.state, "Signal unavailable");
    assert_eq!(
        unavailable.resources.health.presentation,
        ResourcePresentation::Unavailable
    );
    assert_eq!(unavailable.beacon_signal_line.state_text, "Not detected");
    assert_eq!(unavailable.world.state, "Not detected");
    game.observe_heartbeat(0);
    game.observe_surface(SurfaceObservation::Observed(MenuSurface::None), 0);
    game.observe_world(WorldState::Active);
    let active = model.view();
    assert_eq!(active.runtime_line.state_text, "Active");
    assert_eq!(active.menu.state, "Gameplay");
    assert_eq!(active.beacon_signal_line.state_text, "Signal detected");
    assert_eq!(active.world.state, "Active");
}

#[test]
fn toggle_suspend_intent_flips_input_engine() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    assert_eq!(model.view().app_state.indicator, "Running");
    model.apply_intent(UiIntent::ToggleSuspend);
    assert_eq!(model.view().app_state.indicator, "Suspended");
    model.apply_intent(UiIntent::ToggleSuspend);
    assert_eq!(model.view().app_state.indicator, "Running");
}

#[test]
fn s060_toggle_suspend_cancels_fishing_without_clearing_request() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    model.apply_intent(UiIntent::SetFishing(true));
    assert_eq!(model.view().fishing_line.state_text, "Casting");

    model.apply_intent(UiIntent::ToggleSuspend);
    let suspended = model.view();
    assert_eq!(suspended.fishing_line.state_text, "Idle (suspended)");
    assert_eq!(suspended.fishing.button, "Stop Fishing");

    model.apply_intent(UiIntent::ToggleSuspend);
    let resumed = model.view();
    assert_eq!(resumed.fishing_line.state_text, "Idle (suspended)");
    assert_eq!(resumed.fishing.button, "Stop Fishing");
}

#[test]
fn system_state_disclosure_intent_updates_persisted_ui_preferences() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    assert!(model.ui_prefs().system_state_expanded);

    model.apply_intent(UiIntent::SetSystemStateExpanded(false));
    assert!(!model.ui_prefs().system_state_expanded);

    model.apply_intent(UiIntent::SetSystemStateExpanded(true));
    assert!(model.ui_prefs().system_state_expanded);
}

#[test]
fn set_fishing_intent_enables_controller() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    assert_eq!(model.view().fishing.button, "Go Fish");
    model.apply_intent(UiIntent::SetFishing(true));
    assert_eq!(model.view().fishing.button, "Stop Fishing");
    model.apply_intent(UiIntent::SetFishing(false));
    assert_eq!(model.view().fishing.button, "Go Fish");
}

#[test]
fn set_auto_potion_intent_separates_request_from_effective_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    let initial = model.view();
    assert!(!initial.auto_potion_requested);
    assert_eq!(initial.auto_potion.text, "Off");

    model.apply_intent(UiIntent::SetAutoPotion(true));
    let requested = model.view();
    assert!(requested.auto_potion_requested);
    assert_eq!(requested.auto_potion.text, "Dormant: game inactive");

    model.apply_intent(UiIntent::SetAutoPotion(false));
    let disabled = model.view();
    assert!(!disabled.auto_potion_requested);
    assert_eq!(disabled.auto_potion.text, "Off");
}

#[test]
fn install_and_uninstall_beacon_intents() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    assert_eq!(model.view().beacon_condition, BeaconCondition::NotInstalled);
    assert!(model
        .view()
        .beacon_line
        .state_text
        .starts_with("Not installed"));
    assert!(!model.view().beacon_line.state_text.contains("Data Details"));
    let canonical = model.player_state_publisher().current().document(1);
    assert_eq!(
        canonical["application"]["addons"]["data"]["value"]["ownership"],
        "none"
    );
    assert_eq!(
        canonical["application"]["addons"]["data"]["value"]["remediation"],
        "install"
    );

    model.apply_intent(UiIntent::InstallBeacon);
    assert_eq!(
        model.view().beacon_condition,
        BeaconCondition::InstalledCurrent
    );
    assert!(model.view().uninstall_enabled);
    let installed = model.player_state_publisher().current().document(1);
    assert_eq!(
        installed["application"]["addons"]["data"]["value"]["ownership"],
        "eso_weave"
    );

    model.apply_intent(UiIntent::UninstallBeacon);
    assert_eq!(model.view().beacon_condition, BeaconCondition::NotInstalled);
    assert!(!model.view().uninstall_enabled);
    let removed = model.player_state_publisher().current().document(1);
    assert_eq!(
        removed["application"]["addons"]["data"]["value"]["ownership"],
        "none"
    );
}

#[test]
fn s130_combined_lifecycle_updates_compatibility_alias_without_an_extra_ui_action() {
    let root = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(root.path());
    model.apply_intent(UiIntent::InstallBeacon);
    assert_eq!(
        model.view().beacon_condition,
        BeaconCondition::InstalledCurrent
    );
    let document = model.player_state_publisher().current().document(1);
    assert_eq!(
        document["application"]["addons"]["data"]["value"]["compatible"],
        true
    );
    let control = model.data_maintenance_control();
    let native = control.register_native_job(root.path());
    let catalog = control.register_catalog_job(root.path());
    model.apply_intent(UiIntent::UninstallBeacon);
    assert!(native.is_cancelled());
    assert!(catalog.is_cancelled());
    assert!(!control.controls_enabled());
    assert_eq!(model.view().beacon_condition, BeaconCondition::NotInstalled);
}

#[test]
fn s130_stale_uninstall_is_idempotent_for_an_already_absent_combined_target() {
    let root = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(root.path());
    model.apply_intent(UiIntent::InstallBeacon);
    std::fs::remove_dir_all(root.path().join(beacon::SUBFOLDER)).unwrap();
    model.apply_intent(UiIntent::UninstallBeacon);
    assert_eq!(model.view().beacon_condition, BeaconCondition::NotInstalled);
    assert!(!model.data_maintenance_control().controls_enabled());
}

#[test]
fn s130_unmanaged_combined_package_rejects_stale_mutation_intents() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join(beacon::SUBFOLDER);
    std::fs::create_dir_all(&target).unwrap();
    let manifest = b"## Title: Foreign PixelBeacon\n";
    std::fs::write(target.join(beacon::MANIFEST_FILE), manifest).unwrap();
    let mut model = model_with_beacon_root(root.path());
    assert_eq!(model.view().beacon_condition, BeaconCondition::Unmanaged);
    assert!(!model.view().uninstall_enabled);
    for intent in [
        UiIntent::InstallBeacon,
        UiIntent::UpdateBeacon,
        UiIntent::UninstallBeacon,
    ] {
        model.apply_intent(intent);
    }
    assert_eq!(
        std::fs::read(target.join(beacon::MANIFEST_FILE)).unwrap(),
        manifest
    );
    assert_eq!(model.view().beacon_condition, BeaconCondition::Unmanaged);
    assert!(!model.data_maintenance_control().controls_enabled());
}

#[test]
fn s129_beacon_update_refuses_unexpected_inventory_and_preserves_exact_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());

    model.apply_intent(UiIntent::InstallBeacon);
    assert_eq!(
        model.view().beacon_condition,
        BeaconCondition::InstalledCurrent
    );
    let retained = dir.path().join(beacon::SUBFOLDER).join("retained.txt");
    std::fs::write(&retained, "user data").unwrap();

    let manifest_path = dir
        .path()
        .join(beacon::SUBFOLDER)
        .join(beacon::MANIFEST_FILE);
    let lua_path = dir.path().join(beacon::SUBFOLDER).join(beacon::LUA_FILE);
    let before_manifest = std::fs::read(&manifest_path).unwrap();
    let before_lua = std::fs::read(&lua_path).unwrap();

    // A marker cannot authorize modification of an unexpected package inventory.
    model.apply_intent(UiIntent::UpdateBeacon);
    assert_eq!(model.view().beacon_condition, BeaconCondition::Unmanaged);
    assert!(!model.view().uninstall_enabled);
    assert_eq!(std::fs::read(manifest_path).unwrap(), before_manifest);
    assert_eq!(std::fs::read(lua_path).unwrap(), before_lua);
    assert_eq!(std::fs::read_to_string(retained).unwrap(), "user data");
}

#[test]
fn s060_unmanaged_beacon_has_no_actions_and_stale_intents_preserve_files() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join(beacon::SUBFOLDER);
    std::fs::create_dir_all(&target).unwrap();
    let manifest = b"## Title: Foreign PixelBeacon\n## Version: 7\n";
    let lua = b"-- user owned\n";
    std::fs::write(target.join(beacon::MANIFEST_FILE), manifest).unwrap();
    std::fs::write(target.join(beacon::LUA_FILE), lua).unwrap();
    let mut model = model_with_beacon_root(root.path());

    let view = model.view();
    assert_eq!(view.beacon_condition, BeaconCondition::Unmanaged);
    assert_eq!(beacon_primary_action(view.beacon_condition), None);
    assert!(!view.uninstall_enabled);

    model.apply_intent(UiIntent::InstallBeacon);
    model.apply_intent(UiIntent::UpdateBeacon);
    model.apply_intent(UiIntent::UninstallBeacon);

    assert_eq!(
        std::fs::read(target.join(beacon::MANIFEST_FILE)).unwrap(),
        manifest
    );
    assert_eq!(std::fs::read(target.join(beacon::LUA_FILE)).unwrap(), lua);
    assert_eq!(model.view().beacon_condition, BeaconCondition::Unmanaged);
}

#[test]
fn log_filter_and_settings_level_stay_linked() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());

    // Changing the live-log dropdown also changes the settings Log level.
    model.apply_intent(UiIntent::SetLogFilter(LevelName::Debug));
    assert_eq!(model.view().log_filter, LevelName::Debug);
    assert_eq!(model.settings_form().logging.level, LevelName::Debug);

    // Applying a settings Log level updates the live-log dropdown.
    let mut form = model.settings_form();
    form.logging.level = LevelName::Warn;
    model.apply_intent(UiIntent::ApplySettings(Box::new(form)));
    assert_eq!(model.view().log_filter, LevelName::Warn);

    // Hiding or showing the live-log panel does not change the verbosity.
    model.apply_intent(UiIntent::ToggleLogPanel(true));
    model.apply_intent(UiIntent::ToggleLogPanel(false));
    assert_eq!(model.settings_form().logging.level, LevelName::Warn);
}

#[test]
fn applying_settings_refreshes_the_live_auto_potion_controller() {
    let dir = tempfile::tempdir().unwrap();
    let (mut model, potion, _reader_updates, _dispatch) =
        model_with_clock_and_potion(dir.path(), Instant::now());
    let mut form = model.settings_form();
    form.potion.health = eso_weave::potion::ResourceWatch {
        enabled: true,
        threshold: 42,
    };
    form.potion.ultimate = eso_weave::potion::ResourceWatch {
        enabled: true,
        threshold: 73,
    };
    form.potion.retry_interval_ms = 2345;

    model.apply_intent(UiIntent::ApplySettings(Box::new(form)));

    let config = *potion.lock().unwrap().config();
    assert!(config.health.enabled);
    assert_eq!(config.health.threshold, 42);
    assert!(config.ultimate.enabled);
    assert_eq!(config.ultimate.threshold, 73);
    assert_eq!(config.retry_interval_ms, 2345);
}

#[test]
fn s062_applying_settings_refreshes_live_fishing_and_reader_fields() {
    let dir = tempfile::tempdir().unwrap();
    let (mut model, _potion, reader_updates, _dispatch) =
        model_with_clock_and_potion(dir.path(), Instant::now());
    let mut form = model.settings_form();
    form.fishing = FishingConfig {
        arm_timeout_ms: 7_000,
        reel_delay_ms: 250,
        recast_delay_ms: 2_000,
        ..FishingConfig::default()
    };
    form.reader.tolerance = 7;
    form.reader.interval_fishing_ms = 75;
    form.reader.interval_idle_ms = 750;
    form.reader.block_px = 32;

    model.apply_intent(UiIntent::ApplySettings(Box::new(form)));

    assert_eq!(model.runtime_fishing_config().reel_delay_ms, 250);
    let reader = model.runtime_reader_config();
    assert_eq!(reader.tolerance, 7);
    assert_eq!(reader.interval_fishing_ms, 75);
    assert_eq!(reader.interval_idle_ms, 750);
    assert_eq!(
        reader.block_px, 16,
        "running geometry stays at startup size"
    );
    assert_eq!(
        reader_updates.try_recv().unwrap(),
        LiveReaderConfig {
            tolerance: 7,
            interval_fishing_ms: 75,
            interval_idle_ms: 750,
        }
    );
    assert!(
        reader_updates.try_recv().is_err(),
        "one complete update expected"
    );
}

#[test]
fn s062_disconnected_reader_update_keeps_restart_recovery_and_reports_warning() {
    let dir = tempfile::tempdir().unwrap();
    let (mut model, _potion, reader_updates, dispatch) =
        model_with_clock_and_potion(dir.path(), Instant::now());
    drop(reader_updates);
    let before = model.runtime_reader_config();
    let mut form = model.settings_form();
    form.reader.tolerance = 9;
    form.reader.interval_fishing_ms = 0;

    tracing::dispatcher::with_default(&dispatch, || {
        model.apply_intent(UiIntent::ApplySettings(Box::new(form)));
    });

    assert_eq!(model.runtime_reader_config(), before);
    assert_eq!(model.settings_form().reader.tolerance, 9);
    assert_eq!(model.settings_form().reader.interval_fishing_ms, 100);
    assert!(model.log_handle().recent(20).iter().any(|event| {
        event.message.contains(
            "reader settings were saved but the live reader update channel is unavailable",
        )
    }));

    let flushed = model.maybe_flush(Instant::now() + Duration::from_secs(1));
    assert!(flushed.wrote);
    let stored = eso_weave::config::load(dir.path());
    assert!(stored.notices.is_empty());
    let (stored_form, notices) = eso_weave::app::SettingsForm::load(&stored.settings);
    assert!(notices.is_empty());
    assert_eq!(stored_form.reader.tolerance, 9);
    assert_eq!(stored_form.reader.interval_fishing_ms, 100);
}

#[test]
fn s062_changed_fishing_settings_turn_off_requested_work_but_no_op_edits_do_not() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    model.apply_intent(UiIntent::SetFishing(true));
    assert!(model.fishing_on());

    let unchanged = model.settings_form();
    model.apply_intent(UiIntent::ApplySettings(Box::new(unchanged)));
    assert!(
        model.fishing_on(),
        "an unchanged form must not interrupt Fishing"
    );

    let mut changed = model.settings_form();
    changed.fishing.reel_delay_ms += 1;
    model.apply_intent(UiIntent::ApplySettings(Box::new(changed)));

    assert!(!model.fishing_on());
    assert_eq!(
        model.view().fishing_line.state_text,
        "Idle (settings changed)"
    );
    assert_eq!(model.view().fishing.button, "Go Fish");
}

#[test]
fn drafted_block_size_does_not_relabel_the_running_reader_geometry() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());
    assert_eq!(model.runtime_block_px(), 16);

    let mut form = model.settings_form();
    form.reader.block_px = 32;
    model.apply_intent(UiIntent::ApplySettings(Box::new(form)));

    assert_eq!(model.settings_form().reader.block_px, 32);
    assert_eq!(model.runtime_block_px(), 16);
}

#[test]
fn modal_extent_fits_small_grows_and_caps() {
    // A small window: the modal fits inside it (about max_frac of the window).
    let small = modal_extent(480.0, 440.0, 1000.0, 0.92);
    assert!(
        small <= 480.0 * 0.92 + 0.5,
        "small modal must fit the window"
    );

    // A mid window (below the pixel cap): more pixels than the small window, but a
    // smaller fraction of the window.
    let mid = modal_extent(1000.0, 440.0, 1000.0, 0.92);
    assert!(mid > small, "modal grows in pixels with the window");
    assert!(mid < 1000.0, "mid window is below the pixel cap");
    assert!(
        mid / 1200.0 < small / 480.0,
        "modal occupies a smaller fraction as the window grows"
    );

    // A very large window: capped at max_px.
    let large = modal_extent(6000.0, 440.0, 1000.0, 0.92);
    assert_eq!(large, 1000.0, "modal is capped at max_px");
}

#[test]
fn edit_skill_intent_updates_weave_config() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_with_beacon_root(dir.path());

    model.apply_intent(UiIntent::EditSkill(1, SkillEdit::Active(false)));
    assert!(!model.view().skills[0].active);

    model.apply_intent(UiIntent::EditSkill(
        1,
        SkillEdit::WeaveType(WeaveType::HeavyAttack),
    ));
    assert_eq!(model.view().skills[0].weave_type, WeaveType::HeavyAttack);

    model.apply_intent(UiIntent::EditSkill(1, SkillEdit::OverrideDWeave(Some(200))));
    assert_eq!(model.view().skills[0].override_d_weave, Some(200));

    model.apply_intent(UiIntent::EditSkill(1, SkillEdit::OverrideDWeave(None)));
    assert_eq!(model.view().skills[0].override_d_weave, None);
}

// Slice 031: the combat readout.

#[test]
fn combat_view_shows_both_states_and_unknown() {
    let in_combat = combat_view(CombatSignal::InCombat);
    assert!(in_combat.detected);
    assert_eq!(in_combat.state, "In combat");
    assert_eq!(in_combat.role, StatusRole::Active);

    let out = combat_view(CombatSignal::OutOfCombat);
    assert!(out.detected);
    assert_eq!(out.state, "Out of combat");
    assert_eq!(out.role, StatusRole::Active);

    // The unavailable case renders exactly as the weapon-bar readout renders its
    // own, so the two adjacent fields read with one convention.
    let unknown = combat_view(CombatSignal::Unknown);
    assert!(!unknown.detected);
    assert_eq!(unknown.state, "Not detected");
    assert_eq!(unknown.role, StatusRole::Muted);
}

#[test]
fn routing_a_combat_event_stores_it_without_touching_fishing() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    fishing.set_enabled(true, 0, &mut sink);
    assert_eq!(fishing.state(), FishingState::Armed);

    route_reader_event(
        PixelBusEvent::Combat(CombatSignal::InCombat),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.combat(), CombatSignal::InCombat);
    assert_eq!(
        fishing.state(),
        FishingState::Armed,
        "combat state does not touch fishing"
    );
}

#[test]
fn routing_a_layout_event_stores_it_for_display_only() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);
    let layout = LayoutState::Ready(BusLayout::negotiated(120).unwrap());

    route_reader_event(
        PixelBusEvent::Layout(layout),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );

    assert_eq!(weave.layout(), layout);
    assert_eq!(fishing.state(), FishingState::Disabled);
}

// Slice 032: the menu-gate readout and routing.

#[test]
fn menu_view_names_each_surface_and_marks_gating() {
    let gameplay = menu_view(MenuSurface::None);
    assert!(!gameplay.gating);
    assert_eq!(gameplay.state, "Gameplay");
    assert_eq!(gameplay.role, StatusRole::Muted);

    let map = menu_view(MenuSurface::Map);
    assert!(map.gating);
    assert_eq!(map.state, "Map");
    assert_eq!(map.role, StatusRole::Active);

    let chat = menu_view(MenuSurface::ChatEntry);
    assert!(chat.gating);
    assert_eq!(chat.state, "Chat entry");

    // The unenumerated surface still reads as gating, so the operator can see why
    // the application stopped intercepting even when it cannot name the screen.
    let other = menu_view(MenuSurface::Other);
    assert!(other.gating);
    assert_eq!(other.state, "Other menu");
    assert_eq!(other.role, StatusRole::Active);
}

#[test]
fn routing_a_menu_event_gates_both_synthesis_paths() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    assert!(
        input.is_menu_gated(),
        "missing startup evidence must be gated"
    );

    route_reader_event(
        PixelBusEvent::MenuGate(Some(MenuSurface::Mail)),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert!(input.is_menu_gated());
    assert_eq!(weave.menu(), MenuSurface::Mail);

    // Returning to gameplay releases it.
    route_reader_event(
        PixelBusEvent::MenuGate(Some(MenuSurface::None)),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    assert!(!input.is_menu_gated());
    assert_eq!(weave.menu(), MenuSurface::None);

    // Missing or corrupt surface evidence is not gameplay and must fail closed.
    route_reader_event(
        PixelBusEvent::MenuGate(None),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        3,
        &mut sink,
    );
    assert!(input.is_menu_gated());

    potion.set_game_active(true);
    potion.set_focused(true);
    potion.on_heartbeat();
    potion.set_enabled(true);
    let mut potion_sink = eso_weave::potion::MockAutoPotionSink::new();
    assert_eq!(
        potion.tick(
            eso_weave::potion::PotionReadings {
                resources: ResourceSet::new_unknown(),
                ultimate: UltimateTelemetry::new_unknown(),
                quickslot: QuickslotState::new_unknown(),
            },
            3,
            &mut potion_sink,
        ),
        AutoPotionState::Blocked(BlockReason::GameContext)
    );
}

// Slice 033: the resource readouts and routing.

#[test]
fn resource_view_distinguishes_observed_empty_from_unavailable() {
    let full = resource_view(ResourceLevel::Percent(100));
    assert_eq!(full.presentation, ResourcePresentation::Observed(100));
    assert_eq!(full.percent(), Some(100));
    assert_eq!(full.fraction(), Some(1.0));
    assert_eq!(full.text, "100%");
    assert_eq!(full.role, StatusRole::Active);

    // Zero is a real reading, not an absent one. It must render as a number and
    // stay in the detected role, or an empty pool would look like a missing addon.
    let empty = resource_view(ResourceLevel::Percent(0));
    assert_eq!(empty.presentation, ResourcePresentation::Observed(0));
    assert_eq!(empty.percent(), Some(0));
    assert_eq!(empty.fraction(), Some(0.0));
    assert_eq!(empty.text, "0%");
    assert_eq!(empty.role, StatusRole::Active);

    let unknown = resource_view(ResourceLevel::Unknown);
    assert_eq!(unknown.presentation, ResourcePresentation::Unavailable);
    assert_eq!(unknown.percent(), None);
    assert_eq!(unknown.text, "Signal unavailable");
    assert_eq!(unknown.role, StatusRole::Warning);
}

#[test]
fn resource_low_state_comes_only_from_an_enabled_watch() {
    let enabled = ResourceWatch {
        enabled: true,
        threshold: 35,
    };
    let disabled = ResourceWatch {
        enabled: false,
        threshold: 35,
    };

    let low = resource_view_with_watch(ResourceLevel::Percent(35), enabled);
    assert_eq!(low.presentation, ResourcePresentation::Low(35));
    assert_eq!(low.text, "Low: 35%");
    assert_eq!(low.role, StatusRole::Warning);

    let above = resource_view_with_watch(ResourceLevel::Percent(36), enabled);
    assert_eq!(above.presentation, ResourcePresentation::Observed(36));

    let unwatched = resource_view_with_watch(ResourceLevel::Percent(1), disabled);
    assert_eq!(unwatched.presentation, ResourcePresentation::Observed(1));
}

#[test]
fn resource_boundary_fractions_are_exact() {
    for (percent, fraction) in [(0, 0.0), (1, 0.01), (50, 0.5), (99, 0.99), (100, 1.0)] {
        let view = resource_view(ResourceLevel::Percent(percent));
        assert_eq!(view.percent(), Some(percent));
        assert_eq!(view.fraction(), Some(fraction));
        assert_eq!(view.text, format!("{percent}%"));
    }
}

#[test]
fn routing_a_resource_event_stores_it_without_touching_fishing() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    fishing.set_enabled(true, 0, &mut sink);
    assert_eq!(fishing.state(), FishingState::Armed);

    let set = ResourceSet {
        health: ResourceLevel::Percent(42),
        stamina: ResourceLevel::Percent(7),
        magicka: ResourceLevel::Unknown,
    };
    route_reader_event(
        PixelBusEvent::Resources(set),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.resources(), set);
    assert_eq!(
        fishing.state(),
        FishingState::Armed,
        "resources do not touch fishing"
    );
    assert!(
        input.is_menu_gated(),
        "resources do not touch the input gate"
    );
}

#[test]
fn routing_an_ultimate_event_preserves_the_single_current_evidence_authority() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion =
        eso_weave::potion::AutoPotionController::new(eso_weave::potion::AutoPotionConfig {
            ultimate: eso_weave::potion::ResourceWatch {
                enabled: true,
                threshold: 50,
            },
            ..eso_weave::potion::AutoPotionConfig::default()
        });
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);
    fishing.set_enabled(true, 0, &mut sink);
    let ultimate = UltimateTelemetry {
        current: UltimateValue::Points(185),
        maximum: UltimateValue::Points(500),
        front_cost: UltimateValue::Points(200),
        back_cost: UltimateValue::Points(125),
    };
    route_reader_event(
        PixelBusEvent::Ultimate(ultimate),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.ultimate(), ultimate);
    assert_eq!(potion.state(), AutoPotionState::Off);
    assert_eq!(fishing.state(), FishingState::Armed);
    assert!(input.is_menu_gated());

    potion.set_game_active(true);
    potion.set_focused(true);
    potion.on_heartbeat();
    potion.set_gated(false);
    potion.set_life_state(LifeState::Alive);
    potion.set_world_state(WorldState::Active);
    potion.set_travel_state(TravelState::Inactive);
    potion.set_movement(MovementSignal::OnFoot);
    potion.set_enabled(true);
    let mut potion_sink = eso_weave::potion::MockAutoPotionSink::new();
    assert_eq!(
        potion.tick(
            eso_weave::potion::PotionReadings {
                resources: ResourceSet::new_unknown(),
                ultimate: weave.ultimate(),
                quickslot: QuickslotState {
                    classification: QuickslotClassification::Potion(
                        QuickslotPotionAvailability::Usable,
                    ),
                    cooldown: SlotCooldown::Ready,
                    item_id: Some(1),
                },
            },
            10_000,
            &mut potion_sink,
        ),
        AutoPotionState::Triggered(TriggerCause {
            resource: AutoPotionResource::Ultimate,
            observed_percent: 37,
            threshold_percent: 50,
        })
    );
}

// Slice 039: the auto-potion gates reach the controller by the routing path.

#[test]
fn a_menu_gate_event_gates_the_potion_controller_directly() {
    // FR-009 and the slice 032 lesson. The controller synthesizes on its own
    // timers and never passes through interception, so gating the input engine
    // alone would leave it firing into a chat message being composed.
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    route_reader_event(
        PixelBusEvent::MenuGate(Some(MenuSurface::Inventory)),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert!(input.is_menu_gated(), "the input engine should be gated");

    // The controller's own gate is what matters here, and it is only observable
    // through the rule: with the gate set, an otherwise eligible tick is blocked
    // as Gated rather than firing.
    potion.set_game_active(true);
    potion.set_focused(true);
    potion.on_heartbeat();
    potion.set_enabled(true);
    let mut potion_sink = eso_weave::potion::MockAutoPotionSink::new();
    let readings = eso_weave::potion::PotionReadings {
        resources: ResourceSet {
            health: ResourceLevel::Percent(0),
            stamina: ResourceLevel::Percent(0),
            magicka: ResourceLevel::Percent(0),
        },
        ultimate: UltimateTelemetry::new_unknown(),
        quickslot: QuickslotState {
            classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
            cooldown: SlotCooldown::Ready,
            item_id: Some(1),
        },
    };
    assert_eq!(
        potion.tick(readings, 1000, &mut potion_sink),
        AutoPotionState::Blocked(BlockReason::GameContext)
    );
    assert!(potion_sink.ops.is_empty());
}

#[test]
fn a_signal_lost_event_blocks_auto_potion_without_clearing_the_request() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    potion.set_game_active(true);
    potion.set_focused(true);
    potion.on_heartbeat();
    potion.set_enabled(true);
    assert!(potion.enabled());

    route_reader_event(
        PixelBusEvent::SignalLost,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert!(potion.enabled());
    assert_eq!(
        potion.state(),
        AutoPotionState::Blocked(BlockReason::BeaconUnavailable)
    );

    route_reader_event(
        PixelBusEvent::Heartbeat,
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        2,
        &mut sink,
    );
    let mut potion_sink = eso_weave::potion::MockAutoPotionSink::new();
    assert_eq!(
        potion.tick(
            eso_weave::potion::PotionReadings {
                resources: ResourceSet::new_unknown(),
                ultimate: UltimateTelemetry::new_unknown(),
                quickslot: QuickslotState::new_unknown(),
            },
            2,
            &mut potion_sink,
        ),
        AutoPotionState::Blocked(BlockReason::GameContext),
        "heartbeat must not substitute for a fresh gameplay-surface observation"
    );

    route_reader_event(
        PixelBusEvent::MenuGate(Some(MenuSurface::None)),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        3,
        &mut sink,
    );
    assert_eq!(
        potion.tick(
            eso_weave::potion::PotionReadings {
                resources: ResourceSet::new_unknown(),
                ultimate: UltimateTelemetry::new_unknown(),
                quickslot: QuickslotState::new_unknown(),
            },
            3,
            &mut potion_sink,
        ),
        AutoPotionState::Blocked(BlockReason::PlayerUnavailable(LifeState::Unknown)),
        "gameplay-surface evidence cannot release the independent life-state gate"
    );

    route_reader_event(
        PixelBusEvent::Life(LifeState::Alive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    route_reader_event(
        PixelBusEvent::World(WorldState::Active),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    route_reader_event(
        PixelBusEvent::Travel(TravelState::Inactive),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        4,
        &mut sink,
    );
    assert_eq!(
        potion.tick(
            eso_weave::potion::PotionReadings {
                resources: ResourceSet::new_unknown(),
                ultimate: UltimateTelemetry::new_unknown(),
                quickslot: QuickslotState::new_unknown(),
            },
            4,
            &mut potion_sink,
        ),
        AutoPotionState::Blocked(BlockReason::NoWatchedResource),
        "fresh gameplay, life, world, and travel evidence may release all blockers"
    );
}

#[test]
fn s043_auto_potion_view_names_every_effective_family() {
    let cases = [
        (AutoPotionState::Off, "Off", StatusRole::Muted),
        (
            AutoPotionState::Dormant(DormantReason::GameInactive),
            "Dormant: game inactive",
            StatusRole::Muted,
        ),
        (
            AutoPotionState::Dormant(DormantReason::Unfocused),
            "Dormant: game unfocused",
            StatusRole::Muted,
        ),
        (
            AutoPotionState::Blocked(BlockReason::BeaconUnavailable),
            "Blocked: beacon unavailable",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::Suspended),
            "Blocked: input suspended",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::GameContext),
            "Blocked: game context",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::Sprinting),
            "Blocked: sprinting",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::NoWatchedResource),
            "Blocked: no watched resource",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::ResourcesUnavailable),
            "Blocked: resources unavailable",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::QuickslotUnavailable),
            "Blocked: quickslot unavailable",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::NoPotion),
            "Blocked: no potion selected",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::PotionUnavailable),
            "Blocked: potion unavailable",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::PotionCooldown),
            "Blocked: potion cooldown",
            StatusRole::Warning,
        ),
        (
            AutoPotionState::Blocked(BlockReason::RetryInterval),
            "Blocked: retry interval",
            StatusRole::Warning,
        ),
        (AutoPotionState::Ready, "Ready", StatusRole::Healthy),
    ];
    for (state, expected_text, expected_role) in cases {
        let view = auto_potion_view(state);
        assert_eq!(view.text, expected_text);
        assert_eq!(view.role, expected_role);
    }

    let triggered = auto_potion_view(AutoPotionState::Triggered(TriggerCause {
        resource: AutoPotionResource::Health,
        observed_percent: 20,
        threshold_percent: 35,
    }));
    assert_eq!(triggered.text, "Triggered: Health at 20% (threshold 35%)");
    assert_eq!(triggered.role, StatusRole::Active);

    let ultimate = auto_potion_view(AutoPotionState::Triggered(TriggerCause {
        resource: AutoPotionResource::Ultimate,
        observed_percent: 35,
        threshold_percent: 35,
    }));
    assert_eq!(ultimate.text, "Triggered: Ultimate at 35% (threshold 35%)");
    assert_eq!(ultimate.role, StatusRole::Active);
}

#[test]
fn sprinting_has_a_truthful_warning_movement_view() {
    let view = movement_view(MovementSignal::Sprinting);
    assert!(view.detected);
    assert_eq!(view.state, "Sprinting");
    assert_eq!(view.role, StatusRole::Warning);
}

// Slice 042: the explicitly classified quickslot readout.

#[test]
fn quickslot_view_shows_potion_availability_and_cooldown_independently() {
    let view = quickslot_view(QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::Ready,
        item_id: Some(64_500),
    });
    assert_eq!(view.cooldown.text, "Ready");
    assert_eq!(view.cooldown.role, StatusRole::Active);
    assert_eq!(view.state.text, "Potion");
    assert_eq!(view.availability.text, "Usable");
    assert_eq!(view.availability.role, StatusRole::Active);

    let counting = quickslot_view(QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::RemainingMs(4500),
        item_id: Some(1),
    });
    assert_eq!(counting.cooldown.text, "4.5s");
    assert_eq!(counting.cooldown.role, StatusRole::Warning);
}

#[test]
fn quickslot_view_names_unavailable_empty_and_non_potion_states() {
    let view = quickslot_view(QuickslotState::new_unknown());
    assert_eq!(view.state.text, "Not detected");
    assert_eq!(view.availability.text, "Not applicable");

    for (classification, expected) in [
        (QuickslotClassification::Empty, "Empty"),
        (
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::Collectible),
            "Non-potion (Collectible)",
        ),
        (
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::LegacyProtocol),
            "Addon update required",
        ),
        (
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::CorruptProtocol),
            "Unreadable signal",
        ),
    ] {
        let state = QuickslotState {
            classification,
            cooldown: SlotCooldown::Ready,
            item_id: Some(1),
        };
        let view = quickslot_view(state);
        assert_eq!(view.state.text, expected);
        assert_eq!(view.cooldown.text, "Not applicable");
    }
}

#[test]
fn quickslot_view_classification_survives_missing_identity() {
    let view = quickslot_view(QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::RemainingMs(2000),
        item_id: None,
    });
    assert_eq!(view.cooldown.text, "2.0s");
    assert_eq!(view.cooldown.role, StatusRole::Warning);
    assert_eq!(view.state.text, "Potion");
    assert_eq!(view.availability.text, "Usable");
}

#[test]
fn quickslot_events_reach_the_engine_and_nothing_else() {
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = active_fishing_controller();
    let mut potion = eso_weave::potion::AutoPotionController::new(
        eso_weave::potion::AutoPotionConfig::default(),
    );
    let mut sink = MockFishingSink::new();
    let (input, _input_rx) = InputEngine::new(BindingTable::default(), 16);

    fishing.set_enabled(true, 0, &mut sink);
    assert_eq!(fishing.state(), FishingState::Armed);

    let state = QuickslotState {
        classification: QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        cooldown: SlotCooldown::Ready,
        item_id: Some(0x12_3456),
    };
    route_reader_event(
        PixelBusEvent::Quickslot(state),
        &mut weave,
        &mut fishing,
        &mut potion,
        &input,
        1,
        &mut sink,
    );
    assert_eq!(weave.quickslot(), state);
    assert_eq!(
        fishing.state(),
        FishingState::Armed,
        "the quickslot does not touch fishing"
    );
    assert!(
        input.is_menu_gated(),
        "the quickslot does not touch the input gate"
    );
}

#[test]
fn s133_log_visibility_survives_immediate_close_and_stale_settings() {
    let root = tempfile::tempdir().unwrap();
    let mut harness = retention_harness(root.path(), 120);
    let stale = harness.model.settings_form();
    harness.model.apply_intent(UiIntent::SetLogHeight(222));
    harness.model.apply_intent(UiIntent::ToggleLogPanel(true));
    harness
        .model
        .apply_intent(UiIntent::ApplySettings(Box::new(stale)));
    harness.model.flush_session_now();
    let saved = eso_weave::config::load(root.path()).settings;
    assert_eq!(saved.ui["log_panel_open"], true);
    assert_eq!(saved.ui["log_panel_height"], 222);
    assert_eq!(saved.logging.level, LevelName::Info);
}

#[test]
fn s133_installed_beacon_status_has_no_routine_api_suffix() {
    let root = tempfile::tempdir().unwrap();
    beacon::install(
        root.path(),
        beacon::RunningState::NotRunning,
        beacon::DEFAULT_API_VERSION,
    )
    .unwrap();
    let model = model_with_beacon_root(root.path());
    assert_eq!(model.view().beacon_line.state_text, "Installed (current)");
    assert_eq!(model.view().beacon_line.role, StatusRole::Healthy);
}

fn reconstruct(settings: Settings, dir: &std::path::Path) -> AppModel {
    let (input, _) = InputEngine::new(BindingTable::default(), 16);
    let (_, log) = logging::build(&LoggingPrefs::default(), PathBuf::new());
    let (reader_tx, _) = std::sync::mpsc::channel();
    AppModel::new(
        Arc::new(input),
        Arc::new(Mutex::new(WeaveEngine::new(WeaveConfig::default()))),
        Arc::new(Mutex::new(FishingController::new(FishingConfig::default()))),
        Box::new(MockFishingSink::new()),
        Arc::new(Mutex::new(eso_weave::potion::AutoPotionController::new(
            eso_weave::potion::AutoPotionConfig::default(),
        ))),
        log,
        reader_tx,
        settings,
        Some(dir.to_path_buf()),
        Instant::now(),
    )
}

#[test]
fn s133_visibility_round_trips_through_model_reconstruction() {
    let root = tempfile::tempdir().unwrap();
    let mut model = reconstruct(Settings::default(), root.path());
    assert!(!model.view().log_panel_open);
    model.apply_intent(UiIntent::SetLogHeight(222));
    model.apply_intent(UiIntent::SetLogFilter(LevelName::Debug));
    for open in [true, true, false, false, true] {
        model.apply_intent(UiIntent::ToggleLogPanel(open));
        assert!(model.flush_session_now());
        model = reconstruct(eso_weave::config::load(root.path()).settings, root.path());
        assert_eq!(model.view().log_panel_open, open);
        assert_eq!(model.ui_prefs().log_panel_height, 222);
        assert_eq!(model.view().log_filter, LevelName::Debug);
    }
}

#[test]
fn s133_api_warning_uses_installed_declarations_and_current_environment() {
    use eso_weave::beacon::api_check::{ApiCheckOutcome, GameVersion, VersionEvidence};
    let root = tempfile::tempdir().unwrap();
    beacon::install(
        root.path(),
        beacon::RunningState::NotRunning,
        beacon::DEFAULT_API_VERSION,
    )
    .unwrap();
    let mut model = model_with_beacon_root(root.path());
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let evidence = VersionEvidence {
        environment: Environment::Live,
        game_version: GameVersion::new([12, 1, 5, 0]),
        api_version: beacon::DEFAULT_API_VERSION,
        source_revision: [1; 20],
        source_updated_at: now,
        checked_at: now,
    };
    let apply = |model: &mut AppModel, evidence| {
        model.apply_api_check(ApiCheckOutcome {
            evidence: Some(evidence),
            last_known_api_version: 101051,
            last_seen_game_version: None,
            fresh: true,
        })
    };
    let manifest_path = root.path().join("PixelBeacon/PixelBeacon.txt");
    let original = std::fs::read_to_string(&manifest_path).unwrap();
    let with_apis = |apis: &str| {
        original
            .lines()
            .map(|line| {
                if line.starts_with("## APIVersion:") {
                    format!("## APIVersion: {apis}")
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    apply(&mut model, evidence);
    assert!(!model.view().beacon_line.state_text.contains("API"));
    std::fs::write(&manifest_path, with_apis("999999")).unwrap();
    assert_eq!(
        beacon::installed_api_support(root.path(), evidence.api_version),
        Some(false)
    );
    assert!(model
        .view()
        .beacon_line
        .state_text
        .contains("API unsupported"));
    assert_eq!(model.view().beacon_line.role, StatusRole::Warning);
    // The installed declaration can cover an API the embedded package does not.
    apply(
        &mut model,
        VersionEvidence {
            api_version: 999999,
            ..evidence
        },
    );
    assert!(!model.view().beacon_line.state_text.contains("API"));
    for unknown in [
        VersionEvidence {
            environment: Environment::Pts,
            ..evidence
        },
        VersionEvidence {
            checked_at: now - 31 * 86400,
            ..evidence
        },
    ] {
        apply(&mut model, unknown);
        assert!(!model.view().beacon_line.state_text.contains("API"));
    }
    apply(&mut model, evidence);
    for apis in ["", "invalid", "101051 invalid"] {
        std::fs::write(&manifest_path, with_apis(apis)).unwrap();
        assert_eq!(
            beacon::installed_api_support(root.path(), evidence.api_version),
            None
        );
        assert!(!model.view().beacon_line.state_text.contains("API"));
    }
    std::fs::write(
        &manifest_path,
        with_apis(&format!("999999 {}", evidence.api_version)),
    )
    .unwrap();
    assert_eq!(
        beacon::installed_api_support(root.path(), evidence.api_version),
        Some(true)
    );
    std::fs::remove_dir_all(root.path().join("PixelBeacon")).unwrap();
    assert!(!model.view().beacon_line.state_text.contains("API"));
}
