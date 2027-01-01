//! Settings-form and config-section tests for the GUI.

use eso_weave::app::settings_form::{ui_from_value, ui_to_value, SettingsForm, UiPrefs};
use eso_weave::config::{LevelName, NoticeKind, Settings, Theme};
use eso_weave::local_service::LocalServicePrefs;
use eso_weave::pixelbus::{load_reader_config, store_reader_config, ReaderConfig};
use eso_weave::weave::LatencyConfig;

// Config-section round-trips.

#[test]
fn pixelbus_section_round_trips_and_defaults() {
    let mut notices = Vec::new();
    assert_eq!(
        load_reader_config(&serde_json::Value::Null, &mut notices),
        ReaderConfig::default()
    );
    assert!(notices.is_empty());

    let custom = ReaderConfig {
        tolerance: 5,
        interval_fishing_ms: 80,
        interval_idle_ms: 800,
        ..ReaderConfig::default()
    };
    let value = store_reader_config(&custom);
    let mut notices = Vec::new();
    assert_eq!(load_reader_config(&value, &mut notices), custom);
    assert!(notices.is_empty());
}

#[test]
fn pixelbus_invalid_interval_falls_back_with_notice() {
    let mut notices = Vec::new();
    let value = serde_json::json!({ "interval_fishing_ms": 0 });
    let config = load_reader_config(&value, &mut notices);
    assert_eq!(
        config.interval_fishing_ms,
        ReaderConfig::default().interval_fishing_ms
    );
    assert!(notices.iter().any(|n| n.kind == NoticeKind::InvalidValue));
}

#[test]
fn ui_section_round_trips_and_defaults() {
    let (prefs, notices) = ui_from_value(&serde_json::Value::Null);
    assert_eq!(prefs, UiPrefs::default());
    assert!(notices.is_empty());

    let custom = UiPrefs {
        theme: Theme::Light,
        always_on_top: true,
        log_panel_height: 240,
        log_panel_open: true,
        system_state_expanded: false,
        stale_retention_seconds: 999,
    };
    let (loaded, notices) = ui_from_value(&ui_to_value(&custom));
    assert_eq!(loaded, custom);
    assert!(notices.is_empty());
}

#[test]
fn older_ui_settings_default_the_system_state_disclosure_open() {
    let value = serde_json::json!({
        "theme": "dark",
        "always_on_top": false,
        "log_panel_height": 180
    });
    let (prefs, notices) = ui_from_value(&value);
    assert!(notices.is_empty());
    assert!(prefs.system_state_expanded);
    assert_eq!(prefs.stale_retention_seconds, 120);
}

#[test]
fn s098_stale_retention_defaults_and_round_trips_both_bounds() {
    let (defaults, notices) = ui_from_value(&serde_json::Value::Null);
    assert!(notices.is_empty());
    assert_eq!(defaults.stale_retention_seconds, 120);

    for seconds in [0, 999] {
        let mut prefs = defaults;
        prefs.stale_retention_seconds = seconds;
        let value = ui_to_value(&prefs);
        assert_eq!(value["stale_retention_seconds"], seconds);
        let (loaded, notices) = ui_from_value(&value);
        assert!(notices.is_empty());
        assert_eq!(loaded.stale_retention_seconds, seconds);
    }
}

#[test]
fn s098_stale_retention_rejects_wrong_types_and_out_of_range_values() {
    for invalid in [
        serde_json::json!(-1),
        serde_json::json!(1000),
        serde_json::json!(1.5),
        serde_json::json!("120"),
        serde_json::Value::Bool(true),
        serde_json::Value::Null,
    ] {
        let (prefs, notices) = ui_from_value(&serde_json::json!({
            "stale_retention_seconds": invalid
        }));
        assert_eq!(prefs.stale_retention_seconds, 120);
        assert!(notices.iter().any(|n| {
            n.kind == NoticeKind::InvalidValue && n.message.contains("stale retention")
        }));
    }
}

#[test]
fn ui_invalid_theme_falls_back_with_notice() {
    let value = serde_json::json!({ "theme": "neon" });
    let (prefs, notices) = ui_from_value(&value);
    assert_eq!(prefs.theme, Theme::default());
    assert!(notices.iter().any(|n| n.kind == NoticeKind::InvalidValue));
}

// Full settings form round-trip across every section-10.3 category.

#[test]
fn settings_form_round_trips_defaults_without_notice() {
    let (_form, notices) = SettingsForm::load(&Settings::default());
    assert!(notices.is_empty());
}

#[test]
fn settings_form_round_trips_custom_values() {
    let (form, _n) = SettingsForm::load(&Settings::default());

    let mut edited = form;
    edited.ui.theme = Theme::Light;
    edited.ui.always_on_top = true;
    edited.fishing.arm_timeout_ms = 4000;
    edited.reader.tolerance = 5;
    edited.latency = LatencyConfig {
        enabled: true,
        k: 0.5,
    };
    edited.logging.level = LevelName::Debug;
    edited.logging.file_enabled = true;
    edited.weave.timing.d_weave = 77;
    edited.weave.slots[0].active = false;
    edited.local_service_enabled = true;

    let mut settings = Settings::default();
    edited.apply(&mut settings);

    let (loaded, notices) = SettingsForm::load(&settings);
    assert!(notices.is_empty());
    assert_eq!(loaded.ui.theme, Theme::Light);
    assert!(loaded.ui.always_on_top);
    assert_eq!(loaded.fishing.arm_timeout_ms, 4000);
    assert_eq!(loaded.reader.tolerance, 5);
    assert_eq!(
        loaded.latency,
        LatencyConfig {
            enabled: true,
            k: 0.5
        }
    );
    assert_eq!(loaded.logging.level, LevelName::Debug);
    assert!(loaded.logging.file_enabled);
    assert_eq!(loaded.weave.timing.d_weave, 77);
    assert!(!loaded.weave.slots[0].active);
    assert!(loaded.local_service_enabled);
}

#[test]
fn fragcap_form_is_off_by_default_and_independent_of_the_local_server() {
    let mut settings = Settings::default();
    let (mut form, _) = SettingsForm::load(&settings);
    assert!(!form.fragcap_enabled);
    form.fragcap_enabled = true;
    form.apply(&mut settings);
    let (mut loaded, notices) = SettingsForm::load(&settings);
    assert!(notices.is_empty());
    assert!(loaded.fragcap_enabled);
    assert!(!loaded.local_service_enabled);
    loaded.fragcap_enabled = false;
    loaded.local_service_enabled = true;
    loaded.apply(&mut settings);
    let (loaded, _) = SettingsForm::load(&settings);
    assert!(!loaded.fragcap_enabled);
    assert!(loaded.local_service_enabled);
}

#[test]
fn local_service_form_defaults_off_and_preserves_credential() {
    let credential = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let mut settings = Settings {
        local_service: LocalServicePrefs {
            enabled: false,
            credential: Some(credential.into()),
        }
        .store(),
        ..Settings::default()
    };

    let (mut form, notices) = SettingsForm::load(&settings);
    assert!(notices.is_empty());
    assert!(!form.local_service_enabled);
    form.local_service_enabled = true;
    form.apply(&mut settings);

    let prefs = LocalServicePrefs::load(&settings.local_service);
    assert!(prefs.enabled);
    assert_eq!(prefs.credential.as_deref(), Some(credential));
}

#[test]
fn s062_fishing_and_reader_boundaries_round_trip_without_schema_changes() {
    let (mut form, notices) = SettingsForm::load(&Settings::default());
    assert!(notices.is_empty());
    form.fishing.arm_timeout_ms = 60_000;
    form.fishing.reel_delay_ms = 0;
    form.fishing.recast_delay_ms = 60_000;
    form.reader.interval_fishing_ms = 1;
    form.reader.interval_idle_ms = 60_000;

    let mut settings = Settings::default();
    let schema = settings.schema_version;
    form.apply(&mut settings);
    let (loaded, notices) = SettingsForm::load(&settings);

    assert!(notices.is_empty());
    assert_eq!(settings.schema_version, schema);
    assert_eq!(loaded.fishing, form.fishing);
    assert_eq!(loaded.reader, form.reader);
}

// Slice 038: the overlay footprint caption beside the block-size setting.

#[test]
fn the_footprint_caption_follows_the_block_size() {
    use eso_weave::app::grid_footprint_caption;
    use eso_weave::pixelbus::{
        BusLayout, LayoutFailure, LayoutMode, LayoutState, LAYOUT_HEADER_BLOCKS, NUM_BLOCKS,
    };

    let negotiated = LayoutState::Ready(BusLayout::negotiated(120).unwrap());
    for block_px in [2u32, 4, 8, 16, 32] {
        let caption = grid_footprint_caption(block_px, negotiated);
        let extent = BusLayout::negotiated(120).unwrap().extent(block_px);
        assert!(
            caption.contains(&format!("{} by {} pixels", extent.width, extent.height)),
            "caption at block_px {block_px} does not state the real extent: {caption}"
        );
        assert!(
            caption.contains(&format!("{NUM_BLOCKS} data cells")),
            "caption at block_px {block_px} does not state the block count: {caption}"
        );
    }

    // And it really does move with the setting, which is the whole point of
    // showing it beside the control rather than in a fixed help string.
    assert_ne!(
        grid_footprint_caption(2, negotiated),
        grid_footprint_caption(32, negotiated)
    );

    let default = grid_footprint_caption(16, negotiated);
    assert!(
        default.contains("120 columns")
            && default.contains("1 row")
            && default.contains("688 by 16 pixels"),
        "the negotiated footprint should report the live shape: {default}"
    );

    let legacy = grid_footprint_caption(16, LayoutState::Ready(BusLayout::legacy()));
    assert!(legacy.contains("Legacy overlay"));
    assert!(legacy.contains("16 columns") && legacy.contains("2 rows"));

    let version_one = BusLayout {
        mode: LayoutMode::Negotiated { version: 1 },
        columns: 120,
        payload_offset: LAYOUT_HEADER_BLOCKS,
    };
    let version_one_caption = grid_footprint_caption(16, LayoutState::Ready(version_one));
    assert!(version_one_caption.contains("22 data cells"));
    assert!(version_one_caption.contains("400 by 16 pixels"));

    assert!(grid_footprint_caption(16, LayoutState::Unknown).contains("waiting"));
    assert!(
        grid_footprint_caption(16, LayoutState::Unavailable(LayoutFailure::CorruptHighByte))
            .contains("unavailable")
    );
}

#[test]
fn s133_log_visibility_round_trips_and_old_settings_stay_closed() {
    for open in [true, false] {
        let (prefs, notices) =
            ui_from_value(&serde_json::json!({"log_panel_open": open, "log_panel_height": 222}));
        assert!(notices.is_empty());
        let stored = ui_to_value(&prefs);
        assert_eq!(stored["log_panel_open"], open);
        assert_eq!(stored["log_panel_height"], 222);
    }
    assert_eq!(
        ui_to_value(&ui_from_value(&serde_json::json!({})).0)["log_panel_open"],
        false
    );
}
