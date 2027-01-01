//! State-machine and safety tests for the Fishing Controller.
//!
//! The safety-critical behavior (SignalLost disables fishing rather than
//! blind-firing, and pending interacts are cancelled on leaving their state) is
//! exercised here against a stub detector, a mock sink, and an injected clock,
//! per constitution Principle II.

use eso_weave::config::NoticeKind;
use eso_weave::fishing::{
    map_event, BiteDetector, DetectorEvent, FishingConfig, FishingController, FishingSink,
    FishingState, MockFishingSink, RealFishingSink, StopReason, StubDetector,
};
use eso_weave::input::mock::MockBackend;
use eso_weave::input::{
    BindingTable, InputEngine, Key, KeyboardControl, ModifierSet, NativeAction, NativeBindingSet,
    NativeBindingState, NativeChord, NativeControl, Transition,
};
use eso_weave::pixelbus::{
    LifeState, MockSampler, PixelBusReader, ReaderConfig, RecoveryPath, Rgb, TravelState,
    WorldState,
};

fn controller() -> FishingController {
    let mut controller = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    controller.set_game_environment(true, true, 0, &mut sink);
    controller.set_life_state(LifeState::Alive);
    controller.set_world_state(WorldState::Active);
    controller.set_travel_state(TravelState::Inactive);
    controller.set_gated(false, 0, &mut sink);
    controller
}

fn publish_interact(input: &InputEngine) {
    let mut bindings = NativeBindingSet::new_unavailable();
    bindings.set(
        NativeAction::Interact,
        NativeBindingState::Valid(NativeChord {
            primary: NativeControl::Keyboard(KeyboardControl::E),
            modifiers: ModifierSet::EMPTY,
        }),
    );
    input.set_native_bindings(bindings);
}

struct RejectAfterSink {
    successful_attempts: usize,
    attempts: usize,
}

impl FishingSink for RejectAfterSink {
    fn interact(&mut self) -> bool {
        self.attempts += 1;
        self.attempts <= self.successful_attempts
    }
}

#[test]
fn s102_rejected_reel_stays_cancelled_while_fishing_is_disabled() {
    let cfg = FishingConfig::default();
    let mut controller = controller();
    let mut sink = RejectAfterSink {
        successful_attempts: 1,
        attempts: 0,
    };
    controller.set_enabled(true, 0, &mut sink);
    controller.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    controller.on_event(DetectorEvent::BiteDetected, 20, &mut sink);

    let reel_due = 20 + u64::from(cfg.reel_delay_ms);
    controller.tick(reel_due, &mut sink);
    assert_eq!(controller.state(), FishingState::Disabled);
    assert_eq!(
        controller.stop_reason(),
        Some(StopReason::InteractUnavailable)
    );
    assert_eq!(sink.attempts, 2);

    controller.tick(reel_due + 10_000, &mut sink);
    assert_eq!(sink.attempts, 2, "a rejected reel must not be retried");
}

#[test]
fn s102_rejected_recast_stays_cancelled_while_fishing_is_disabled() {
    let cfg = FishingConfig::default();
    let mut controller = controller();
    let mut sink = RejectAfterSink {
        successful_attempts: 2,
        attempts: 0,
    };
    controller.set_enabled(true, 0, &mut sink);
    controller.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    controller.on_event(DetectorEvent::BiteDetected, 20, &mut sink);

    let reel_due = 20 + u64::from(cfg.reel_delay_ms);
    controller.tick(reel_due, &mut sink);
    let recast_due = reel_due + u64::from(cfg.recast_delay_ms);
    controller.tick(recast_due, &mut sink);
    assert_eq!(controller.state(), FishingState::Disabled);
    assert_eq!(
        controller.stop_reason(),
        Some(StopReason::InteractUnavailable)
    );
    assert_eq!(sink.attempts, 3);

    controller.tick(recast_due + 10_000, &mut sink);
    assert_eq!(sink.attempts, 3, "a rejected recast must not be retried");
}

#[test]
fn configuration_generation_changes_only_for_a_distinct_config() {
    let mut controller = controller();
    let initial = controller.config_generation();

    controller.apply_config(FishingConfig::default());
    assert_eq!(controller.config_generation(), initial);

    let mut changed = FishingConfig::default();
    changed.reel_delay_ms += 1;
    controller.apply_config(changed);
    assert_eq!(controller.config_generation(), initial.wrapping_add(1));
}

#[test]
fn a_fresh_controller_is_menu_gated_until_valid_evidence_arrives() {
    let mut controller = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    controller.set_game_environment(true, true, 0, &mut sink);
    controller.set_life_state(LifeState::Alive);
    controller.set_world_state(WorldState::Active);
    controller.set_travel_state(TravelState::Inactive);

    controller.set_enabled(true, 0, &mut sink);

    assert!(controller.enabled());
    assert_eq!(controller.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

#[test]
fn a_pending_startup_request_casts_when_gameplay_evidence_arrives() {
    let mut controller = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    controller.set_game_environment(true, true, 0, &mut sink);
    controller.set_life_state(LifeState::Alive);
    controller.set_world_state(WorldState::Active);
    controller.set_travel_state(TravelState::Inactive);
    controller.set_enabled(true, 0, &mut sink);

    controller.set_gated(false, 10, &mut sink);

    assert_eq!(controller.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn non_alive_cancels_pending_fishing_without_replay_and_keeps_request() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    sink.clear();

    c.set_life_state(LifeState::Dead);
    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::PlayerUnavailable));
    c.tick(20 + u64::from(cfg.reel_delay_ms), &mut sink);
    assert!(sink.ops.is_empty());

    c.set_life_state(LifeState::Alive);
    assert!(sink.ops.is_empty(), "alive must not replay the reel");
    c.on_event(DetectorEvent::FishingStarted, 10_000, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(
        sink.ops.is_empty(),
        "a manual fresh cast is observed, not synthesized"
    );
}

#[test]
fn s067_every_non_alive_state_cancels_every_fishing_phase_without_replay() {
    for unsafe_life in [
        LifeState::Unknown,
        LifeState::Dead,
        LifeState::Recovering(RecoveryPath::Ghost),
        LifeState::Recovering(RecoveryPath::WorldActivation),
        LifeState::Recovering(RecoveryPath::NoLoad),
    ] {
        for phase in [
            FishingState::Armed,
            FishingState::Waiting,
            FishingState::Reeling,
            FishingState::Recast,
        ] {
            let cfg = FishingConfig::default();
            let mut controller = controller();
            let mut sink = MockFishingSink::new();
            controller.set_enabled(true, 0, &mut sink);
            if phase != FishingState::Armed {
                controller.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
            }
            if matches!(phase, FishingState::Reeling | FishingState::Recast) {
                controller.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
            }
            if phase == FishingState::Recast {
                controller.tick(20 + u64::from(cfg.reel_delay_ms), &mut sink);
            }
            assert_eq!(controller.state(), phase);
            sink.clear();

            controller.set_life_state(unsafe_life);
            controller.tick(100_000, &mut sink);
            controller.set_life_state(LifeState::Alive);

            assert!(controller.enabled(), "request cleared for {unsafe_life:?}");
            assert_eq!(controller.state(), FishingState::Disabled);
            assert_eq!(
                controller.stop_reason(),
                Some(StopReason::PlayerUnavailable)
            );
            assert!(
                sink.ops.is_empty(),
                "{unsafe_life:?} replayed {phase:?} work"
            );
        }
    }
}

#[test]
fn pending_travel_cancels_fishing_without_replay_and_names_the_reason() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    sink.clear();

    c.set_travel_state(TravelState::Pending);
    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::TravelPending));
    c.tick(10_000, &mut sink);
    c.set_travel_state(TravelState::Inactive);
    assert!(
        sink.ops.is_empty(),
        "travel recovery must not replay the reel"
    );
}

#[test]
fn shared_life_gate_blocks_enable_before_controller_routing_catches_up() {
    let cfg = FishingConfig::default();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    let mut c = FishingController::with_life_gate(cfg, input.life_gate());
    let mut sink = MockFishingSink::new();
    c.set_game_environment(true, true, 0, &mut sink);
    c.set_life_state(LifeState::Alive);
    c.set_gated(false, 0, &mut sink);

    input.set_life_gated(true);
    c.set_enabled(true, 10, &mut sink);

    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::PlayerUnavailable));
    assert!(sink.ops.is_empty());
}

#[test]
fn shared_travel_gate_blocks_enable_before_controller_routing_catches_up() {
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    let mut c = FishingController::with_safety_gates(
        FishingConfig::default(),
        input.life_gate(),
        input.world_travel_gate(),
    );
    let mut sink = MockFishingSink::new();
    c.set_game_environment(true, true, 0, &mut sink);
    c.set_life_state(LifeState::Alive);
    c.set_world_state(WorldState::Active);
    c.set_travel_state(TravelState::Inactive);
    c.set_gated(false, 0, &mut sink);

    input.set_travel_gated(true);
    c.set_enabled(true, 10, &mut sink);

    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::TravelPending));
    assert!(sink.ops.is_empty());
}

fn press_release(key: Key) -> Vec<(Key, Transition)> {
    vec![(key, Transition::Down), (key, Transition::Up)]
}

// US1: full cast-reel-recast cycle.

#[test]
fn cast_reel_recast_cycle() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
    sink.clear();

    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(sink.ops.is_empty());

    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    assert_eq!(c.state(), FishingState::Reeling);
    assert!(sink.ops.is_empty());

    // Not yet due.
    c.tick(20 + u64::from(cfg.reel_delay_ms) - 1, &mut sink);
    assert!(sink.ops.is_empty());
    // Reel fires.
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    assert_eq!(sink.ops, press_release(Key::E));
    sink.clear();

    // Recast fires.
    let recast_at = reel_at + u64::from(cfg.recast_delay_ms);
    c.tick(recast_at, &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    assert_eq!(sink.ops, press_release(Key::E));
    sink.clear();

    // A new FishingStarted continues into Waiting.
    c.on_event(DetectorEvent::FishingStarted, recast_at + 5, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(sink.ops.is_empty());
}

#[test]
fn s137_recast_request_honors_the_original_deadline_and_confirmation_timeout() {
    let mut c = controller();
    let cfg = *c.config();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    sink.clear();
    assert!(!c.request_recast_if_due(reel_at, &mut sink));
    assert!(!c.cancel_pending_recast());
    assert!(sink.ops.is_empty());
    c.tick(reel_at, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
    sink.clear();

    let id = c.pending_recast_id().unwrap();
    let due = reel_at + u64::from(cfg.recast_delay_ms);
    assert!(!c.request_recast_if_due(due - 1, &mut sink));
    assert_eq!(c.pending_recast_id(), Some(id));
    assert!(sink.ops.is_empty());
    assert!(c.request_recast_if_due(due, &mut sink));
    assert_eq!(c.pending_recast_id(), None);
    assert!(!c.request_recast_if_due(due, &mut sink));
    assert!(!c.cancel_pending_recast());
    c.tick(due, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
    sink.clear();

    let retry = due + u64::from(cfg.arm_timeout_ms);
    assert!(!c.request_recast_if_due(retry, &mut sink));
    assert!(sink.ops.is_empty());
    c.tick(retry, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
    assert_eq!(c.state(), FishingState::Armed);
}

#[test]
fn s137_recast_identity_survives_menu_deferral_but_not_replacement_or_cancellation() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.set_gated(true, 11, &mut sink);
    c.on_event(DetectorEvent::FishingStopped, 20, &mut sink);
    sink.clear();
    let first = c.pending_recast_id().unwrap();
    assert!(!c.request_recast_if_due(120, &mut sink));
    assert_eq!(c.pending_recast_id(), Some(first));

    c.on_event(DetectorEvent::FishingStarted, 130, &mut sink);
    assert_eq!(c.pending_recast_id(), None);
    c.on_event(DetectorEvent::FishingStopped, 140, &mut sink);
    let second = c.pending_recast_id().unwrap();
    assert!(second > first);
    assert!(c.cancel_pending_recast());
    assert!(!c.cancel_pending_recast());
    assert!(!c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.pending_recast_id(), None);
    c.set_gated(false, 220, &mut sink);
    c.set_game_environment(true, false, 230, &mut sink);
    c.set_game_environment(true, true, 240, &mut sink);
    c.tick(1000, &mut sink);
    assert!(sink.ops.is_empty());

    c.set_enabled(true, 1010, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1020, &mut sink);
    c.set_gated(true, 1030, &mut sink);
    c.on_event(DetectorEvent::FishingStopped, 1040, &mut sink);
    assert!(c.pending_recast_id().unwrap() > second);
    let mut changed = *c.config();
    changed.recast_delay_ms += 1;
    c.apply_config(changed);
    assert_eq!(c.pending_recast_id(), None);
    assert!(!c.cancel_pending_recast());
    assert_eq!(c.stop_reason(), Some(StopReason::SettingsChanged));
}

#[test]
fn s137_request_cannot_reauthorize_a_recast_after_binding_replacement() {
    let backend = MockBackend::new();
    let recorded = backend.synthesized_native.clone();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    input.set_menu_gated(false);
    publish_interact(&input);
    let mut sink = RealFishingSink::new(backend, input.fishing_gates());
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(c.config().reel_delay_ms);
    c.tick(reel_at, &mut sink);
    assert!(c.pending_recast_id().is_some());
    recorded.lock().unwrap().clear();
    input.set_native_bindings(NativeBindingSet::new_unavailable());
    publish_interact(&input);
    let due = reel_at + u64::from(c.config().recast_delay_ms);
    assert!(!c.request_recast_if_due(due, &mut sink));
    assert_eq!(c.stop_reason(), Some(StopReason::InteractUnavailable));
    c.tick(due + 10000, &mut sink);
    assert!(recorded.lock().unwrap().is_empty());
}

#[test]
fn recast_timeout_returns_to_armed_and_recasts() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 5, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 10, &mut sink);
    let reel_at = 10 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    let recast_at = reel_at + u64::from(cfg.recast_delay_ms);
    c.tick(recast_at, &mut sink);
    sink.clear();

    // No FishingStarted within arm_timeout of the recast: re-cast to Armed.
    c.tick(recast_at + u64::from(cfg.arm_timeout_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn bite_while_armed_is_handled_defensively() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();

    // A bite before FishingStarted still reels.
    c.on_event(DetectorEvent::BiteDetected, 30, &mut sink);
    assert_eq!(c.state(), FishingState::Reeling);
    c.tick(30 + u64::from(cfg.reel_delay_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    assert_eq!(sink.ops, press_release(Key::E));
}

// US2: signal loss disables fishing safely (safety-critical).

#[test]
fn signal_lost_from_every_active_state_disables_without_emitting() {
    let cfg = FishingConfig::default();

    // Armed.
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();
    c.on_event(DetectorEvent::SignalLost, 1, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());

    // Waiting.
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1, &mut sink);
    sink.clear();
    c.on_event(DetectorEvent::SignalLost, 2, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());

    // Reeling, with a pending reel deadline that must not fire.
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 2, &mut sink);
    sink.clear();
    c.on_event(DetectorEvent::SignalLost, 3, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    c.tick(2 + u64::from(cfg.reel_delay_ms) + 1, &mut sink);
    assert!(sink.ops.is_empty(), "no scheduled reel after signal loss");

    // Recast, with a pending recast deadline that must not fire.
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 2, &mut sink);
    c.tick(2 + u64::from(cfg.reel_delay_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    sink.clear();
    c.on_event(DetectorEvent::SignalLost, 100, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    c.tick(100 + u64::from(cfg.recast_delay_ms) + 1, &mut sink);
    assert!(sink.ops.is_empty(), "no scheduled recast after signal loss");
}

#[test]
fn nothing_is_emitted_while_disabled() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    // Ticks and events while Disabled do nothing.
    c.tick(10_000, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 10_000, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10_000, &mut sink);
    c.on_event(DetectorEvent::Heartbeat, 10_000, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

// US3: arm and disarm control.

#[test]
fn arm_timeout_disarms() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();
    // No FishingStarted within arm_timeout.
    c.tick(u64::from(cfg.arm_timeout_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

#[test]
fn disable_from_any_state_clears_pending_and_emits_nothing() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 2, &mut sink);
    sink.clear();

    c.set_enabled(false, 3, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
    // The cancelled reel does not fire.
    c.tick(2 + u64::from(cfg.reel_delay_ms) + 1, &mut sink);
    assert!(sink.ops.is_empty());
}

#[test]
fn fishing_stopped_from_waiting_recasts() {
    let _cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 1, &mut sink);
    sink.clear();

    c.on_event(DetectorEvent::FishingStopped, 2, &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn toggles_are_idempotent() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    let after_first = sink.ops.len();
    c.set_enabled(true, 1, &mut sink); // redundant on
    assert_eq!(
        sink.ops.len(),
        after_first,
        "redundant enable emits no second cast"
    );

    // Redundant off while Disabled emits nothing.
    let mut c2 = controller();
    let mut sink2 = MockFishingSink::new();
    c2.set_enabled(false, 0, &mut sink2);
    assert_eq!(c2.state(), FishingState::Disabled);
    assert!(sink2.ops.is_empty());
}

// US4: configuration and stop reasons.

#[test]
fn default_timeouts_are_tuned() {
    let cfg = FishingConfig::default();
    assert_eq!(cfg.arm_timeout_ms, 8000);
    assert_eq!(cfg.reel_delay_ms, 100);
    assert_eq!(cfg.recast_delay_ms, 3000);
}

#[test]
fn stop_reason_records_why_fishing_ended() {
    let cfg = FishingConfig::default();
    let mut sink = MockFishingSink::new();

    // A fresh controller has no stop reason.
    let mut c = controller();
    assert_eq!(c.stop_reason(), None);

    // A user stop is recorded, and a fresh cast clears the reason.
    c.set_enabled(true, 0, &mut sink);
    assert_eq!(c.stop_reason(), None, "a cast clears any prior reason");
    c.set_enabled(false, 1, &mut sink);
    assert_eq!(c.stop_reason(), Some(StopReason::UserStop));

    // An arm timeout with no cast confirmation records NoCastDetected.
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.tick(u64::from(cfg.arm_timeout_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::NoCastDetected));
    // Starting again clears the prior reason.
    c.set_enabled(true, 10_000, &mut sink);
    assert_eq!(c.stop_reason(), None);

    // Signal loss records SignalLost.
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::SignalLost, 1, &mut sink);
    assert_eq!(c.stop_reason(), Some(StopReason::SignalLost));
}

#[test]
fn config_round_trips_and_defaults() {
    let mut notices = Vec::new();
    assert_eq!(
        FishingConfig::load(&serde_json::Value::Null, &mut notices),
        FishingConfig::default()
    );
    assert!(notices.is_empty());

    let custom = FishingConfig {
        stop_on_departure: true,
        arm_timeout_ms: 4000,
        reel_delay_ms: 150,
        recast_delay_ms: 2500,
    };
    let value = custom.store();
    let mut notices = Vec::new();
    assert_eq!(FishingConfig::load(&value, &mut notices), custom);
    assert!(notices.is_empty());
}

#[test]
fn invalid_config_values_fall_back_with_notice() {
    let mut notices = Vec::new();
    let value = serde_json::json!({
        "arm_timeout_ms": 10_000_000,
        "interact_key": "nope",
    });
    let cfg = FishingConfig::load(&value, &mut notices);
    let defaults = FishingConfig::default();
    assert_eq!(cfg.arm_timeout_ms, defaults.arm_timeout_ms);
    assert!(cfg.store().get("interact_key").is_none());
    assert_eq!(notices.len(), 1);
    assert!(notices.iter().all(|n| n.kind == NoticeKind::InvalidValue));
}

#[test]
fn departure_requires_explicit_consent_and_keeps_legacy_timings() {
    for (setting, enabled, warnings) in [
        (None, false, 0),
        (Some(serde_json::json!("yes")), false, 1),
        (Some(serde_json::json!(true)), true, 0),
    ] {
        let mut value = serde_json::json!({"arm_timeout_ms":4210});
        if let Some(setting) = setting {
            value["stop_on_departure"] = setting;
        }
        let mut notices = Vec::new();
        let config = FishingConfig::load(&value, &mut notices);
        assert_eq!(config.store()["stop_on_departure"], enabled);
        assert_eq!(config.arm_timeout_ms, 4210);
        assert_eq!(notices.len(), warnings);
    }
}

// Detector abstraction and adapter.

#[test]
fn map_event_drops_latency_and_maps_the_rest() {
    use eso_weave::pixelbus::PixelBusEvent;
    assert_eq!(map_event(PixelBusEvent::Latency(40)), None);
    assert_eq!(
        map_event(PixelBusEvent::Heartbeat),
        Some(DetectorEvent::Heartbeat)
    );
    assert_eq!(
        map_event(PixelBusEvent::SignalLost),
        Some(DetectorEvent::SignalLost)
    );
    assert_eq!(
        map_event(PixelBusEvent::FishingStarted),
        Some(DetectorEvent::FishingStarted)
    );
    assert_eq!(
        map_event(PixelBusEvent::BiteDetected),
        Some(DetectorEvent::BiteDetected)
    );
    assert_eq!(
        map_event(PixelBusEvent::FishingStopped),
        Some(DetectorEvent::FishingStopped)
    );
}

#[test]
fn stub_detector_drives_the_controller() {
    let mut detector = StubDetector::new();
    detector.push_batch(vec![DetectorEvent::FishingStarted]);
    detector.push_batch(vec![DetectorEvent::BiteDetected]);

    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();

    for event in detector.poll(1) {
        c.on_event(event, 1, &mut sink);
    }
    assert_eq!(c.state(), FishingState::Waiting);
    for event in detector.poll(2) {
        c.on_event(event, 2, &mut sink);
    }
    assert_eq!(c.state(), FishingState::Reeling);
}

#[test]
fn pixel_bus_detector_maps_reader_events_and_drops_latency() {
    use eso_weave::fishing::PixelBusDetector;

    let mut sampler = MockSampler::new();
    // Status point magenta -> heartbeat; latency point valid -> Latency (dropped).
    sampler.set(8, 8, Rgb::new(0xFF, 0x00, 0xFF));
    sampler.set(40, 8, Rgb::new(10, 0xA5, 245)); // marker 0xA5, r+b = 255
    let mut detector = PixelBusDetector::new(PixelBusReader::new(ReaderConfig::default()), sampler);

    // Only the heartbeat surfaces; the valid latency sample is dropped.
    let events = detector.poll(0);
    assert_eq!(events, vec![DetectorEvent::Heartbeat]);
}

// Real sink drives the input backend.

#[test]
fn real_sink_drives_the_input_backend() {
    let backend = MockBackend::new();
    let recorded = backend.synthesized_native.clone();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    input.set_menu_gated(false);
    publish_interact(&input);
    let mut sink = RealFishingSink::new(backend, input.fishing_gates());

    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);

    let ops = recorded.lock().unwrap().clone();
    assert_eq!(
        ops,
        vec![
            (
                NativeControl::Keyboard(KeyboardControl::E),
                Transition::Down
            ),
            (NativeControl::Keyboard(KeyboardControl::E), Transition::Up),
        ]
    );
}

#[test]
fn s060_real_sink_rejects_a_cast_at_the_final_authorization_boundary() {
    let backend = MockBackend::new();
    let recorded = backend.synthesized.clone();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    publish_interact(&input);
    input.set_suspended(true);
    let mut sink = RealFishingSink::new(backend, input.fishing_gates());
    let mut c = controller();

    c.set_enabled(true, 0, &mut sink);

    assert!(recorded.lock().unwrap().is_empty());
    assert_eq!(c.state(), FishingState::Disabled);
}

#[test]
fn s060_real_sink_rejects_an_interact_admitted_before_a_transient_closure() {
    let backend = MockBackend::new();
    let recorded = backend.synthesized.clone();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    publish_interact(&input);
    let mut sink = RealFishingSink::new(backend, input.fishing_gates());
    sink.arm_authorization();

    input.set_suspended(true);
    input.set_suspended(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);

    assert!(!sink.interact());
    assert!(recorded.lock().unwrap().is_empty());
}

// Slice 032: the menu gate on the fishing synthesis path.
//
// This path does not go through the interception decision at all: the controller
// presses the interact key on its own timers in response to beacon events. A gate
// placed only on interception would leave it free to send a reel into a chat
// message the operator is composing, and waiting for a bite is exactly when
// someone opens chat.

#[test]
fn a_gated_controller_defers_the_reel_instead_of_sending_it() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    sink.clear();

    // A surface opens before the reel is due.
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.set_gated(true, reel_at - 1, &mut sink);
    c.tick(reel_at, &mut sink);
    assert!(
        sink.ops.is_empty(),
        "a gated controller must not send the reel interact"
    );
    assert_eq!(
        c.state(),
        FishingState::Reeling,
        "state must not advance past an interact the game never received"
    );

    // Still gated a while later: still nothing, and still consistent.
    c.tick(reel_at + 1_000, &mut sink);
    assert!(sink.ops.is_empty());
    assert_eq!(c.state(), FishingState::Reeling);

    // The surface closes and the deferred reel goes through on its own.
    c.set_gated(false, reel_at + 2_000, &mut sink);
    c.tick(reel_at + 2_000, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
    assert_eq!(c.state(), FishingState::Recast);
}

#[test]
fn a_gated_controller_defers_the_recast_too() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    sink.clear();

    let recast_at = reel_at + u64::from(cfg.recast_delay_ms);
    c.set_gated(true, recast_at - 1, &mut sink);
    c.tick(recast_at, &mut sink);
    assert!(sink.ops.is_empty(), "recast must be deferred while gated");

    c.set_gated(false, recast_at + 500, &mut sink);
    c.tick(recast_at + 500, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn s060_fishing_stopped_while_gated_defers_and_retries_the_recast() {
    let backend = MockBackend::new();
    let recorded = backend.synthesized_native.clone();
    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    input.set_life_gated(false);
    input.set_world_gated(false);
    input.set_travel_gated(false);
    publish_interact(&input);
    let mut sink = RealFishingSink::new(backend, input.fishing_gates());
    let mut c = controller();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    recorded.lock().unwrap().clear();

    input.set_menu_gated(true);
    c.set_gated(true, 19, &mut sink);
    c.on_event(DetectorEvent::FishingStopped, 20, &mut sink);

    assert_eq!(c.state(), FishingState::Recast);
    assert!(recorded.lock().unwrap().is_empty());

    input.set_menu_gated(false);
    c.set_gated(false, 120, &mut sink);
    c.tick(120, &mut sink);
    assert_eq!(
        recorded.lock().unwrap().as_slice(),
        [
            (
                NativeControl::Keyboard(KeyboardControl::E),
                Transition::Down
            ),
            (NativeControl::Keyboard(KeyboardControl::E), Transition::Up),
        ]
    );
}

#[test]
fn explicit_gameplay_evidence_preserves_the_normal_cast_path() {
    // The helper explicitly opens the startup menu gate, representing valid
    // Gameplay evidence while preserving the established cast behavior.
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn the_arm_timeout_still_fires_while_gated() {
    // Only the two autonomous interacts are deferred. A timeout that merely ends
    // the session must not be, or a gated session could hang forever waiting for
    // a cast confirmation that will never come.
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    sink.clear();
    c.set_gated(true, 1, &mut sink);
    c.tick(u64::from(cfg.arm_timeout_ms), &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

#[test]
fn game_exit_disables_an_active_session_without_emitting() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();
    c.set_game_environment(false, false, 1, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::GameInactive));
    assert!(c.enabled(), "runtime exit must preserve requested fishing");
    assert!(sink.ops.is_empty());
}

#[test]
fn game_return_cannot_cast_before_fresh_gameplay_menu_evidence() {
    let mut controller = controller();
    let mut sink = MockFishingSink::new();
    controller.set_enabled(true, 0, &mut sink);
    sink.clear();

    controller.set_game_environment(false, false, 10, &mut sink);
    controller.set_game_environment(true, true, 20, &mut sink);
    controller.set_life_state(LifeState::Alive);
    controller.set_world_state(WorldState::Active);
    controller.set_travel_state(TravelState::Inactive);
    controller.set_game_environment(true, true, 30, &mut sink);
    assert!(sink.ops.is_empty());
    assert_eq!(controller.state(), FishingState::Disabled);

    controller.set_gated(false, 39, &mut sink);
    controller.set_enabled(false, 40, &mut sink);
    controller.set_enabled(true, 41, &mut sink);
    assert_eq!(controller.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn inactive_game_refuses_the_initial_cast() {
    let mut c = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::GameInactive));
    assert!(c.enabled(), "the request is paused rather than destroyed");
    assert!(sink.ops.is_empty());
}

#[test]
fn game_return_waits_for_fresh_safety_and_manual_cast_evidence() {
    let cfg = FishingConfig::default();
    let mut c = FishingController::new(cfg);
    let mut sink = MockFishingSink::new();

    c.set_enabled(true, 0, &mut sink);
    assert!(sink.ops.is_empty());

    c.set_game_environment(true, true, 1000, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());

    c.set_life_state(LifeState::Alive);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(
        sink.ops.is_empty(),
        "Alive alone must not replay the old cast"
    );
    c.set_world_state(WorldState::Active);
    c.set_travel_state(TravelState::Inactive);
    c.set_gated(false, 39, &mut sink);
    assert!(
        sink.ops.is_empty(),
        "safe telemetry must not replay the old cast"
    );

    c.on_event(DetectorEvent::FishingStarted, 1100, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(
        sink.ops.is_empty(),
        "the fresh cast was manual and is only observed"
    );
}

#[test]
fn focus_loss_pauses_and_refocus_rearms_requested_fishing() {
    let _cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();

    c.set_game_environment(true, false, 10, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::Unfocused));
    assert!(c.enabled());
    assert!(sink.ops.is_empty());

    c.set_game_environment(true, true, 20, &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn signal_loss_while_focus_paused_applies_the_existing_reset_policy() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.set_game_environment(true, false, 10, &mut sink);

    c.on_event(DetectorEvent::SignalLost, 20, &mut sink);
    assert!(!c.enabled());
    assert_eq!(c.stop_reason(), Some(StopReason::SignalLost));

    sink.clear();
    c.set_game_environment(true, true, 30, &mut sink);
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

#[test]
fn s060_suspension_refuses_initial_cast_and_preserves_request() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();

    c.set_suspended(true);
    c.set_enabled(true, 10, &mut sink);

    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::Suspended));
    assert!(sink.ops.is_empty());
}

#[test]
fn s060_menu_gate_blocks_manual_recovery_after_suspension() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.set_suspended(true);
    c.set_suspended(false);
    c.set_gated(true, 9, &mut sink);
    sink.clear();

    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);

    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(sink.ops.is_empty());
}

#[test]
fn s060_suspension_cancels_pending_reel_without_replay() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    sink.clear();

    c.set_suspended(true);
    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::Suspended));
    c.tick(20 + u64::from(cfg.reel_delay_ms), &mut sink);
    assert!(sink.ops.is_empty());

    c.set_suspended(false);
    c.tick(10_000, &mut sink);
    assert!(sink.ops.is_empty(), "resume must not replay the reel");
    c.on_event(DetectorEvent::FishingStarted, 10_001, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(sink.ops.is_empty(), "a fresh manual cast is only observed");
}

#[test]
fn s060_environment_changes_cannot_clear_suspension_recovery() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();

    c.set_suspended(true);
    c.set_game_environment(false, false, 10, &mut sink);
    c.set_suspended(false);
    c.set_game_environment(true, true, 20, &mut sink);
    c.set_life_state(LifeState::Alive);
    c.set_world_state(WorldState::Active);
    c.set_travel_state(TravelState::Inactive);
    c.set_game_environment(true, true, 30, &mut sink);

    assert_eq!(c.state(), FishingState::Disabled);
    assert!(c.enabled());
    assert!(sink.ops.is_empty());

    c.set_gated(false, 39, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 40, &mut sink);
    assert_eq!(c.state(), FishingState::Waiting);
    assert!(sink.ops.is_empty());

    let mut c = controller();
    c.set_enabled(true, 50, &mut sink);
    sink.clear();
    c.set_suspended(true);
    c.set_game_environment(true, false, 60, &mut sink);
    c.set_suspended(false);
    c.set_game_environment(true, true, 70, &mut sink);

    assert_eq!(c.state(), FishingState::Disabled);
    assert!(c.enabled());
    assert!(sink.ops.is_empty());

    c.set_enabled(false, 30, &mut sink);
    c.set_enabled(true, 31, &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn s060_restored_suspended_request_does_not_cast_when_game_appears() {
    let mut c = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    c.set_suspended(true);
    c.set_enabled(true, 0, &mut sink);
    c.set_suspended(false);
    c.set_game_environment(true, true, 10, &mut sink);
    c.set_life_state(LifeState::Alive);
    c.set_world_state(WorldState::Active);
    c.set_travel_state(TravelState::Inactive);
    c.set_game_environment(true, true, 20, &mut sink);

    assert_eq!(c.state(), FishingState::Disabled);
    assert!(c.enabled());
    assert!(sink.ops.is_empty());
}

#[test]
fn s060_suspension_cancels_recast_and_timeout_paths() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    sink.clear();

    c.set_suspended(true);
    c.tick(reel_at + u64::from(cfg.recast_delay_ms), &mut sink);
    c.tick(
        reel_at + u64::from(cfg.recast_delay_ms) + u64::from(cfg.arm_timeout_ms),
        &mut sink,
    );

    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::Suspended));
    assert!(sink.ops.is_empty());
}

#[test]
fn s060_suspension_cancels_armed_waiting_and_recast_arm_timeout_states() {
    for (enter_state, expected_state) in [
        (None, FishingState::Armed),
        (Some(DetectorEvent::FishingStarted), FishingState::Waiting),
    ] {
        let mut c = controller();
        let mut sink = MockFishingSink::new();
        c.set_enabled(true, 0, &mut sink);
        if let Some(event) = enter_state {
            c.on_event(event, 10, &mut sink);
        }
        assert_eq!(c.state(), expected_state);
        sink.clear();

        c.set_suspended(true);
        c.tick(100_000, &mut sink);

        assert_eq!(c.state(), FishingState::Disabled);
        assert_eq!(c.stop_reason(), Some(StopReason::Suspended));
        assert!(c.enabled());
        assert!(sink.ops.is_empty());
    }

    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    let recast_at = reel_at + u64::from(cfg.recast_delay_ms);
    c.tick(recast_at, &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    assert_eq!(sink.ops.len(), 6, "recast-arm timeout must be established");
    sink.clear();

    c.set_suspended(true);
    c.tick(recast_at + u64::from(cfg.arm_timeout_ms), &mut sink);

    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::Suspended));
    assert!(c.enabled());
    assert!(sink.ops.is_empty());
}

fn changed_fishing_config() -> FishingConfig {
    FishingConfig {
        stop_on_departure: false,
        arm_timeout_ms: 7_000,
        reel_delay_ms: 250,
        recast_delay_ms: 2_000,
    }
}

#[test]
fn s062_identical_fishing_config_is_a_strict_no_op() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    sink.clear();

    c.apply_config(cfg);

    assert_eq!(c.config(), &cfg);
    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Reeling);
    assert_eq!(c.stop_reason(), None);
    assert!(sink.ops.is_empty());

    c.tick(20 + u64::from(cfg.reel_delay_ms), &mut sink);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn s062_changed_fishing_config_updates_an_idle_controller_without_a_stop_reason() {
    let mut c = controller();
    let next = changed_fishing_config();

    c.apply_config(next);

    assert_eq!(c.config(), &next);
    assert!(!c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), None);
}

#[test]
fn s062_changed_fishing_config_cancels_every_active_phase_without_output() {
    for phase in [
        FishingState::Armed,
        FishingState::Waiting,
        FishingState::Reeling,
        FishingState::Recast,
    ] {
        let cfg = FishingConfig::default();
        let mut c = controller();
        let mut sink = MockFishingSink::new();
        c.set_enabled(true, 0, &mut sink);
        if phase != FishingState::Armed {
            c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
        }
        if matches!(phase, FishingState::Reeling | FishingState::Recast) {
            c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
        }
        if phase == FishingState::Recast {
            c.tick(20 + u64::from(cfg.reel_delay_ms), &mut sink);
        }
        assert_eq!(c.state(), phase);
        sink.clear();

        let next = changed_fishing_config();
        c.apply_config(next);
        c.tick(100_000, &mut sink);

        assert_eq!(c.config(), &next, "config was not replaced in {phase:?}");
        assert!(!c.enabled(), "operator request remained set in {phase:?}");
        assert_eq!(c.state(), FishingState::Disabled, "phase {phase:?}");
        assert_eq!(
            c.stop_reason(),
            Some(StopReason::SettingsChanged),
            "phase {phase:?}"
        );
        assert!(sink.ops.is_empty(), "phase {phase:?} replayed input");
    }
}

#[test]
fn s062_changed_fishing_config_cancels_the_recast_confirmation_timeout() {
    let cfg = FishingConfig::default();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
    c.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
    let reel_at = 20 + u64::from(cfg.reel_delay_ms);
    c.tick(reel_at, &mut sink);
    let recast_at = reel_at + u64::from(cfg.recast_delay_ms);
    c.tick(recast_at, &mut sink);
    assert_eq!(c.state(), FishingState::Recast);
    sink.clear();

    c.apply_config(changed_fishing_config());
    c.tick(recast_at + u64::from(cfg.arm_timeout_ms), &mut sink);

    assert!(!c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert_eq!(c.stop_reason(), Some(StopReason::SettingsChanged));
    assert!(sink.ops.is_empty());
}

#[test]
fn s062_changed_fishing_config_cancels_a_pending_requested_session() {
    let mut c = FishingController::new(FishingConfig::default());
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);

    c.apply_config(changed_fishing_config());
    c.set_game_environment(true, true, 10, &mut sink);
    c.set_life_state(LifeState::Alive);
    c.set_world_state(WorldState::Active);
    c.set_travel_state(TravelState::Inactive);
    c.set_gated(false, 20, &mut sink);

    assert_eq!(c.stop_reason(), Some(StopReason::SettingsChanged));
    assert!(!c.enabled());
    assert!(sink.ops.is_empty(), "gate recovery must not replay a cast");
}

#[test]
fn s062_fishing_can_be_explicitly_reenabled_with_the_new_config() {
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    sink.clear();

    let next = changed_fishing_config();
    c.apply_config(next);
    c.set_enabled(true, 11, &mut sink);

    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(c.stop_reason(), None);
    assert_eq!(sink.ops, press_release(Key::E));
}

#[test]
fn s062_changed_config_clears_transient_recovery_but_preserves_safety_gates() {
    let next = changed_fishing_config();
    let mut c = controller();
    let mut sink = MockFishingSink::new();
    c.set_enabled(true, 0, &mut sink);
    c.set_suspended(true);
    sink.clear();

    c.apply_config(next);
    c.set_suspended(false);
    c.set_gated(true, 10, &mut sink);
    c.set_enabled(true, 11, &mut sink);

    assert!(c.enabled());
    assert_eq!(c.state(), FishingState::Disabled);
    assert!(
        sink.ops.is_empty(),
        "the existing menu gate must remain closed"
    );

    c.set_gated(false, 12, &mut sink);
    assert_eq!(c.state(), FishingState::Armed);
    assert_eq!(sink.ops, press_release(Key::E));
}
