//! Integration tests for the Config Store (spec user story US1).

use std::fs;

use eso_weave::config::{self, LevelName, LoggingPrefs, NoticeKind, Settings};
use eso_weave::local_service::LocalServicePrefs;

fn tmp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn round_trip_preserves_settings() {
    let dir = tmp();
    let settings = Settings {
        schema_version: config::CURRENT_SCHEMA_VERSION,
        logging: LoggingPrefs {
            level: LevelName::Debug,
            file_enabled: true,
        },
        ..Settings::default()
    };
    config::save(dir.path(), &settings).unwrap();

    let outcome = config::load(dir.path());
    assert_eq!(outcome.settings, settings);
    assert!(outcome.notices.is_empty());
}

#[test]
fn fragcap_opt_in_is_an_independent_schema_one_boolean() {
    let root = tmp();
    let path = root.path().join("config.json");
    fs::write(&path, r#"{"schema_version":1,"logging":{"level":"debug"}}"#).unwrap();
    let legacy = config::load(root.path());
    assert!(legacy.notices.is_empty());
    let defaults = serde_json::to_value(&legacy.settings).unwrap();
    assert_eq!(defaults["fragcap_enabled"], false);
    assert_eq!(defaults["schema_version"], 1);

    fs::write(
        &path,
        r#"{"schema_version":1,"logging":{"level":"debug"},"fragcap_enabled":true}"#,
    )
    .unwrap();
    let loaded = config::load(root.path());
    assert!(loaded.notices.is_empty());
    config::save(root.path(), &loaded.settings).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut expected = defaults;
    expected["fragcap_enabled"] = true.into();
    assert_eq!(saved, expected);
}

#[test]
fn malformed_fragcap_preference_never_opts_in_or_discards_other_settings() {
    let root = tmp();
    let path = root.path().join("config.json");
    for value in [r#""true""#, "1", "null", r#"{"enabled":true}"#] {
        fs::write(
            &path,
            format!(
                r#"{{"schema_version":1,"logging":{{"level":"warn"}},"fragcap_enabled":{value}}}"#
            ),
        )
        .unwrap();
        let loaded = config::load(root.path());
        assert_eq!(loaded.settings.logging.level, LevelName::Warn);
        assert_eq!(
            serde_json::to_value(loaded.settings).unwrap()["fragcap_enabled"],
            false
        );
        assert_eq!(loaded.notices.len(), 1);
        assert_eq!(loaded.notices[0].kind, NoticeKind::InvalidValue);
        assert!(path.is_file());
    }
}

#[test]
fn malformed_catalog_optout_does_not_reset_a_valid_native_optout() {
    let root = tmp();
    fs::write(root.path().join("config.json"), r#"{"schema_version":1,"logging":{"level":"debug"},"data_maintenance":{"catalog_disabled":"invalid","native_processing_disabled":true}}"#).unwrap();
    let loaded = config::load(root.path());
    assert!(loaded.settings.data_maintenance.native_processing_disabled);
    assert!(!loaded.settings.data_maintenance.catalog_disabled);
    assert_eq!(loaded.settings.logging.level, LevelName::Debug);
    assert!(loaded
        .notices
        .iter()
        .any(|notice| notice.kind == NoticeKind::InvalidValue));
}

#[test]
fn file_encoding_has_no_bom_lf_and_trailing_newline() {
    let dir = tmp();
    config::save(dir.path(), &Settings::default()).unwrap();

    let bytes = fs::read(dir.path().join("config.json")).unwrap();
    assert_ne!(bytes.get(..3), Some(&[0xEF, 0xBB, 0xBF][..]));
    assert!(!bytes.contains(&b'\r'));
    assert_eq!(bytes.last(), Some(&b'\n'));
}

#[test]
fn local_service_preference_and_secret_round_trip_without_unknown_key_notice() {
    let dir = tmp();
    let settings = Settings {
        local_service: LocalServicePrefs {
            enabled: true,
            credential: Some(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            ),
        }
        .store(),
        ..Settings::default()
    };
    config::save(dir.path(), &settings).unwrap();

    let outcome = config::load(dir.path());
    assert!(outcome.notices.is_empty());
    assert_eq!(outcome.settings.local_service, settings.local_service);
    assert!(!format!("{settings:?}").contains("0123456789abcdef"));
}

#[cfg(unix)]
#[test]
fn config_file_is_user_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tmp();
    config::save(dir.path(), &Settings::default()).unwrap();
    let mode = fs::metadata(dir.path().join("config.json"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn missing_file_yields_defaults_without_notice() {
    let dir = tmp();
    let outcome = config::load(dir.path());
    assert_eq!(outcome.settings, Settings::default());
    assert!(outcome.notices.is_empty());
}

#[test]
fn corrupt_file_is_preserved_and_defaults_returned() {
    let dir = tmp();
    fs::write(dir.path().join("config.json"), b"{ not valid json").unwrap();

    let outcome = config::load(dir.path());
    assert_eq!(outcome.settings, Settings::default());
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::CorruptConfig));
    assert!(dir.path().join("config.json.invalid").exists());
    assert!(!dir.path().join("config.json").exists());
}

#[test]
fn corrupt_preserved_name_collision_gets_discriminator() {
    let dir = tmp();
    fs::write(dir.path().join("config.json.invalid"), b"older").unwrap();
    fs::write(dir.path().join("config.json"), b"still not json").unwrap();

    let outcome = config::load(dir.path());
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::CorruptConfig));
    assert!(dir.path().join("config.json.invalid.2").exists());
}

#[test]
fn older_schema_migrates_with_notice() {
    let dir = tmp();
    fs::write(
        dir.path().join("config.json"),
        br#"{"schema_version":0,"logging":{"level":"warn","file_enabled":false}}"#,
    )
    .unwrap();

    let outcome = config::load(dir.path());
    assert_eq!(
        outcome.settings.schema_version,
        config::CURRENT_SCHEMA_VERSION
    );
    assert_eq!(outcome.settings.logging.level, LevelName::Warn);
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::Migrated));
}

#[test]
fn unknown_keys_warn_but_are_not_fatal() {
    let dir = tmp();
    fs::write(
        dir.path().join("config.json"),
        br#"{"schema_version":1,"logging":{"level":"info","file_enabled":false},"mystery":42}"#,
    )
    .unwrap();

    let outcome = config::load(dir.path());
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::UnknownKeys));
    assert_eq!(outcome.settings.logging.level, LevelName::Info);
}

#[test]
fn invalid_level_falls_back_with_notice() {
    let dir = tmp();
    fs::write(
        dir.path().join("config.json"),
        br#"{"schema_version":1,"logging":{"level":"bogus","file_enabled":true}}"#,
    )
    .unwrap();

    let outcome = config::load(dir.path());
    assert_eq!(outcome.settings.logging.level, LevelName::Info);
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::InvalidValue));
    assert!(outcome.settings.logging.file_enabled);
}

#[test]
fn unreadable_path_yields_unwritable_notice() {
    let dir = tmp();
    // Make config.json a directory so reading it as a file fails (not NotFound).
    fs::create_dir(dir.path().join("config.json")).unwrap();

    let outcome = config::load(dir.path());
    assert_eq!(outcome.settings, Settings::default());
    assert!(outcome
        .notices
        .iter()
        .any(|n| n.kind == NoticeKind::Unwritable));
}
