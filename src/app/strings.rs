//! Centralized user-facing UI strings: section titles, control labels, tooltips,
//! and settings help text.
//!
//! Keeping them in one place lets the render layer stay thin, keeps wording for
//! the same concept consistent across the window and the settings modal, and lets
//! tests assert coverage (every control has a tooltip) and hygiene (no user-facing
//! label contains an underscore).

// Status region titles.
pub const LIVE_HUD_TITLE: &str = "Live HUD";
pub const HUD_FRESHNESS_TITLE: &str = "HUD Freshness";
pub const HUD_FRESHNESS_TOOLTIP: &str =
    "Retained values are display-only. Automation and synthesized input remain blocked by current game evidence.";
pub const SYSTEM_STATE_TITLE: &str = "System and State";
pub const SYSTEM_STATE_TOOLTIP: &str =
    "Expand or collapse application, addon, and automation state. This layout preference is saved.";
pub const STATUS_TITLE: &str = "ESO Weave";
pub const FISHING_TITLE: &str = "Fishing";
pub const BEACON_TITLE: &str = "PixelBeacon";
pub const BEACON_SIGNAL_TITLE: &str = "PixelBeacon Signal";

pub const GAME_TITLE: &str = "Game";
pub const GAME_INSTALLATION_TITLE: &str = "Game Installation";
pub const GAME_RUNTIME_TITLE: &str = "Game State";
pub const LIFE_TITLE: &str = "Life State";
pub const ROLL_DODGE_TITLE: &str = "Roll Dodge";
pub const WORLD_TITLE: &str = "World State";
pub const TRAVEL_TITLE: &str = "Travel";

// Status region tooltips.
pub const STATUS_TOOLTIP: &str =
    "Whether the weave engine is running or suspended. Input is only ever sent while the game window is focused.";
pub const FISHING_TOOLTIP: &str =
    "Whether the fishing routine is active. It reads the Pixel Beacon signal to detect bites.";
pub const BEACON_TOOLTIP: &str =
    "The combined PixelBeacon package supplies current gameplay signals and automatic Catalog collection. This row shows installation state and warns when the installed addon does not support the current game API. PixelBeacon Signal independently reports current observations.";
pub const BEACON_UNMANAGED_TOOLTIP: &str =
    "This PixelBeacon folder is not a verified ESO Weave-managed copy. Back it up and move it out of AddOns before using Install; ESO Weave will not change it.";

pub const BEACON_SIGNAL_TOOLTIP: &str =
    "Whether a fresh PixelBeacon signal is currently available from the active ESO client.";

pub const GAME_INSTALLATION_TOOLTIP: &str =
    "Whether ESO is installed and which distribution platform supplied the authoritative evidence.";
pub const GAME_RUNTIME_TOOLTIP: &str =
    "Whether the ESO client is inactive, its launcher is open, or the game client is active.";
pub const WORLD_TOOLTIP: &str =
    "Whether ESO is loading or the current world has a complete fresh PixelBeacon baseline.";
pub const TRAVEL_TOOLTIP: &str =
    "Whether a recall or jump attempt is pending. Pending or unavailable evidence blocks all generated input.";
pub const ROLL_DODGE_TOOLTIP: &str =
    "Whether the player is currently roll dodging. Active or unavailable evidence blocks generated weave skills; physical input still passes through.";

// Fishing status indicators: plain language for each fishing routine phase, and
// for an idle state the reason the routine last stopped.
pub const FISHING_CASTING: &str = "Casting";
pub const FISHING_WAITING: &str = "Fishing (waiting for a bite)";
pub const FISHING_REELING: &str = "Reeling in";
pub const FISHING_RECASTING: &str = "Recasting";
pub const FISHING_IDLE: &str = "Idle";
pub const FISHING_IDLE_NO_CAST: &str = "Idle (no cast detected)";
pub const FISHING_IDLE_SIGNAL_LOST: &str = "Idle (signal lost)";
pub const FISHING_IDLE_GAME_INACTIVE: &str = "Idle (game not active)";
pub const FISHING_IDLE_UNFOCUSED: &str = "Idle (game not focused)";
pub const FISHING_IDLE_SUSPENDED: &str = "Idle (suspended)";
pub const FISHING_IDLE_PLAYER_UNAVAILABLE: &str = "Idle (player unavailable)";
pub const FISHING_IDLE_WORLD_UNAVAILABLE: &str = "Idle (world unavailable)";
pub const FISHING_IDLE_TRAVEL_PENDING: &str = "Idle (travel pending)";
pub const FISHING_IDLE_SETTINGS_CHANGED: &str = "Idle (settings changed)";
pub const FISHING_IDLE_LEFT_SPOT: &str = "Idle (left fishing spot)";
pub const FISHING_IDLE_INTERACT_UNAVAILABLE: &str = "Idle (Interact binding unavailable)";

// Status region toggles.
pub const SUSPEND_LABEL: &str = "Running";
pub const SUSPEND_TOOLTIP: &str = "Suspend or resume the weave engine.";
pub const FISHING_TOGGLE_LABEL: &str = "Fishing";
pub const FISHING_TOGGLE_TOOLTIP: &str = "Start or stop the fishing routine.";
pub const BEACON_INSTALL_TOOLTIP: &str =
    "Install the combined PixelBeacon package in the selected ESO AddOns folder. Enable it in ESO's Add-Ons menu; new Lua applies at the next natural addon load.";
pub const BEACON_UPDATE_TOOLTIP: &str =
    "Replace the managed combined PixelBeacon package with the bundled version. New Lua applies at the next natural addon load; SavedVariables and retained encounter history are kept.";
pub const BEACON_UNINSTALL_TOOLTIP: &str =
    "Remove the managed combined PixelBeacon package. SavedVariables, retained encounter history and neighboring addons are kept. Loaded Lua changes at the next natural addon load.";

// Weapon-bar section.
pub const WEAPON_BAR_TITLE: &str = "Weapon Bar";
pub const WEAPON_BAR_TOOLTIP: &str =
    "The active weapon bar and the weapon class detected on each bar. Requires the updated Pixel Beacon addon; shows Unknown without a signal.";

// Combat-state section.
pub const COMBAT_TITLE: &str = "Combat";
pub const COMBAT_TOOLTIP: &str =
    "Whether the character is in combat, read from the Pixel Beacon addon. Requires addon version 6 or later; shows Not detected without a signal. Nothing in the application acts on this yet.";

// Movement-state section.
pub const MOVEMENT_TITLE: &str = "Movement";
pub const ULTIMATE_TITLE: &str = "Ultimate";
pub const ULTIMATE_TOOLTIP: &str =
    "Exact stored Ultimate and the cast cost of the Ultimate slotted on the active weapon bar.";
pub const MOVEMENT_TOOLTIP: &str =
    "Whether the character is on foot, mounted, or inferred to be sprinting. Sprint detection requires Pixel Beacon version 19 and keyboard mode; unsupported modes remain truthful rather than guessed. Explicit sprinting defers auto-potion.";
pub const LIFE_TOOLTIP: &str =
    "Whether the character is alive, dead, or recovering through a named path. Only a coherent Alive signal permits automated input; unavailable evidence blocks safely.";

// Menu-gate section.
pub const MENU_TITLE: &str = "Game Context";
pub const MENU_TOOLTIP: &str =
    "Combines game activity, focus, Pixel Beacon freshness, and the observed game surface. Gameplay requires a fresh valid no-menu observation. Unavailable means the evidence is not authoritative. Menu and text-entry states gate input.";

// Resource section.
pub const HEALTH_TITLE: &str = "Health";
pub const STAMINA_TITLE: &str = "Stamina";
pub const MAGICKA_TITLE: &str = "Magicka";
pub const RESOURCE_TOOLTIP: &str =
    "The pool as a percentage of its current maximum, read from the Pixel Beacon addon. Requires addon version 8 or later; shows Not detected without a signal. Nothing in the application acts on these yet.";

// Quickslot section.
pub const QUICKSLOT_TITLE: &str = "Quickslot";
pub const QUICKSLOT_AVAILABILITY_TITLE: &str = "Potion Availability";
pub const QUICKSLOT_COOLDOWN_TITLE: &str = "Potion Cooldown";
pub const QUICKSLOT_TOOLTIP: &str =
    "What the selected quickslot contains, read from the Pixel Beacon addon. Requires addon version 13 or later and distinguishes empty, non-potion, unavailable, and potion states.";
pub const QUICKSLOT_AVAILABILITY_TOOLTIP: &str =
    "Whether a selected potion has stock and ESO reports its slot usable. Depleted and Blocked are non-actionable.";
pub const QUICKSLOT_COOLDOWN_TOOLTIP: &str =
    "The selected potion's independent slot cooldown. Ready or remaining time never decides whether the slot contains a potion.";

// Auto-potion section.
pub const AUTO_POTION_TITLE: &str = "Auto Potion";
pub const AUTO_POTION_OFF: &str = "Off";
pub const AUTO_POTION_DORMANT_GAME: &str = "Dormant: game inactive";
pub const AUTO_POTION_DORMANT_UNFOCUSED: &str = "Dormant: game unfocused";
pub const AUTO_POTION_BLOCKED_BEACON: &str = "Blocked: beacon unavailable";
pub const AUTO_POTION_BLOCKED_BINDING: &str = "Blocked: Quickslot binding unavailable";
pub const AUTO_POTION_BLOCKED_SUSPENDED: &str = "Blocked: input suspended";
pub const AUTO_POTION_BLOCKED_CONTEXT: &str = "Blocked: game context";
pub const AUTO_POTION_BLOCKED_SPRINTING: &str = "Blocked: sprinting";
pub const AUTO_POTION_BLOCKED_PLAYER_UNKNOWN: &str = "Blocked: life state unavailable";
pub const AUTO_POTION_BLOCKED_PLAYER_DEAD: &str = "Blocked: player dead";
pub const AUTO_POTION_BLOCKED_PLAYER_RECOVERING_GHOST: &str = "Blocked: ghost recovery";
pub const AUTO_POTION_BLOCKED_PLAYER_RECOVERING_WORLD: &str = "Blocked: world-activation recovery";
pub const AUTO_POTION_BLOCKED_PLAYER_RECOVERING_NO_LOAD: &str = "Blocked: no-load recovery";
pub const AUTO_POTION_BLOCKED_NO_WATCH: &str = "Blocked: no watched resource";
pub const AUTO_POTION_BLOCKED_RESOURCES: &str = "Blocked: resources unavailable";
pub const AUTO_POTION_BLOCKED_QUICKSLOT: &str = "Blocked: quickslot unavailable";
pub const AUTO_POTION_BLOCKED_NO_POTION: &str = "Blocked: no potion selected";
pub const AUTO_POTION_BLOCKED_POTION: &str = "Blocked: potion unavailable";
pub const AUTO_POTION_BLOCKED_COOLDOWN: &str = "Blocked: potion cooldown";
pub const AUTO_POTION_BLOCKED_RETRY: &str = "Blocked: retry interval";
pub const AUTO_POTION_READY: &str = "Ready";
pub const AUTO_POTION_TOGGLE_LABEL: &str = "Auto Potion";
pub const AUTO_POTION_TOOLTIP: &str =
    "Shows whether auto-potion is Off, dormant, blocked, ready, or just triggered. The switch records your request; the state names the current runtime result.";
pub const AUTO_POTION_TOGGLE_TOOLTIP: &str =
    "Turn auto-potion on or off (F3). It also needs at least one resource enabled in Settings; with none enabled it never fires.";
pub const CLUSTER_AUTO_POTION: &str = "Auto Potion";
pub const SET_POTION_HEALTH: Setting = Setting {
    label: "Watch Health (Threshold %)",
    help: "Fire when health is at or below this percentage. The rule is an OR across the enabled resources, so any one of them being low is enough.",
};
pub const SET_POTION_MAGICKA: Setting = Setting {
    label: "Watch Magicka (Threshold %)",
    help: "Fire when magicka is at or below this percentage.",
};
pub const SET_POTION_STAMINA: Setting = Setting {
    label: "Watch Stamina (Threshold %)",
    help: "Fire when stamina is at or below this percentage.",
};
pub const SET_POTION_ULTIMATE: Setting = Setting {
    label: "Watch Ultimate (Threshold %)",
    help: "Fire when current Ultimate divided by maximum Ultimate is at or below this percentage. Unknown current, unknown maximum, or zero maximum never qualifies.",
};
pub const SET_POTION_KEY: Setting = Setting {
    label: "Detected Quickslot Binding",
    help: "Read from ESO. Change Quickslot in ESO, then reload the UI if this status is not valid.",
};
pub const SET_POTION_RETRY: Setting = Setting {
    label: "Minimum Retry Interval (ms)",
    help: "The floor between two attempts. It covers the gap between pressing the key and the game reporting the resulting cooldown, which is at least one sampling interval. Raise it if potions are being spent too quickly.",
};

// Skills section.
pub const SKILLS_TITLE: &str = "Skills";
pub const SKILLS_TOOLTIP: &str =
    "Per-slot weave configuration: which slots are active, their weave type, and any delay override.";

/// The Skills grid columns as (header label, tooltip), left to right.
pub const SKILL_COLUMNS: [(&str, &str); 6] = [
    ("Skill", "The action slot this row configures."),
    ("Enabled", "Whether this slot takes part in the weave."),
    (
        "Weave",
        "The basic attack woven with this skill: light, heavy, bash, or block casting.",
    ),
    (
        "Override",
        "Use a custom delay for this slot instead of the global default for its weave type.",
    ),
    (
        "Delay (ms)",
        "The delay in milliseconds in effect for this slot: the override when set, otherwise the global default.",
    ),
    (
        "Cooldown",
        "How long this slot has left before it can be used again, read from the Pixel Beacon addon. Requires addon version 11 or later; shows a dash without a signal. Synergy always shows a dash because the game exposes no cooldown for it. Nothing in the application acts on this yet.",
    ),
];

// Live log.
pub const LOG_TITLE: &str = "Application Log";
pub const LOG_TOOLTIP: &str = "Recent ESO Weave diagnostic events for troubleshooting, separate from ESO combat logs and encounter recordings. Drag the divider above to resize.";
pub const LOG_FILTER_TOOLTIP: &str =
    "Record and show application diagnostics at this level or higher. Your saved choice also applies to file logging, not encounter recording or ESO's native combat logs.";

// Menu.
pub const MENU_FILE: &str = "File";
pub const MENU_VIEW: &str = "View";
pub const MENU_HELP: &str = "Help";
pub const MENU_DOCUMENTATION: &str = "Documentation";
pub const MENU_DOCUMENTATION_TOOLTIP: &str = "Open the complete offline guide in your browser.";
pub const MENU_SETTINGS: &str = "Settings";

pub const MENU_SETTINGS_TOOLTIP: &str = "Open settings.";
pub const MENU_EXIT: &str = "Exit";
pub const MENU_LOG_TOGGLE: &str = "Application Log";
pub const MENU_LOG_TOGGLE_TOOLTIP: &str = "Show or hide ESO Weave troubleshooting events; this does not start or stop encounter recording.";

// Save toast.
pub const SAVED_TOAST: &str = "Settings saved";

// Settings cluster titles.
pub const CLUSTER_APPEARANCE: &str = "Appearance";
pub const CLUSTER_COMBAT_TIMING: &str = "Combat Timing";
pub const CLUSTER_FISHING: &str = "Fishing";
pub const CLUSTER_BEACON: &str = "Addons and Game Readings";
pub const CLUSTER_LOCAL_SERVICE: &str = "Local API and MCP";
pub const CLUSTER_FRAGCAP: &str = "Fragcap";
pub const FRAGCAP_FEED_STATUS: &str = "Feed Status";
pub const CLUSTER_LOGGING: &str = "Application Logging";
pub const CLUSTER_KEYBINDINGS: &str = "Keybindings";
pub const FISHING_SETTINGS_APPLICATION_HELP: &str =
    "Fishing changes apply while ESO Weave is running. Changing a setting safely stops a requested or active Fishing session; enable it again to use the new values.";
pub const READER_SETTINGS_APPLICATION_HELP: &str =
    "Color Tolerance and sampling intervals apply while ESO Weave is running. Block Size remains staged until ESO reloads PixelBeacon and ESO Weave restarts.";
pub const LOCAL_SERVICE_WARNING: &str =
    "Connected clients can read live player state and query ESO Weave application data. Enable only for local clients you trust.";
pub const LOCAL_SERVICE_COPY_CREDENTIAL: &str = "Copy Credential";
pub const LOCAL_SERVICE_COPY_CREDENTIAL_HELP: &str =
    "Copy the bearer credential for a trusted local client. The credential is never shown in discovery or logs.";
pub const ACTION_SKILL_1: &str = "Skill 1";
pub const ACTION_SKILL_2: &str = "Skill 2";
pub const ACTION_SKILL_3: &str = "Skill 3";
pub const ACTION_SKILL_4: &str = "Skill 4";
pub const ACTION_SKILL_5: &str = "Skill 5";
pub const ACTION_ULTIMATE: &str = "Ultimate";
pub const ACTION_SYNERGY: &str = "Synergy";
pub const ACTION_TOGGLE_SUSPEND: &str = "Toggle Suspend";
pub const ACTION_TOGGLE_FISHING: &str = "Toggle Fishing";
pub const ACTION_TOGGLE_AUTO_POTION: &str = "Toggle Auto Potion";

/// A single settings option's label and help text.
pub struct Setting {
    /// The human-readable label (no underscore).
    pub label: &'static str,
    /// The one-line inline help shown beneath the control.
    pub help: &'static str,
}

pub const SET_THEME: Setting = Setting {
    label: "Theme",
    help: "The color scheme of the window.",
};
pub const SET_ALWAYS_ON_TOP: Setting = Setting {
    label: "Always on Top",
    help: "Keep the ESO Weave window above other windows.",
};
pub const SET_STALE_RETENTION: Setting = Setting {
    label: "Stale Retention (seconds)",
    help: "Keep the last coherent HUD visible after game, focus, or signal loss. Set 0 to clear immediately.",
};
pub const SET_GLOBAL_COOLDOWN: Setting = Setting {
    label: "Global Cooldown (ms)",
    help: "Minimum interval between weave executions.",
};
pub const SET_D_WEAVE: Setting = Setting {
    label: "Light Attack Delay (ms)",
    help: "Base gap between the basic attack and the skill key.",
};
pub const SET_D_HEAVY: Setting = Setting {
    label: "Heavy Attack Delay (ms)",
    help: "How long a heavy attack is held before the skill key.",
};
pub const SET_D_BASH: Setting = Setting {
    label: "Bash Delay (ms)",
    help: "Gap before the bash action in a bash attack.",
};
pub const SET_AUTO_TIMING: Setting = Setting {
    label: "Auto Timing from Weapon",
    help: "Set each bar's heavy-attack delay automatically from the weapon equipped on that bar.",
};
pub const SET_LATENCY_ENABLED: Setting = Setting {
    label: "Adapt to Latency",
    help: "Add a bounded latency allowance to Light Attack and Bash delays, capped at 300 ms.",
};
pub const SET_LATENCY_K: Setting = Setting {
    label: "Latency Factor",
    help: "Scale the latency allowance; higher values add more delay, capped at 300 ms.",
};
pub const SET_ARM_TIMEOUT: Setting = Setting {
    label: "Arm Timeout (ms)",
    help: "How long to wait for cast confirmation from PixelBeacon.",
};
pub const SET_REEL_DELAY: Setting = Setting {
    label: "Reel Delay (ms)",
    help: "Delay between detecting a bite and reeling in.",
};
pub const SET_RECAST_DELAY: Setting = Setting {
    label: "Recast Delay (ms)",
    help: "Delay before casting the line again after a catch or timeout.",
};
pub const SET_STOP_ON_DEPARTURE: Setting = Setting {
    label: "Stop Recasts on Departure",
    help: "With Connect to Fragcap on, Fishing stops when fresh position readings confirm you left the spot. Without current readings, Fishing can still recast.",
};
pub const SET_FISHING_INTERACT_KEY: Setting = Setting {
    label: "Detected Interact Binding",
    help: "Read from ESO. Change Interact in ESO, then reload the UI if this status is not valid.",
};
pub const SET_BEACON_PATH: Setting = Setting {
    label: "AddOns Folder Override",
    help: "Use this ESO AddOns folder for the combined PixelBeacon package and neighboring automatic data sources. Leave blank to discover supported game environments.",
};
pub const SET_BEACON_ENV: Setting = Setting {
    label: "Game Environment",
    help: "Choose Live (the regular game) or PTS (Public Test Server) for the combined package. Automatic processing preserves the actual Live or PTS source environment.",
};
pub const SET_BLOCK_PX: Setting = Setting {
    label: "Block Size (px)",
    help: "Advanced: the physical-pixel size of each beacon square, and the only way to shrink the on-screen overlay (which cannot be moved). Changing it re-deploys PixelBeacon and takes effect after /reloadui or relog and an ESO Weave restart.",
};
pub const SET_TOLERANCE: Setting = Setting {
    label: "Color Tolerance",
    help: "How much a sampled pixel may differ from the expected color and still match.",
};
pub const SET_INTERVAL_FISHING: Setting = Setting {
    label: "Fast Sample Interval (ms)",
    help: "How often the pixel signal is read while fishing or input interception is active. Interception is safety-capped at 375 ms.",
};
pub const SET_INTERVAL_IDLE: Setting = Setting {
    label: "Sample Interval While Idle (ms)",
    help: "How often the pixel signal is read while idle.",
};
pub const SET_LOG_LEVEL: Setting = Setting {
    label: "Log Level",
    help: "The lowest severity of ESO Weave application diagnostics to record and display. This does not change encounter recording or ESO combat logs.",
};
pub const SET_FILE_LOGGING: Setting = Setting {
    label: "Write Log to File",
    help: "Also write ESO Weave troubleshooting diagnostics to a monthly log file. Encounter recordings and ESO's native combat-log files are separate.",
};
pub const SET_LOCAL_SERVICE_ENABLED: Setting = Setting {
    label: "Local API and MCP Server",
    help: "Start or stop both authenticated local transports together. The setting is off by default and persists across restarts.",
};
pub const SET_FRAGCAP_ENABLED: Setting = Setting {
    label: "Connect to Fragcap",
    help: "Find and reconnect to a local ESO feed automatically. Turning this off disconnects only ESO Weave. PixelBeacon works either way.",
};

/// Every settings option, for coverage and hygiene tests.
pub const ALL_SETTINGS: [&Setting; 31] = [
    &SET_THEME,
    &SET_ALWAYS_ON_TOP,
    &SET_STALE_RETENTION,
    &SET_GLOBAL_COOLDOWN,
    &SET_D_WEAVE,
    &SET_D_HEAVY,
    &SET_D_BASH,
    &SET_AUTO_TIMING,
    &SET_LATENCY_ENABLED,
    &SET_LATENCY_K,
    &SET_ARM_TIMEOUT,
    &SET_REEL_DELAY,
    &SET_RECAST_DELAY,
    &SET_STOP_ON_DEPARTURE,
    &SET_FISHING_INTERACT_KEY,
    &SET_BEACON_PATH,
    &SET_BEACON_ENV,
    &SET_BLOCK_PX,
    &SET_TOLERANCE,
    &SET_INTERVAL_FISHING,
    &SET_INTERVAL_IDLE,
    &SET_POTION_HEALTH,
    &SET_POTION_MAGICKA,
    &SET_POTION_STAMINA,
    &SET_POTION_ULTIMATE,
    &SET_POTION_KEY,
    &SET_POTION_RETRY,
    &SET_LOG_LEVEL,
    &SET_FILE_LOGGING,
    &SET_LOCAL_SERVICE_ENABLED,
    &SET_FRAGCAP_ENABLED,
];

/// Visible field and settings labels governed by the title-case policy.
pub fn field_labels() -> Vec<&'static str> {
    let mut labels = vec![
        LIVE_HUD_TITLE,
        SYSTEM_STATE_TITLE,
        STATUS_TITLE,
        FISHING_TITLE,
        BEACON_TITLE,
        BEACON_SIGNAL_TITLE,
        GAME_TITLE,
        GAME_INSTALLATION_TITLE,
        GAME_RUNTIME_TITLE,
        LIFE_TITLE,
        ROLL_DODGE_TITLE,
        WORLD_TITLE,
        TRAVEL_TITLE,
        WEAPON_BAR_TITLE,
        COMBAT_TITLE,
        MOVEMENT_TITLE,
        MENU_TITLE,
        HEALTH_TITLE,
        STAMINA_TITLE,
        MAGICKA_TITLE,
        QUICKSLOT_TITLE,
        QUICKSLOT_AVAILABILITY_TITLE,
        QUICKSLOT_COOLDOWN_TITLE,
        AUTO_POTION_TITLE,
        SKILLS_TITLE,
        LOG_TITLE,
        CLUSTER_APPEARANCE,
        CLUSTER_COMBAT_TIMING,
        CLUSTER_FISHING,
        CLUSTER_BEACON,
        CLUSTER_AUTO_POTION,
        CLUSTER_LOCAL_SERVICE,
        CLUSTER_FRAGCAP,
        FRAGCAP_FEED_STATUS,
        CLUSTER_LOGGING,
        CLUSTER_KEYBINDINGS,
        ACTION_SKILL_1,
        ACTION_SKILL_2,
        ACTION_SKILL_3,
        ACTION_SKILL_4,
        ACTION_SKILL_5,
        ACTION_ULTIMATE,
        ACTION_SYNERGY,
        ACTION_TOGGLE_SUSPEND,
        ACTION_TOGGLE_FISHING,
        ACTION_TOGGLE_AUTO_POTION,
    ];
    labels.extend(ALL_SETTINGS.iter().map(|setting| setting.label));
    labels
}

/// Every user-facing label, for the no-underscore hygiene test.
pub fn all_labels() -> Vec<&'static str> {
    let mut labels = vec![
        STATUS_TITLE,
        FISHING_TITLE,
        BEACON_TITLE,
        GAME_INSTALLATION_TITLE,
        GAME_RUNTIME_TITLE,
        FISHING_CASTING,
        FISHING_WAITING,
        FISHING_REELING,
        FISHING_RECASTING,
        FISHING_IDLE,
        FISHING_IDLE_NO_CAST,
        FISHING_IDLE_SIGNAL_LOST,
        FISHING_IDLE_GAME_INACTIVE,
        FISHING_IDLE_UNFOCUSED,
        FISHING_IDLE_SUSPENDED,
        FISHING_IDLE_SETTINGS_CHANGED,
        FISHING_IDLE_LEFT_SPOT,
        SUSPEND_LABEL,
        FISHING_TOGGLE_LABEL,
        WEAPON_BAR_TITLE,
        COMBAT_TITLE,
        MOVEMENT_TITLE,
        MENU_TITLE,
        HEALTH_TITLE,
        STAMINA_TITLE,
        MAGICKA_TITLE,
        AUTO_POTION_TITLE,
        AUTO_POTION_TOGGLE_LABEL,
        AUTO_POTION_OFF,
        AUTO_POTION_DORMANT_GAME,
        AUTO_POTION_DORMANT_UNFOCUSED,
        AUTO_POTION_BLOCKED_BEACON,
        AUTO_POTION_BLOCKED_SUSPENDED,
        AUTO_POTION_BLOCKED_CONTEXT,
        AUTO_POTION_BLOCKED_SPRINTING,
        AUTO_POTION_BLOCKED_NO_WATCH,
        AUTO_POTION_BLOCKED_RESOURCES,
        AUTO_POTION_BLOCKED_QUICKSLOT,
        AUTO_POTION_BLOCKED_NO_POTION,
        AUTO_POTION_BLOCKED_POTION,
        AUTO_POTION_BLOCKED_COOLDOWN,
        AUTO_POTION_BLOCKED_RETRY,
        AUTO_POTION_READY,
        QUICKSLOT_TITLE,
        QUICKSLOT_AVAILABILITY_TITLE,
        QUICKSLOT_COOLDOWN_TITLE,
        SKILLS_TITLE,
        LOG_TITLE,
        MENU_FILE,
        MENU_VIEW,
        MENU_SETTINGS,
        MENU_EXIT,
        MENU_LOG_TOGGLE,
        SAVED_TOAST,
        CLUSTER_APPEARANCE,
        CLUSTER_COMBAT_TIMING,
        CLUSTER_FISHING,
        CLUSTER_BEACON,
        CLUSTER_AUTO_POTION,
        CLUSTER_FRAGCAP,
        FRAGCAP_FEED_STATUS,
        CLUSTER_LOGGING,
        CLUSTER_KEYBINDINGS,
    ];
    for (header, _) in SKILL_COLUMNS {
        labels.push(header);
    }
    for setting in ALL_SETTINGS {
        labels.push(setting.label);
    }
    labels
}

/// Every tooltip and help string, for the coverage (non-empty) test.
pub fn all_tooltips() -> Vec<&'static str> {
    let mut tips = vec![
        STATUS_TOOLTIP,
        FISHING_TOOLTIP,
        BEACON_TOOLTIP,
        BEACON_UNMANAGED_TOOLTIP,
        GAME_INSTALLATION_TOOLTIP,
        GAME_RUNTIME_TOOLTIP,
        SUSPEND_TOOLTIP,
        FISHING_TOGGLE_TOOLTIP,
        BEACON_INSTALL_TOOLTIP,
        BEACON_UPDATE_TOOLTIP,
        BEACON_UNINSTALL_TOOLTIP,
        WEAPON_BAR_TOOLTIP,
        COMBAT_TOOLTIP,
        MOVEMENT_TOOLTIP,
        MENU_TOOLTIP,
        RESOURCE_TOOLTIP,
        QUICKSLOT_TOOLTIP,
        QUICKSLOT_AVAILABILITY_TOOLTIP,
        QUICKSLOT_COOLDOWN_TOOLTIP,
        AUTO_POTION_TOOLTIP,
        AUTO_POTION_TOGGLE_TOOLTIP,
        SKILLS_TOOLTIP,
        LOG_TOOLTIP,
        LOG_FILTER_TOOLTIP,
        MENU_SETTINGS_TOOLTIP,
        MENU_LOG_TOGGLE_TOOLTIP,
        FISHING_SETTINGS_APPLICATION_HELP,
        READER_SETTINGS_APPLICATION_HELP,
    ];
    for (_, tip) in SKILL_COLUMNS {
        tips.push(tip);
    }
    for setting in ALL_SETTINGS {
        tips.push(setting.help);
    }
    tips
}
