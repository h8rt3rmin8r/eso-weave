//! Config Store: user-settings-only JSON with corruption resilience and forward
//! migration.
//!
//! [`load`] never panics; on any problem it degrades to defaults and returns a
//! [`Notice`] describing what happened. [`save`] writes UTF-8 without a byte
//! order mark, with LF endings and a trailing newline.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod state;

/// Current settings schema version.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Settings file name within the config directory.
pub const CONFIG_FILE_NAME: &str = "config.json";

/// A logging verbosity level as stored in settings.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LevelName {
    /// No events are captured.
    Off,
    /// Error events only.
    Error,
    /// Warnings and errors.
    Warn,
    /// Informational events and above (the default).
    #[default]
    Info,
    /// Debug events and above.
    Debug,
    /// All events, including trace.
    Trace,
}

impl LevelName {
    /// Parses a level name. Returns the parsed level and whether the input was a
    /// recognized value. An absent value maps to the default without a warning;
    /// an unrecognized value maps to the default and reports `false`.
    fn from_opt_str(value: Option<&str>) -> (LevelName, bool) {
        match value {
            None => (LevelName::Info, true),
            Some(raw) => match raw.to_ascii_lowercase().as_str() {
                "off" => (LevelName::Off, true),
                "error" => (LevelName::Error, true),
                "warn" => (LevelName::Warn, true),
                "info" => (LevelName::Info, true),
                "debug" => (LevelName::Debug, true),
                "trace" => (LevelName::Trace, true),
                _ => (LevelName::Info, false),
            },
        }
    }
}

/// The GUI theme.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// The dark theme (the default).
    #[default]
    Dark,
    /// The light theme.
    Light,
}

/// Operator-chosen logging preferences that belong to user settings.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct LoggingPrefs {
    /// The active logging level.
    pub level: LevelName,
    /// Whether the monthly file sink is enabled.
    pub file_enabled: bool,
}

impl Default for LoggingPrefs {
    fn default() -> Self {
        Self {
            level: LevelName::Info,
            file_enabled: false,
        }
    }
}

/// The persisted user configuration.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The settings schema version.
    pub schema_version: u32,
    /// Logging preferences.
    pub logging: LoggingPrefs,
    /// Input bindings as an action-name to key-name map. Absent or empty means
    /// the default bindings are used. This section is additive and backward
    /// compatible, so no schema version bump is required.
    #[serde(default)]
    pub bindings: BTreeMap<String, String>,
    /// Weave timing configuration, as an opaque JSON section owned by the weave
    /// module. Null or absent means the timing defaults are used. Additive and
    /// backward compatible.
    #[serde(default)]
    pub timing: serde_json::Value,
    /// Weave skill-slot configuration, as an opaque JSON section owned by the
    /// weave module. Null or absent means the slot defaults are used. Additive
    /// and backward compatible.
    #[serde(default)]
    pub skills: serde_json::Value,
    /// Beacon Manager configuration (AddOns path override and game
    /// environment), as an opaque JSON section owned by the beacon module. Null
    /// or absent means the beacon defaults are used. Additive and backward
    /// compatible.
    #[serde(default)]
    pub beacon: serde_json::Value,
    /// Fishing controller timing configuration, as
    /// an opaque JSON section owned by the fishing module. Null or absent means
    /// the fishing defaults are used. Additive and backward compatible.
    #[serde(default)]
    pub fishing: serde_json::Value,
    /// Auto-potion configuration (per-resource enables, thresholds, and retry
    /// interval), as an opaque JSON section owned by the potion module. Null or
    /// absent means the defaults are used, which
    /// includes every resource watch being off. Additive and backward compatible.
    ///
    /// Requested auto-potion enablement is deliberately absent because it is
    /// operator session state stored in `state.json`, not reusable configuration.
    #[serde(default)]
    pub potion: serde_json::Value,
    /// Latency-adaptive weave delay configuration (enabled flag and scale factor
    /// k), as an opaque JSON section owned by the weave module. Null or absent
    /// means the defaults are used. Additive and backward compatible.
    #[serde(default)]
    pub latency: serde_json::Value,
    /// Pixel bus reader configuration (sampling tolerance and intervals), as an
    /// opaque JSON section owned by the pixelbus module. Null or absent means the
    /// defaults are used. Additive and backward compatible.
    #[serde(default)]
    pub pixelbus: serde_json::Value,
    /// GUI preferences (theme and always-on-top), as an opaque JSON section owned
    /// by the app module. Null or absent means the defaults are used. Additive and
    /// backward compatible.
    #[serde(default)]
    pub ui: serde_json::Value,
    /// Local API and MCP service preference plus its persistent bearer
    /// credential, as an opaque JSON section owned by the local-service module.
    /// Runtime phase, endpoints, process identity, and failures never enter this
    /// settings store.
    #[serde(default)]
    pub local_service: serde_json::Value,
    /// Opt in to the independent local Fragcap feed. Connection state is transient.
    #[serde(default)]
    pub fragcap_enabled: bool,
    /// Independent user optouts for automatic data work, never runtime state.
    #[serde(default)]
    pub data_maintenance: crate::data_maintenance::DataMaintenancePrefs,
}

impl std::fmt::Debug for Settings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Settings")
            .field("schema_version", &self.schema_version)
            .field("logging", &self.logging)
            .field("bindings", &self.bindings)
            .field("timing", &self.timing)
            .field("skills", &self.skills)
            .field("beacon", &self.beacon)
            .field("fishing", &self.fishing)
            .field("potion", &self.potion)
            .field("latency", &self.latency)
            .field("pixelbus", &self.pixelbus)
            .field("ui", &self.ui)
            .field("local_service", &"<redacted>")
            .field("fragcap_enabled", &self.fragcap_enabled)
            .field("data_maintenance", &self.data_maintenance)
            .finish()
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            logging: LoggingPrefs::default(),
            bindings: BTreeMap::new(),
            timing: serde_json::Value::Null,
            skills: serde_json::Value::Null,
            beacon: serde_json::Value::Null,
            fishing: serde_json::Value::Null,
            potion: serde_json::Value::Null,
            latency: serde_json::Value::Null,
            pixelbus: serde_json::Value::Null,
            ui: serde_json::Value::Null,
            local_service: serde_json::Value::Null,
            fragcap_enabled: false,
            data_maintenance: crate::data_maintenance::DataMaintenancePrefs::default(),
        }
    }
}

/// The category of a [`Notice`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeKind {
    /// The settings file was unreadable as valid settings and was preserved.
    CorruptConfig,
    /// Unknown top-level keys were present and ignored.
    UnknownKeys,
    /// A field held an invalid value and fell back to its default.
    InvalidValue,
    /// Settings were migrated across schema versions.
    Migrated,
    /// The settings location could not be read.
    Unwritable,
}

/// A non-fatal condition surfaced from a Config Store operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The category of condition.
    pub kind: NoticeKind,
    /// A human-readable summary suitable for a warn-level log event.
    pub message: String,
}

/// The result of [`load`]: the resulting settings plus any notices.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoadOutcome {
    /// The loaded (or default) settings.
    pub settings: Settings,
    /// Any non-fatal notices raised during loading.
    pub notices: Vec<Notice>,
}

/// An error returned from [`save`].
#[derive(thiserror::Error, Debug)]
pub enum ConfigError {
    /// A filesystem error occurred.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// The settings could not be serialized.
    #[error("serialization error: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Deserialize, Default)]
struct RawSettings {
    #[serde(default)]
    schema_version: u32,
    #[serde(default)]
    logging: RawLogging,
    #[serde(default)]
    bindings: BTreeMap<String, String>,
    #[serde(default)]
    timing: serde_json::Value,
    #[serde(default)]
    skills: serde_json::Value,
    #[serde(default)]
    beacon: serde_json::Value,
    #[serde(default)]
    fishing: serde_json::Value,
    #[serde(default)]
    potion: serde_json::Value,
    #[serde(default)]
    latency: serde_json::Value,
    #[serde(default)]
    pixelbus: serde_json::Value,
    #[serde(default)]
    ui: serde_json::Value,
    #[serde(default)]
    local_service: serde_json::Value,
    #[serde(default)]
    data_maintenance: serde_json::Value,
}

#[derive(Deserialize, Default)]
struct RawLogging {
    #[serde(default)]
    level: Option<String>,
    #[serde(default)]
    file_enabled: Option<bool>,
}

/// Loads settings from `<config_dir>/config.json`.
///
/// A missing file yields defaults with no notice. A corrupt file is preserved
/// under a `.invalid` name and yields defaults with a [`NoticeKind::CorruptConfig`]
/// notice. Older schema versions are migrated forward; unknown keys and invalid
/// values are reported as notices rather than errors. Never panics.
pub fn load(config_dir: &Path) -> LoadOutcome {
    let path = config_dir.join(CONFIG_FILE_NAME);

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return LoadOutcome::default(),
        Err(err) => {
            return LoadOutcome {
                settings: Settings::default(),
                notices: vec![Notice {
                    kind: NoticeKind::Unwritable,
                    message: format!("could not read settings file: {err}"),
                }],
            };
        }
    };

    let value: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(_) => return corrupt(&path, "settings file is not valid JSON"),
    };

    let Some(object) = value.as_object() else {
        return corrupt(&path, "settings file is not a JSON object");
    };

    let mut notices = Vec::new();

    let known: BTreeSet<&str> = [
        "schema_version",
        "logging",
        "bindings",
        "timing",
        "skills",
        "beacon",
        "fishing",
        "potion",
        "latency",
        "pixelbus",
        "ui",
        "local_service",
        "fragcap_enabled",
        "data_maintenance",
    ]
    .into_iter()
    .collect();
    let unknown: Vec<String> = object
        .keys()
        .filter(|key| !known.contains(key.as_str()))
        .cloned()
        .collect();
    if !unknown.is_empty() {
        notices.push(Notice {
            kind: NoticeKind::UnknownKeys,
            message: format!("ignoring unknown settings keys: {}", unknown.join(", ")),
        });
    }

    // An invalid opt-in must never enable a subscription or discard valid settings.
    let fragcap_enabled = match object.get("fragcap_enabled") {
        None => false,
        Some(serde_json::Value::Bool(enabled)) => *enabled,
        Some(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: "Invalid fragcap_enabled setting. Fragcap is off.".into(),
            });
            false
        }
    };
    let raw: RawSettings = match serde_json::from_value(value) {
        Ok(raw) => raw,
        Err(_) => return corrupt(&path, "settings file does not match the expected shape"),
    };

    let (level, level_ok) = LevelName::from_opt_str(raw.logging.level.as_deref());
    if !level_ok {
        notices.push(Notice {
            kind: NoticeKind::InvalidValue,
            message: "invalid logging.level; using default (info)".to_string(),
        });
    }

    let data_maintenance = if raw.data_maintenance.is_null() {
        crate::data_maintenance::DataMaintenancePrefs::default()
    } else {
        serde_json::from_value(raw.data_maintenance.clone()).unwrap_or_else(|_| {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: "invalid data maintenance preferences; retaining valid independent optouts and defaulting malformed fields".into(),
            });
            crate::data_maintenance::DataMaintenancePrefs {
                catalog_disabled: raw.data_maintenance.get("catalog_disabled").and_then(serde_json::Value::as_bool).unwrap_or(false),
                native_processing_disabled: raw.data_maintenance.get("native_processing_disabled").and_then(serde_json::Value::as_bool).unwrap_or(false),
            }
        })
    };
    let mut settings = Settings {
        schema_version: raw.schema_version,
        logging: LoggingPrefs {
            level,
            file_enabled: raw.logging.file_enabled.unwrap_or(false),
        },
        bindings: raw.bindings,
        timing: raw.timing,
        skills: raw.skills,
        beacon: raw.beacon,
        fishing: raw.fishing,
        potion: raw.potion,
        latency: raw.latency,
        pixelbus: raw.pixelbus,
        ui: raw.ui,
        local_service: raw.local_service,
        fragcap_enabled,
        data_maintenance,
    };

    if settings.schema_version < CURRENT_SCHEMA_VERSION {
        notices.push(Notice {
            kind: NoticeKind::Migrated,
            message: format!(
                "migrated settings from schema {} to {CURRENT_SCHEMA_VERSION}",
                settings.schema_version
            ),
        });
        settings.schema_version = CURRENT_SCHEMA_VERSION;
    } else if settings.schema_version > CURRENT_SCHEMA_VERSION {
        notices.push(Notice {
            kind: NoticeKind::Migrated,
            message: format!(
                "settings schema {} is newer than supported {CURRENT_SCHEMA_VERSION}; loading best effort",
                settings.schema_version
            ),
        });
    }

    LoadOutcome { settings, notices }
}

/// Saves settings to `<config_dir>/config.json` as pretty JSON, UTF-8 without a
/// byte order mark, with LF endings and a trailing newline.
pub fn save(config_dir: &Path, settings: &Settings) -> Result<(), ConfigError> {
    std::fs::create_dir_all(config_dir)?;
    let mut json = serde_json::to_string_pretty(settings)?;
    json.push('\n');
    let path = config_dir.join(CONFIG_FILE_NAME);
    #[cfg(unix)]
    {
        use std::io::Write as _;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

        if path.exists() {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&path)?;
        file.write_all(json.as_bytes())?;
        file.sync_all()?;
    }
    #[cfg(not(unix))]
    {
        std::fs::write(&path, json.as_bytes())?;
    }
    Ok(())
}

fn corrupt(path: &Path, reason: &str) -> LoadOutcome {
    let message = match preserve_invalid(path) {
        Some(preserved) => format!(
            "{reason}; preserved corrupt file as {}",
            preserved.display()
        ),
        None => format!("{reason}; could not preserve corrupt file"),
    };
    LoadOutcome {
        settings: Settings::default(),
        notices: vec![Notice {
            kind: NoticeKind::CorruptConfig,
            message,
        }],
    }
}

/// Renames a corrupt file by appending `.invalid`, or `.invalid.N` when that
/// name is already taken, so a previously preserved file is never overwritten.
fn preserve_invalid(path: &Path) -> Option<PathBuf> {
    let mut base = path.as_os_str().to_owned();
    base.push(".invalid");
    let first = PathBuf::from(base);

    let target = if !first.exists() {
        first
    } else {
        let mut n = 2u32;
        loop {
            let mut candidate = path.as_os_str().to_owned();
            candidate.push(format!(".invalid.{n}"));
            let candidate = PathBuf::from(candidate);
            if !candidate.exists() {
                break candidate;
            }
            n += 1;
        }
    };

    std::fs::rename(path, &target).ok().map(|()| target)
}
