//! Pixel Bus Reader: samples the PixelBeacon blocks from the game window surface
//! and decodes them into typed events.
//!
//! The decoders and the [`PixelBusReader`] state machine are pure and fully
//! tested with crafted samples and an injected clock. Surface sampling sits
//! behind the [`SurfaceSampler`] seam with a mock plus thin OS backends.

pub mod display;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

pub use display::{
    grid_fit, parse_user_settings, reconcile, DisplayDescriptor, DisplayDetector, DisplaySource,
    DisplayUpdate, GridFit, GridFitWatch, MeasuredDisplay, Point, Reconciliation, Size, StoredPair,
    StoredVideoSettings,
};
#[cfg(target_os = "linux")]
pub use linux::X11Sampler;
#[cfg(windows)]
pub use windows::GdiSampler;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::Duration;

use serde::Deserialize;

use crate::config::{Notice, NoticeKind};
use crate::input::native::{
    ModifierSet, NativeAction, NativeBindingSet, NativeBindingState, NativeChord, NativeControl,
};

/// A red-green-blue color triple sampled from a beacon point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    /// Creates a color from its channels.
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// The decoded fishing signal from the fishing block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishingSignal {
    /// No fishing block present.
    None,
    /// A cast is active and waiting.
    Waiting,
    /// A bite is detected.
    Bite,
}

/// The active weapon bar decoded from the weapon-bar block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveBar {
    /// The bar could not be determined.
    Unknown,
    /// The front (primary) bar is active.
    Front,
    /// The back (backup) bar is active.
    Back,
}

impl ActiveBar {
    /// Decodes the active bar from its wire code (0 unknown, 1 front, 2 back).
    pub fn from_code(code: u8) -> Self {
        match code {
            1 => ActiveBar::Front,
            2 => ActiveBar::Back,
            _ => ActiveBar::Unknown,
        }
    }
}

/// A normalized weapon class on one bar. The integer codes are a fixed contract
/// shared byte-for-byte with the PixelBeacon addon (`PixelBeacon.lua`), which maps
/// the game `WEAPONTYPE_*` constants to these codes, so the reader never depends on
/// the raw game enum integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponClass {
    /// No weapon or an unrecognized class (code 0).
    Unknown,
    /// Dual wield (code 1).
    DualWield,
    /// Two handed (code 2).
    TwoHanded,
    /// One hand and shield (code 3).
    SwordAndShield,
    /// Bow (code 4).
    Bow,
    /// Destruction staff (code 5).
    DestructionStaff,
    /// Restoration staff (code 6).
    RestorationStaff,
}

impl WeaponClass {
    /// Decodes a weapon class from its wire code (a 0..6 nibble).
    pub fn from_code(code: u8) -> Self {
        match code {
            1 => WeaponClass::DualWield,
            2 => WeaponClass::TwoHanded,
            3 => WeaponClass::SwordAndShield,
            4 => WeaponClass::Bow,
            5 => WeaponClass::DestructionStaff,
            6 => WeaponClass::RestorationStaff,
            _ => WeaponClass::Unknown,
        }
    }
}

/// The decoded weapon-bar signal: the active bar and each bar's weapon class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponBarSignal {
    /// The active weapon bar.
    pub bar: ActiveBar,
    /// The weapon class on the front bar.
    pub front: WeaponClass,
    /// The weapon class on the back bar.
    pub back: WeaponClass,
}

impl WeaponBarSignal {
    /// Returns a signal in which neither the active bar nor either weapon class
    /// is currently authoritative.
    pub const fn new_unknown() -> Self {
        Self {
            bar: ActiveBar::Unknown,
            front: WeaponClass::Unknown,
            back: WeaponClass::Unknown,
        }
    }
}

/// The green marker that identifies a weapon-bar sample (distinct from the latency
/// marker `0xA5` so tolerance can never confuse the two).
const WEAPON_MARKER: u8 = 0x5A;

/// The decoded combat signal from the combat block.
///
/// [`CombatSignal::Unknown`] is not a fourth game state. It means the companion
/// could not read the signal: the block is absent (an addon older than version 6
/// draws only four blocks), the sample failed validation, or the beacon signal is
/// lost. It is deliberately distinct from [`CombatSignal::OutOfCombat`], because
/// collapsing the two would make a missing addon look like a peaceful session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CombatSignal {
    /// The combat state could not be read.
    #[default]
    Unknown,
    /// The player is not in combat.
    OutOfCombat,
    /// The player is in combat.
    InCombat,
}

/// The green marker that identifies a combat sample.
///
/// Chosen at least 45 away from every other green that appears at a block center
/// (see [`BLOCK_CENTER_GREENS`]), which is more than twenty times the default
/// tolerance. Its nibble swap `0xD2` is reserved as the natural marker for the
/// next block added to the strip, continuing the `0xA5` and `0x5A` pairing.
const COMBAT_MARKER: u8 = 0x2D;
/// The red channel encoding the in-combat state.
const COMBAT_IN_RED: u8 = 0xE0;
/// The red channel encoding the out-of-combat state.
const COMBAT_OUT_RED: u8 = 0x20;

/// Which native game UI surface is active, decoded from the menu block.
///
/// [`MenuSurface::None`] means gameplay: a valid block authoritatively reports
/// that no surface is active. Missing or invalid evidence is represented by an
/// outer `Option` at the decoder and event boundaries.
///
/// [`MenuSurface::Other`] is a surface the addon could not name. It gates exactly
/// like a named one: the addon decides that a surface is active from the game's
/// UI-mode state before it tries to label it, so an unrecognized or renamed scene
/// costs precision in the readout and never costs the gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuSurface {
    /// No surface is active; the operator is playing.
    #[default]
    None,
    /// The system (Escape) menu.
    SystemMenu,
    /// The world map.
    Map,
    /// Inventory.
    Inventory,
    /// Mail.
    Mail,
    /// Character and skills.
    Character,
    /// The guild store.
    GuildStore,
    /// The crown store.
    CrownStore,
    /// The journal.
    Journal,
    /// Chat text entry is open.
    ChatEntry,
    /// A surface the addon does not enumerate.
    Other,
}

impl MenuSurface {
    /// Decodes a surface from its wire code (`0..=MENU_CODE_MAX`).
    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => MenuSurface::None,
            1 => MenuSurface::SystemMenu,
            2 => MenuSurface::Map,
            3 => MenuSurface::Inventory,
            4 => MenuSurface::Mail,
            5 => MenuSurface::Character,
            6 => MenuSurface::GuildStore,
            7 => MenuSurface::CrownStore,
            8 => MenuSurface::Journal,
            9 => MenuSurface::ChatEntry,
            10 => MenuSurface::Other,
            _ => return None,
        })
    }

    /// Whether this surface gates input. True for everything except gameplay.
    ///
    /// The gate never asks which surface it is, only that it is not
    /// [`MenuSurface::None`], so a surface the addon could not name still gates.
    pub fn gates(self) -> bool {
        self != MenuSurface::None
    }
}

/// The green marker that identifies a menu sample. The nibble swap of the combat
/// marker, as that block's documentation reserved.
const MENU_MARKER: u8 = 0xD2;
/// The red-channel spacing between adjacent surface codes. Twelve times the
/// default tolerance, so a code can never be read as its neighbour.
const MENU_CODE_STEP: u8 = 24;
/// The highest surface code (the generic "other" value).
const MENU_CODE_MAX: u8 = 10;

/// A decoded resource reading: a whole percentage, or unreadable.
///
/// [`ResourceLevel::Unknown`] is deliberately distinct from `Percent(0)`. Zero
/// means the pool is genuinely empty, which is a real and important state; unknown
/// means there is no reading at all (an addon older than version 8 draws no
/// resource blocks, the sample failed validation, or the beacon signal is lost).
/// Collapsing them would make a missing addon look like a dead character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResourceLevel {
    /// The resource could not be read.
    #[default]
    Unknown,
    /// A whole percentage of the resource current maximum, 0 to 100.
    Percent(u8),
}

/// The three resource pools as one value, so they travel and are stored together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceSet {
    /// Health, as a percentage of its current maximum.
    pub health: ResourceLevel,
    /// Stamina, as a percentage of its current maximum.
    pub stamina: ResourceLevel,
    /// Magicka, as a percentage of its current maximum.
    pub magicka: ResourceLevel,
}

impl ResourceSet {
    /// A set with every resource unreadable. This is both the starting value and
    /// the value every failure mode produces.
    pub fn new_unknown() -> Self {
        Self::default()
    }
}

/// One exact Ultimate point value, or unavailable evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UltimateValue {
    /// The value could not be read or is outside the wire contract.
    #[default]
    Unknown,
    /// An exact point value from 0 through 510.
    Points(u16),
}

/// Exact stored Ultimate and both slotted bar costs as one display-only value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UltimateTelemetry {
    pub current: UltimateValue,
    pub maximum: UltimateValue,
    pub front_cost: UltimateValue,
    pub back_cost: UltimateValue,
}

impl UltimateTelemetry {
    /// The initial, unsupported, corrupt, and signal-loss value.
    pub fn new_unknown() -> Self {
        Self::default()
    }
}

// Each 9-bit scalar uses one of two field-specific markers for bit 8. Red
// carries bits 0 through 7 and blue remains the complement checksum.
pub const ULTIMATE_CURRENT_LOW_MARKER: u8 = 0x05;
pub const ULTIMATE_CURRENT_HIGH_MARKER: u8 = 0x7B;
pub const ULTIMATE_MAX_LOW_MARKER: u8 = 0x1B;
pub const ULTIMATE_MAX_HIGH_MARKER: u8 = 0x5F;
pub const ULTIMATE_FRONT_LOW_MARKER: u8 = 0x27;
pub const ULTIMATE_FRONT_HIGH_MARKER: u8 = 0x48;
pub const ULTIMATE_BACK_LOW_MARKER: u8 = 0x32;
pub const ULTIMATE_BACK_HIGH_MARKER: u8 = 0x3D;
const ULTIMATE_UNAVAILABLE: u16 = 0x1FF;

/// The green marker identifying a health sample.
const HEALTH_MARKER: u8 = 0x16;
/// The green marker identifying a stamina sample.
const STAMINA_MARKER: u8 = 0x6D;
/// The green marker identifying a magicka sample.
const MAGICKA_MARKER: u8 = 0xBB;
/// The payload the addon publishes when a resource maximum is zero or unreadable.
/// It passes the marker and checksum checks and fails the range check, so it needs
/// no special case in the decoder and can never be confused with a real value.
pub const RESOURCE_UNAVAILABLE: u8 = 0xFF;
/// The highest publishable percentage.
const RESOURCE_MAX_PERCENT: u8 = 100;

/// The player's movement mode, decoded from the movement block.
///
/// Sprinting is a bounded keyboard-mode inference supplied by addon version 19.
/// Mounted sprint remains unavailable because ESO exposes no authoritative
/// signal for it, so the corresponding wire value stays reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MovementSignal {
    /// The movement state could not be read.
    #[default]
    Unknown,
    /// The player is not mounted.
    OnFoot,
    /// The player is mounted.
    Mounted,
    /// The on-foot player satisfies the bounded keyboard-mode sprint inference.
    Sprinting,
}

/// The player's authoritative life state.
///
/// Unknown is the fail-closed value for an absent legacy block, invalid capture,
/// or signal loss. Only [`LifeState::Alive`] permits synthesized input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LifeState {
    /// No trustworthy life-state evidence is available.
    #[default]
    Unknown,
    /// The player is alive and can perform ordinary actions.
    Alive,
    /// The player is dead.
    Dead,
    /// A death episode is still resolving through the identified recovery path.
    Recovering(RecoveryPath),
}

impl LifeState {
    /// Whether this state must block every synthesized-input path.
    pub fn gates(self) -> bool {
        self != Self::Alive
    }
}

/// The evidence path that must complete before a death episode can publish Alive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryPath {
    /// The player is leaving ghost or soul form.
    Ghost,
    /// Recovery crossed a world deactivation and requires a fresh activation.
    WorldActivation,
    /// Recovery stayed in the same loaded world and needs a later coherent baseline.
    NoLoad,
}

/// Whether ESO has a fully re-baselined active world or is transitioning.
///
/// Unknown covers addon startup, an absent legacy block, invalid capture, signal
/// loss, and inactive game runtime. This slice publishes the observation only;
/// the travel safety issue consumes it later with pre-loading travel evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorldState {
    /// No trustworthy world-state evidence is available.
    #[default]
    Unknown,
    /// ESO has deactivated the player for a loading or world transition.
    Transitioning,
    /// ESO has activated the player and PixelBeacon completed its fresh baseline.
    Active,
}

impl WorldState {
    /// Whether this lifecycle observation forbids synthesized input.
    pub fn gates(self) -> bool {
        self != Self::Active
    }
}

/// Whether ESO is inside the cancellable interval of a travel attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TravelState {
    /// No trustworthy current travel evidence is available.
    #[default]
    Unknown,
    /// Valid lifecycle data reports no pending travel.
    Inactive,
    /// A recall or jump attempt is pending.
    Pending,
}

impl TravelState {
    /// Whether this observation forbids synthesized input.
    pub fn gates(self) -> bool {
        self != Self::Inactive
    }
}

/// Whether the player is inside the bounded roll-dodge action window.
///
/// Unknown and Active both gate generated weave work. Only a positively decoded
/// Inactive observation releases that gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RollDodgeState {
    /// No trustworthy current roll-dodge evidence is available.
    #[default]
    Unknown,
    /// The addon positively reports no active roll dodge.
    Inactive,
    /// The addon observed roll-dodge entry and has not observed or inferred exit.
    Active,
}

impl RollDodgeState {
    /// Whether generated weave work must be blocked.
    pub fn gates(self) -> bool {
        self != Self::Inactive
    }
}

/// The green marker identifying the B21 life-state sample.
///
/// This is the midpoint of the widest remaining gap in
/// [`BLOCK_CENTER_GREENS`], nine channel values from its nearest neighbor and
/// more than four times the default tolerance.
const LIFE_MARKER: u8 = 0x89;
const LIFE_ALIVE_RED: u8 = 0x20;
const LIFE_RECOVERING_NO_LOAD_RED: u8 = 0x50;
const LIFE_DEAD_RED: u8 = 0x80;
const LIFE_RECOVERING_WORLD_RED: u8 = 0xB0;
const LIFE_RECOVERING_GHOST_RED: u8 = 0xE0;

/// The green marker identifying the B22 world-state sample.
///
/// This is the midpoint of the widest useful remaining gap in
/// [`BLOCK_CENTER_GREENS`], six channel values from both nearest neighbors and
/// three times the default tolerance.
const WORLD_MARKER: u8 = 0xCC;
const WORLD_UNKNOWN_RED: u8 = 0x20;
const WORLD_TRANSITIONING_RED: u8 = 0x80;
const WORLD_ACTIVE_RED: u8 = 0xE0;

/// The green marker identifying the B23 roll-dodge sample.
///
/// This is the midpoint of the widest remaining gap in
/// [`BLOCK_CENTER_GREENS`], six channel values from both nearest neighbors and
/// three times the default tolerance.
const ROLL_DODGE_MARKER: u8 = 0xF9;
const ROLL_DODGE_UNKNOWN_RED: u8 = 0x20;
const ROLL_DODGE_INACTIVE_RED: u8 = 0x80;
const ROLL_DODGE_ACTIVE_RED: u8 = 0xE0;

/// The green marker identifying the B24 travel-state sample.
const TRAVEL_MARKER: u8 = 0x13;
const TRAVEL_UNKNOWN_RED: u8 = 0x20;
const TRAVEL_INACTIVE_RED: u8 = 0x80;
const TRAVEL_PENDING_RED: u8 = 0xE0;

/// The green marker that identifies a movement sample.
///
/// Chosen as the midpoint of the widest gap left in [`BLOCK_CENTER_GREENS`]
/// (`0x2D` to `0x5A`), which puts it 22 from its nearest neighbour, eleven times
/// the default tolerance. `0xE8`, the midpoint of the equally wide `0xD2` to
/// `0xFF` gap, ties on separation and lost the tiebreak: unrelated screen content
/// behind the overlay clusters at the channel extremes, and `0xE8` sits 23 from
/// `0xFF` where this sits 67 from `0x00` and 188 from `0xFF`.
///
/// The nibble-swap convention (`0xA5`/`0x5A`, then `0x2D`/`0xD2`) is deliberately
/// not continued: it was a mnemonic for picking a second value near a first, the
/// resource markers already abandoned it, and `0x34` would sit 7 from `0x2D`.
const MOVEMENT_MARKER: u8 = 0x43;
/// The red channel encoding the on-foot state. Code `0b00`.
const MOVEMENT_ON_FOOT_RED: u8 = 0x20;
/// The red channel encoding the mounted state. Code `0b01`.
const MOVEMENT_MOUNTED_RED: u8 = 0x60;
/// The red channel encoding on-foot keyboard-mode sprinting. Code `0b10`.
const MOVEMENT_SPRINT_ON_FOOT_RED: u8 = 0xA0;

/// One skill slot's cooldown, decoded from its block.
///
/// [`SlotCooldown::Ready`] is a distinct variant rather than a zero duration so
/// that "usable now" cannot be confused with "a duration that rounds to zero",
/// and so a consumer can match on readiness without a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlotCooldown {
    /// The cooldown could not be read, or the game reports none for this slot.
    #[default]
    Unknown,
    /// The slot is off cooldown.
    Ready,
    /// Milliseconds remaining, quantized to `COOLDOWN_STEP_MS` steps and
    /// saturating at `COOLDOWN_STEP_MS * COOLDOWN_MAX_STEPS`.
    RemainingMs(u16),
}

/// The six action slots the game exposes a cooldown for, as one value, so they
/// travel and are stored together.
///
/// Synergy has no field. It is a contextual prompt rather than an action slot,
/// so the game reports no cooldown for it in any state; see
/// `specs/037-cooldown-blocks/research.md` R1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CooldownSet {
    /// Skill slot 1.
    pub skill_1: SlotCooldown,
    /// Skill slot 2.
    pub skill_2: SlotCooldown,
    /// Skill slot 3.
    pub skill_3: SlotCooldown,
    /// Skill slot 4.
    pub skill_4: SlotCooldown,
    /// Skill slot 5.
    pub skill_5: SlotCooldown,
    /// The ultimate slot.
    pub ultimate: SlotCooldown,
}

impl CooldownSet {
    /// A set in which every slot is unknown.
    pub fn new_unknown() -> Self {
        Self::default()
    }
}

/// The green markers identifying each cooldown sample.
///
/// Chosen as the midpoints of the six widest gaps left in
/// [`BLOCK_CENTER_GREENS`], which puts the minimum separation across the whole
/// registry at 11, five and a half times the default tolerance. That is tighter
/// than a single added mark can achieve, and it is the honest price of adding six
/// at once: with seventeen values in a 256-wide channel and the incumbents fixed,
/// 11 is the best achievable minimum.
///
/// Six distinct marks rather than one shared mark, because six adjacent squares
/// carrying the same kind of value are exactly where a geometry error off by one
/// block would otherwise decode a neighbour's cooldown as this slot's, silently
/// and plausibly.
const COOLDOWN_SKILL1_MARKER: u8 = 0x0B;
/// The green marker identifying the skill 2 cooldown sample.
const COOLDOWN_SKILL2_MARKER: u8 = 0x21;
/// The green marker identifying the skill 3 cooldown sample.
const COOLDOWN_SKILL3_MARKER: u8 = 0x4E;
/// The green marker identifying the skill 4 cooldown sample.
const COOLDOWN_SKILL4_MARKER: u8 = 0x92;
/// The green marker identifying the skill 5 cooldown sample.
const COOLDOWN_SKILL5_MARKER: u8 = 0xC6;
/// The green marker identifying the ultimate cooldown sample.
const COOLDOWN_ULTIMATE_MARKER: u8 = 0xE8;
/// Milliseconds per encoded step.
const COOLDOWN_STEP_MS: u16 = 50;
/// The largest encodable step count. A longer cooldown saturates here rather than
/// wrapping, so it reads as "at least this long" instead of as a small number.
const COOLDOWN_MAX_STEPS: u8 = 254;
/// The payload the addon publishes when the game reports no cooldown. Like
/// [`RESOURCE_UNAVAILABLE`] it passes the marker and checksum checks and fails
/// the range check, so it needs no special case in the decoder.
const COOLDOWN_UNAVAILABLE: u8 = 255;

/// Why a selected quickslot observation cannot be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickslotUnavailableReason {
    /// No fresh beacon signal exists.
    NoSignal,
    /// The addon publishes the legacy four-block contract without B20.
    LegacyProtocol,
    /// B20 is present but fails its marker, checksum, or code validation.
    CorruptProtocol,
    /// A required ESO API primitive or constant is absent.
    UnsupportedApi,
    /// ESO did not provide a valid selected slot.
    InvalidSelection,
    /// The independently sampled slot facts contradict one another.
    InconsistentFacts,
}

/// The bounded kind of a selected quickslot entry that is not a potion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickslotNonPotionKind {
    Item,
    Collectible,
    QuestItem,
    Emote,
    QuickChat,
    Other,
}

/// Whether a positively classified potion can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickslotPotionAvailability {
    /// The selected potion's stack is empty.
    Depleted,
    /// The stack is positive but ESO reports that the slot is not usable.
    Blocked,
    /// The stack is positive and ESO reports that the slot is usable.
    Usable,
}

/// The explicit classification carried by B20.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickslotClassification {
    Unavailable(QuickslotUnavailableReason),
    Empty,
    NonPotion(QuickslotNonPotionKind),
    Potion(QuickslotPotionAvailability),
}

/// The active quickslot, decoded from its five blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickslotState {
    /// The sole authority for what the selected slot represents.
    pub classification: QuickslotClassification,
    /// How long the quickslot has left before it can be used.
    pub cooldown: SlotCooldown,
    /// The potion identity when all three identity blocks decode.
    pub item_id: Option<u32>,
}

impl QuickslotState {
    /// The initial state and the cleared state: nothing known.
    pub fn new_unknown() -> Self {
        Self {
            classification: QuickslotClassification::Unavailable(
                QuickslotUnavailableReason::NoSignal,
            ),
            cooldown: SlotCooldown::Unknown,
            item_id: None,
        }
    }

    /// Whether the active quickslot explicitly holds a potion.
    pub fn is_potion(&self) -> bool {
        matches!(self.classification, QuickslotClassification::Potion(_))
    }

    /// Whether ESO explicitly reports a positive-stack usable potion.
    pub fn is_usable_potion(&self) -> bool {
        matches!(
            self.classification,
            QuickslotClassification::Potion(QuickslotPotionAvailability::Usable)
        )
    }

    /// Whether the observation itself satisfies the explicit quickslot half of
    /// the future automation contract. Runtime activation remains disabled in
    /// S042; issue #25 adopts this predicate end to end.
    pub fn authorizes_auto_potion(&self) -> bool {
        self.is_usable_potion()
    }
}

/// The green marker identifying the quickslot cooldown sample (B16).
///
/// Chosen, like every mark since slice 031, as the midpoint of one of the widest
/// gaps left in [`BLOCK_CENTER_GREENS`]. See
/// `specs/038-quickslot-blocks/research.md` R5: the four marks this slice adds
/// take the four widest remaining gaps and leave the minimum adjacent separation
/// across the whole registry unchanged at 11, which is more than five times the
/// default tolerance.
const QUICKSLOT_MARKER: u8 = 0x38;
/// The green marker identifying the quickslot item identity's high byte (B17).
const QUICKSLOT_ID_HI_MARKER: u8 = 0xB0;
/// The green marker identifying the quickslot item identity's middle byte (B18).
const QUICKSLOT_ID_MID_MARKER: u8 = 0xDD;
/// The green marker identifying the quickslot item identity's low byte (B19).
const QUICKSLOT_ID_LO_MARKER: u8 = 0xF3;
/// The green marker identifying the explicit quickslot classification (B20).
const QUICKSLOT_STATE_MARKER: u8 = 0x76;

const QUICKSLOT_UNAVAILABLE_API: u8 = 0x10;
const QUICKSLOT_INVALID_SELECTION: u8 = 0x20;
const QUICKSLOT_INCONSISTENT: u8 = 0x30;
const QUICKSLOT_EMPTY: u8 = 0x40;
const QUICKSLOT_NON_POTION_ITEM: u8 = 0x50;
const QUICKSLOT_NON_POTION_COLLECTIBLE: u8 = 0x60;
const QUICKSLOT_NON_POTION_QUEST_ITEM: u8 = 0x70;
const QUICKSLOT_NON_POTION_EMOTE: u8 = 0x80;
const QUICKSLOT_NON_POTION_QUICK_CHAT: u8 = 0x90;
const QUICKSLOT_NON_POTION_OTHER: u8 = 0xA0;
const QUICKSLOT_POTION_DEPLETED: u8 = 0xB0;
const QUICKSLOT_POTION_BLOCKED: u8 = 0xC0;
const QUICKSLOT_POTION_USABLE: u8 = 0xD0;

/// Every green-channel value that appears at the center of a beacon block, with
/// the block it belongs to.
///
/// This is the registry a new block's marker is chosen against. Adding a block
/// means adding its green here; `tests/pixelbus.rs` asserts every pair is
/// separated by more than the default tolerance, so a colliding marker fails the
/// build and names the collision instead of silently decoding as its neighbour
/// when the strip geometry is off by a block.
pub const BLOCK_CENTER_GREENS: [(&str, u8); 37] = [
    ("H0 layout magic", LAYOUT_MAGIC_G),
    ("H1 layout high marker", LAYOUT_HIGH_MARKER),
    ("H2 layout low marker", LAYOUT_LOW_MARKER),
    ("B0 status", 0x00),
    ("B1 fishing waiting", 0x80),
    ("B1 fishing bite", 0xFF),
    ("B2 latency marker", 0xA5),
    ("B3 weapon marker", WEAPON_MARKER),
    ("B4 combat marker", COMBAT_MARKER),
    ("B5 menu marker", MENU_MARKER),
    ("B6 health marker", HEALTH_MARKER),
    ("B7 stamina marker", STAMINA_MARKER),
    ("B8 magicka marker", MAGICKA_MARKER),
    ("B9 movement marker", MOVEMENT_MARKER),
    ("B10 cooldown skill 1 marker", COOLDOWN_SKILL1_MARKER),
    ("B11 cooldown skill 2 marker", COOLDOWN_SKILL2_MARKER),
    ("B12 cooldown skill 3 marker", COOLDOWN_SKILL3_MARKER),
    ("B13 cooldown skill 4 marker", COOLDOWN_SKILL4_MARKER),
    ("B14 cooldown skill 5 marker", COOLDOWN_SKILL5_MARKER),
    ("B15 cooldown ultimate marker", COOLDOWN_ULTIMATE_MARKER),
    ("B16 quickslot marker", QUICKSLOT_MARKER),
    ("B17 quickslot id high marker", QUICKSLOT_ID_HI_MARKER),
    ("B18 quickslot id middle marker", QUICKSLOT_ID_MID_MARKER),
    ("B19 quickslot id low marker", QUICKSLOT_ID_LO_MARKER),
    ("B20 quickslot state marker", QUICKSLOT_STATE_MARKER),
    ("B21 life-state marker", LIFE_MARKER),
    ("B22 world-state marker", WORLD_MARKER),
    ("B23 roll-dodge marker", ROLL_DODGE_MARKER),
    ("B24 travel-state marker", TRAVEL_MARKER),
    (
        "B25 ultimate current low marker",
        ULTIMATE_CURRENT_LOW_MARKER,
    ),
    (
        "B25 ultimate current high marker",
        ULTIMATE_CURRENT_HIGH_MARKER,
    ),
    ("B26 ultimate max low marker", ULTIMATE_MAX_LOW_MARKER),
    ("B26 ultimate max high marker", ULTIMATE_MAX_HIGH_MARKER),
    ("B27 ultimate front low marker", ULTIMATE_FRONT_LOW_MARKER),
    ("B27 ultimate front high marker", ULTIMATE_FRONT_HIGH_MARKER),
    ("B28 ultimate back low marker", ULTIMATE_BACK_LOW_MARKER),
    ("B28 ultimate back high marker", ULTIMATE_BACK_HIGH_MARKER),
];

/// A typed event decoded from the pixel bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelBusEvent {
    /// A change in the validated bus geometry or its unavailable reason.
    Layout(LayoutState),
    /// The status block is present.
    Heartbeat,
    /// The status block has been absent past the timeout.
    SignalLost,
    /// A cast became active and waiting.
    FishingStarted,
    /// A bite was detected.
    BiteDetected,
    /// Fishing stopped (block absent).
    FishingStopped,
    /// A decoded server latency in milliseconds.
    Latency(u16),
    /// A change in the active weapon bar or a bar's weapon class.
    WeaponBar(WeaponBarSignal),
    /// A change in the decoded combat state, including a change to
    /// [`CombatSignal::Unknown`] when the block stops decoding.
    Combat(CombatSignal),
    /// A change in the decoded menu observation. `Some(MenuSurface::None)` is a
    /// valid gameplay observation; `None` means the block is unavailable.
    MenuGate(Option<MenuSurface>),
    /// A change in any decoded resource level. Carries all three, so a sample in
    /// which several move at once (the common case in combat) is one event rather
    /// than three.
    Resources(ResourceSet),
    /// A change in exact stored Ultimate or either slotted bar cost.
    Ultimate(UltimateTelemetry),
    /// A change in decoded movement. Explicit sprint is consumed by auto-potion;
    /// all other values remain observational.
    Movement(MovementSignal),
    /// A change in any decoded slot cooldown. Carries all six, so a single weave
    /// that moves several slots is one event rather than six, following the
    /// resource blocks.
    Cooldowns(CooldownSet),
    /// A change in the decoded quickslot. Carries the whole state, because a
    /// swap moves the identity and the cooldown in the same sample and four
    /// events for one swap would be four log entries for one thing happening.
    Quickslot(QuickslotState),
    /// A change in the complete read-only native ESO binding snapshot.
    Bindings(NativeBindingSet),
    /// A change in authoritative player life state. Unknown covers unavailable
    /// and invalid evidence and therefore keeps every synthesis path closed.
    Life(LifeState),
    /// A change in the authoritative world lifecycle. Unknown covers startup,
    /// unavailable, invalid, and lost evidence.
    World(WorldState),
    /// A change in the bounded player roll-dodge state. Unknown and Active gate
    /// generated weave work.
    RollDodge(RollDodgeState),
    /// A change in bounded travel state. Unknown and Pending gate all synthesis.
    Travel(TravelState),
}

/// One capture. Route the events in order, including the delayed Alive event
/// on recovery, before using the final readings to refresh unchanged facts.
#[derive(Debug, PartialEq, Eq)]
pub struct PixelSampleReport {
    /// Existing ordered change notifications, heartbeats and one-time edges.
    pub events: Vec<PixelBusEvent>,
    /// Absent without a coherent heartbeat, even during the signal-loss grace period.
    pub readings: Option<PixelReadings>,
}

/// Current decodes, independent of the reader's retained change-detection state.
/// Unavailable and unknown fields cannot renew previous evidence. A fishing
/// reading describes B1 only. It never substitutes for an ordered fishing edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelReadings {
    /// Heartbeat-bearing sample number since the last reader reset.
    pub sample_generation: u64,
    /// Capture time supplied by the reader worker.
    pub observed_at_ms: u64,
    /// Current bindings, with per-action availability.
    pub native_bindings: NativeBindingSet,
    /// Current player life state.
    pub life: LifeState,
    /// Current world activation state.
    pub world: WorldState,
    /// Current roll-dodge state.
    pub roll_dodge: RollDodgeState,
    /// Current travel state.
    pub travel: TravelState,
    /// An unreadable menu is distinct from observed gameplay.
    pub menu: Option<MenuSurface>,
    /// Fishing signal in this capture.
    pub fishing: FishingSignal,
    /// Validated server latency in milliseconds.
    pub latency: Option<u16>,
    /// Only the current B3 reading, even when the reader remembers an older bar.
    pub weapon: Option<WeaponBarSignal>,
    /// Current player combat state.
    pub combat: CombatSignal,
    /// On-foot, mounted, sprinting or unknown.
    pub movement: MovementSignal,
    /// Current skill and ultimate cooldowns.
    pub cooldowns: CooldownSet,
    /// Current quickslot classification and associated facts.
    pub quickslot: QuickslotState,
    /// Health, stamina and magicka with separate availability.
    pub resources: ResourceSet,
    /// Exact stored Ultimate and slotted costs where available.
    pub ultimate: UltimateTelemetry,
}

/// The raw samples taken from one strip read, one field per block.
///
/// `None` means the surface could not be sampled at that point, which is distinct
/// from a sample that was taken but does not decode. The derived [`Default`] is
/// what makes this extensible: a construction using `..Default::default()` keeps
/// compiling when a later feature adds a block, so adding one costs a field
/// rather than a rewrite of every call site. Named fields also make it impossible
/// to transpose two blocks, which the previous four positional arguments of the
/// same type allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlockSamples {
    /// B0, the status block.
    pub status: Option<Rgb>,
    /// B1, the fishing block.
    pub fishing: Option<Rgb>,
    /// B2, the latency block.
    pub latency: Option<Rgb>,
    /// B3, the weapon-bar block.
    pub weapon: Option<Rgb>,
    /// B4, the combat block.
    pub combat: Option<Rgb>,
    /// B5, the menu-state block.
    pub menu: Option<Rgb>,
    /// B6, the health block.
    pub health: Option<Rgb>,
    /// B7, the stamina block.
    pub stamina: Option<Rgb>,
    /// B8, the magicka block.
    pub magicka: Option<Rgb>,
    /// B9, the movement block.
    pub movement: Option<Rgb>,
    /// B10, the skill 1 cooldown block.
    pub cooldown_skill_1: Option<Rgb>,
    /// B11, the skill 2 cooldown block.
    pub cooldown_skill_2: Option<Rgb>,
    /// B12, the skill 3 cooldown block.
    pub cooldown_skill_3: Option<Rgb>,
    /// B13, the skill 4 cooldown block.
    pub cooldown_skill_4: Option<Rgb>,
    /// B14, the skill 5 cooldown block.
    pub cooldown_skill_5: Option<Rgb>,
    /// B15, the ultimate cooldown block.
    pub cooldown_ultimate: Option<Rgb>,
    /// B16, the quickslot cooldown block.
    pub quickslot_status: Option<Rgb>,
    /// B17, the quickslot item identity's high byte.
    pub quickslot_id_hi: Option<Rgb>,
    /// B18, the quickslot item identity's middle byte.
    pub quickslot_id_mid: Option<Rgb>,
    /// B19, the quickslot item identity's low byte.
    pub quickslot_id_lo: Option<Rgb>,
    /// B20, the explicit quickslot classification.
    pub quickslot_state: Option<Rgb>,
    /// B21, the player life-state block.
    pub life: Option<Rgb>,
    /// B22, the player world-state block.
    pub world: Option<Rgb>,
    /// B23, the player roll-dodge block.
    pub roll_dodge: Option<Rgb>,
    /// B24, the bounded travel-state block.
    pub travel: Option<Rgb>,
    /// B25, exact stored Ultimate.
    pub ultimate_current: Option<Rgb>,
    /// B26, exact current Ultimate maximum.
    pub ultimate_max: Option<Rgb>,
    /// B27, exact front-bar Ultimate cost.
    pub ultimate_front_cost: Option<Rgb>,
    /// B28, exact back-bar Ultimate cost.
    pub ultimate_back_cost: Option<Rgb>,
    /// B29 through B39, native binding evidence in [`NativeAction`] order.
    pub native_bindings: [Option<Rgb>; NativeAction::COUNT],
}

/// The surface sampling seam: reads one client-area pixel.
pub trait SurfaceSampler {
    /// Captures a fresh frame if the backend needs to. The reader calls this once
    /// before sampling the block points, so a backend that captures a whole strip
    /// (the Windows screen-composited capture) does so once per batch rather than
    /// per point. The default is a no-op (the mock and the X11 backend read points
    /// directly).
    fn prepare(&self, _extent: Size) {}

    /// The color at a client-area point, or `None` when the surface cannot be
    /// sampled.
    fn sample(&self, x: u32, y: u32) -> Option<Rgb>;

    /// The measured display for this sampler's window, or `None` when it cannot
    /// be resolved.
    ///
    /// This is the out-of-band half of the pixel bus: it answers how big the
    /// render surface is without reading a single pixel of it, which is what a
    /// future grid layout needs before it can know where any block is. It shares
    /// this seam rather than getting its own because the boundary is the same
    /// one (here is where the operating system starts) and both backends already
    /// hold exactly the handle it needs.
    ///
    /// The default returns no measurement, so an implementation opts in rather
    /// than being broken by the addition. An implementation that supplies it
    /// MUST return `None` rather than a zero or partial surface, MUST report
    /// physical pixels, and MUST NOT block: it is called once per sampling
    /// iteration on the pixel bus worker thread.
    fn display(&self) -> Option<display::MeasuredDisplay> {
        None
    }
}

/// Extracts one pixel from a captured 32-bit BGRA strip (the byte layout
/// `GetDIBits` fills for a top-down `BI_RGB` bitmap): at offset
/// `(y * width + x) * 4` the bytes are blue, green, red, alpha. Returns `None`
/// when the point is out of range or the buffer is too short. Pure and tested, so
/// the only decodable part of the screen-capture path is covered while the OS
/// calls stay in the thin backend.
pub fn strip_pixel(buffer: &[u8], width: u32, height: u32, x: u32, y: u32) -> Option<Rgb> {
    if x >= width || y >= height {
        return None;
    }
    let offset = ((y as usize) * (width as usize) + (x as usize)) * 4;
    let b = *buffer.get(offset)?;
    let g = *buffer.get(offset + 1)?;
    let r = *buffer.get(offset + 2)?;
    Some(Rgb::new(r, g, b))
}

/// A test sampler that returns crafted colors for specific points.
#[derive(Debug, Default)]
pub struct MockSampler {
    points: HashMap<(u32, u32), Rgb>,
    display: Option<display::MeasuredDisplay>,
    prepared: RefCell<Vec<Size>>,
}

impl MockSampler {
    /// Creates an empty mock sampler (every point returns `None`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the color returned for a point.
    pub fn set(&mut self, x: u32, y: u32, color: Rgb) {
        self.points.insert((x, y), color);
    }

    /// Clears the color for a point (it will return `None`).
    pub fn clear(&mut self, x: u32, y: u32) {
        self.points.remove(&(x, y));
    }

    /// Sets the measurement [`SurfaceSampler::display`] returns, so the display
    /// detection can be exercised with no window and no display hardware.
    pub fn set_display(&mut self, measured: Option<display::MeasuredDisplay>) {
        self.display = measured;
    }

    /// The extents requested since construction or the last clear.
    pub fn prepared_extents(&self) -> Vec<Size> {
        self.prepared.borrow().clone()
    }

    /// Clears recorded prepare requests without changing sampled pixels.
    pub fn clear_prepared_extents(&self) {
        self.prepared.borrow_mut().clear();
    }
}

impl SurfaceSampler for MockSampler {
    fn prepare(&self, extent: Size) {
        self.prepared.borrow_mut().push(extent);
    }

    fn sample(&self, x: u32, y: u32) -> Option<Rgb> {
        self.points.get(&(x, y)).copied()
    }

    fn display(&self) -> Option<display::MeasuredDisplay> {
        self.display
    }
}

/// The number of beacon blocks on the bus: B0 status, B1 fishing, B2 latency,
/// B3 weapon, B4 combat, B5 menu, B6 health, B7 stamina, B8 magicka,
/// B9 movement, B10 to B15 skill cooldowns, B16 quickslot cooldown, B17 to B19
/// the quickslot item identity, B20 its explicit classification, B21 player
/// life state, and B22 world state.
///
/// This is the companion's single statement of the grid length; the drawn extent
/// and the capture region both derive from it. The addon states the same number
/// once, as `local NUM_BLOCKS` in `PixelBeacon.lua`, and `tests/beacon.rs`
/// asserts the two agree by parsing the embedded addon source. Adding a block is
/// a matter of raising this value, adding a sample point, and adding a field to
/// [`BlockSamples`].
///
/// In the version-22 addon, 40 blocks follow three negotiated header cells and
/// wrap according to the published live column count. Frozen negotiated versions
/// retain their historical payload counts.
pub const NUM_BLOCKS: u32 = 40;
/// The default block edge length in physical pixels (the historical value; a
/// fresh or unchanged install behaves exactly as before).
pub const DEFAULT_BLOCK_PX: u32 = 16;
/// The smallest supported block edge length in physical pixels.
pub const MIN_BLOCK_PX: u32 = 2;
/// The largest supported block edge length in physical pixels.
pub const MAX_BLOCK_PX: u32 = 32;

/// Historical column count for the pre-version-14 layout.
///
/// New addons publish their live width in an invariant header. This alias stays
/// public only for compatibility with callers and tests written against the old
/// fixed-grid helpers; runtime negotiated sampling does not use it.
pub const COLUMNS: u32 = 16;

/// The frozen column count used only when a live pre-version-14 addon is
/// identified by its legacy heartbeat at cell zero.
pub const LEGACY_COLUMNS: u32 = COLUMNS;

/// Current negotiated geometry header version. Version 6 identifies B29-B39.
pub const LAYOUT_PROTOCOL_VERSION: u8 = 6;
/// Spaced blue-channel wire code representing current protocol version 6.
pub const LAYOUT_VERSION_CODE: u8 = 0xC0;
/// Frozen blue-channel wire code for negotiated protocol version 1.
pub const LAYOUT_VERSION_ONE_CODE: u8 = 0x20;
/// Payload count of negotiated protocol version 1 (addon versions 14 and 15).
pub const LAYOUT_VERSION_ONE_BLOCKS: u32 = 22;
/// Frozen blue-channel wire code for negotiated protocol version 2.
pub const LAYOUT_VERSION_TWO_CODE: u8 = 0x40;
/// Payload count of negotiated protocol version 2 (addon version 16).
pub const LAYOUT_VERSION_TWO_BLOCKS: u32 = 23;
/// Frozen blue-channel wire code for negotiated protocol version 3.
pub const LAYOUT_VERSION_THREE_CODE: u8 = 0x60;
/// Payload count of negotiated protocol version 3 (addon version 17).
pub const LAYOUT_VERSION_THREE_BLOCKS: u32 = 24;
/// Frozen blue-channel wire code for negotiated protocol version 4.
pub const LAYOUT_VERSION_FOUR_CODE: u8 = 0x80;
/// Payload count of negotiated protocol version 4 (addon version 18 and 19).
pub const LAYOUT_VERSION_FOUR_BLOCKS: u32 = 25;
/// Frozen blue-channel wire code for negotiated protocol version 5.
pub const LAYOUT_VERSION_FIVE_CODE: u8 = 0xA0;
/// Payload count of negotiated protocol version 5 (addon versions 20 and 21).
pub const LAYOUT_VERSION_FIVE_BLOCKS: u32 = 29;
/// Maximum tolerance accepted for geometry metadata.
///
/// This remains below half the 0x20 version-code spacing so a caller's broad
/// payload tolerance cannot turn a future version into version 1.
pub const MAX_LAYOUT_TOLERANCE: u8 = 0x0F;
/// Number of invariant cells preceding negotiated payload cells.
pub const LAYOUT_HEADER_BLOCKS: u32 = 3;
/// Smallest count that keeps the complete header on row zero.
pub const MIN_LAYOUT_COLUMNS: u32 = LAYOUT_HEADER_BLOCKS;
/// Largest count carried by the two-byte column payload.
pub const MAX_LAYOUT_COLUMNS: u32 = u16::MAX as u32;
/// H0 magic red byte.
pub const LAYOUT_MAGIC_R: u8 = 0x45;
/// H0 magic green byte.
pub const LAYOUT_MAGIC_G: u8 = 0x53;
/// H1 marker for the high column byte.
pub const LAYOUT_HIGH_MARKER: u8 = 0x64;
/// H2 marker for the low column byte.
pub const LAYOUT_LOW_MARKER: u8 = 0x9C;

/// Which geometry contract positioned the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    /// Addon version 13 or earlier: no header, payload offset zero, 16 columns.
    Legacy,
    /// Header-backed geometry with the decoded protocol version.
    Negotiated { version: u8 },
}

/// One validated payload geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusLayout {
    /// Legacy or negotiated protocol generation.
    pub mode: LayoutMode,
    /// Complete cells per row, including negotiated header cells.
    pub columns: u32,
    /// Number of invariant cells before payload B0.
    pub payload_offset: u32,
}

impl BusLayout {
    /// Frozen layout for a positively identified old addon.
    pub const fn legacy() -> Self {
        Self {
            mode: LayoutMode::Legacy,
            columns: LEGACY_COLUMNS,
            payload_offset: 0,
        }
    }

    /// Constructs a current-version negotiated layout after numeric validation.
    pub fn negotiated(columns: u32) -> Result<Self, LayoutFailure> {
        Self::negotiated_version(columns, LAYOUT_PROTOCOL_VERSION)
    }

    fn negotiated_version(columns: u32, version: u8) -> Result<Self, LayoutFailure> {
        if !(MIN_LAYOUT_COLUMNS..=MAX_LAYOUT_COLUMNS).contains(&columns) {
            return Err(LayoutFailure::ColumnsOutOfRange { observed: columns });
        }
        Ok(Self {
            mode: LayoutMode::Negotiated { version },
            columns,
            payload_offset: LAYOUT_HEADER_BLOCKS,
        })
    }

    /// Payload cells physically defined by this protocol generation.
    pub const fn payload_blocks(self) -> u32 {
        match self.mode {
            LayoutMode::Negotiated { version: 1 } => LAYOUT_VERSION_ONE_BLOCKS,
            LayoutMode::Negotiated { version: 2 } => LAYOUT_VERSION_TWO_BLOCKS,
            LayoutMode::Negotiated { version: 3 } => LAYOUT_VERSION_THREE_BLOCKS,
            LayoutMode::Negotiated { version: 4 } => LAYOUT_VERSION_FOUR_BLOCKS,
            LayoutMode::Negotiated { version: 5 } => LAYOUT_VERSION_FIVE_BLOCKS,
            LayoutMode::Legacy => LAYOUT_VERSION_ONE_BLOCKS,
            LayoutMode::Negotiated { .. } => NUM_BLOCKS,
        }
    }

    /// Whether this geometry generation positively identifies B22.
    pub const fn supports_world_state(self) -> bool {
        matches!(self.mode, LayoutMode::Negotiated { version } if version >= 2)
    }

    /// Whether this geometry generation positively identifies B23.
    pub const fn supports_roll_dodge(self) -> bool {
        matches!(self.mode, LayoutMode::Negotiated { version } if version >= 3)
    }

    /// Whether this geometry generation positively identifies B24.
    pub const fn supports_travel(self) -> bool {
        matches!(self.mode, LayoutMode::Negotiated { version } if version >= 4)
    }

    /// Whether this geometry generation positively identifies B25 through B28.
    pub const fn supports_ultimate(self) -> bool {
        matches!(self.mode, LayoutMode::Negotiated { version } if version >= 5)
    }

    /// Whether this geometry generation positively identifies B29 through B39.
    pub const fn supports_native_bindings(self) -> bool {
        matches!(self.mode, LayoutMode::Negotiated { version } if version >= 6)
    }

    /// Total occupied cells, including the negotiated header when present.
    pub const fn total_cells(self) -> u32 {
        self.payload_offset + self.payload_blocks()
    }

    /// Rows occupied by the complete header and payload.
    pub const fn rows(self) -> u32 {
        grid_rows(self.total_cells(), self.columns)
    }

    /// Occupied physical-pixel extent.
    pub fn extent(self, block_px: u32) -> Size {
        grid_extent(block_px, self.total_cells(), self.columns)
    }

    /// Center of any logical cell under this layout.
    pub fn cell_point(self, block_px: u32, cell: u32) -> (u32, u32) {
        cell_center(block_px, cell, self.columns)
    }

    /// Center of payload signal B`index`.
    pub fn payload_point(self, block_px: u32, index: u32) -> (u32, u32) {
        self.cell_point(block_px, self.payload_offset + index)
    }
}

/// Why no payload geometry is currently authoritative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutFailure {
    /// Neither a negotiated header nor a legacy heartbeat is present.
    Missing,
    /// Reader configuration supplied a zero-sized physical block.
    InvalidBlockSize,
    /// H0 resembles the header but does not contain both magic bytes.
    CorruptMagic,
    /// H0 carries a protocol-version wire code this reader does not implement.
    UnsupportedVersion { observed: u8 },
    /// H1 is absent or fails its marker or complement.
    CorruptHighByte,
    /// H2 is absent or fails its marker or complement.
    CorruptLowByte,
    /// The decoded count cannot keep the invariant header on row zero.
    ColumnsOutOfRange { observed: u32 },
    /// The announced row width exceeds the measured physical capacity.
    ExceedsSurface { columns: u32, capacity: u32 },
    /// The occupied grid height exceeds the measured physical surface.
    ExtentExceedsSurface { extent: Size, surface: Size },
}

/// Live geometry observation shared with diagnostics and the settings UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutState {
    /// No sample has been attempted since startup or reset.
    #[default]
    Unknown,
    /// Payload positions and capture extent are authoritative.
    Ready(BusLayout),
    /// Payload decoding is suppressed for a bounded reason.
    Unavailable(LayoutFailure),
}

/// Raw invariant header samples H0 through H2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LayoutHeaderSamples {
    pub h0: Option<Rgb>,
    pub h1: Option<Rgb>,
    pub h2: Option<Rgb>,
}

impl From<[Rgb; 3]> for LayoutHeaderSamples {
    fn from(colors: [Rgb; 3]) -> Self {
        Self {
            h0: Some(colors[0]),
            h1: Some(colors[1]),
            h2: Some(colors[2]),
        }
    }
}

/// Builds the exact current-version header colors for contract tests and tooling.
pub fn layout_header_colors(columns: u32) -> Result<[Rgb; 3], LayoutFailure> {
    BusLayout::negotiated(columns)?;
    let high = ((columns >> 8) & 0xFF) as u8;
    let low = (columns & 0xFF) as u8;
    Ok([
        Rgb::new(LAYOUT_MAGIC_R, LAYOUT_MAGIC_G, LAYOUT_VERSION_CODE),
        Rgb::new(high, LAYOUT_HIGH_MARKER, 255 - high),
        Rgb::new(low, LAYOUT_LOW_MARKER, 255 - low),
    ])
}

/// The column and row of block `index` in a grid `columns` wide.
///
/// Takes the authoritative column count as a parameter so negotiated and legacy
/// layouts use the same arithmetic.
///
/// `const` so the grid's shape can be asserted at compile time (see the
/// assertions in `tests/pixelbus.rs`) by calling this function rather than by
/// open-coding its arithmetic, which would let the assertion and the function
/// drift into disagreeing.
pub const fn grid_position(index: u32, columns: u32) -> (u32, u32) {
    (index % columns, index / columns)
}

/// Physical center of logical `cell` in a grid with `columns` cells per row.
pub fn cell_center(block_px: u32, cell: u32, columns: u32) -> (u32, u32) {
    let (col, row) = grid_position(cell, columns);
    (block_px * col + block_px / 2, block_px * row + block_px / 2)
}

/// The number of rows `count` blocks occupy in a grid `columns` wide. An exact
/// multiple does not gain an empty trailing row.
///
/// `const` for the same reason as [`grid_position`].
pub const fn grid_rows(count: u32, columns: u32) -> u32 {
    count.div_ceil(columns)
}

/// The region `count` blocks occupy, in physical pixels.
///
/// The width is the lesser of the block count and the column count, so a grid
/// using a fraction of one row does not claim a full row's width. That keeps the
/// captured region as small as the blocks in use require, which matters because
/// the capture is a screen blit running at up to 10 Hz.
pub fn grid_extent(block_px: u32, count: u32, columns: u32) -> display::Size {
    display::Size::new(
        block_px * count.min(columns),
        block_px * grid_rows(count, columns),
    )
}

/// The sampled center of legacy payload block `index`.
///
/// Negotiated runtime sampling uses [`BusLayout::payload_point`]. This helper is
/// retained for the frozen pre-version-14 contract and its compatibility tests.
pub fn block_center(block_px: u32, index: u32) -> (u32, u32) {
    cell_center(block_px, index, LEGACY_COLUMNS)
}

/// The complete legacy payload extent.
///
/// Negotiated runtime capture uses [`BusLayout::extent`].
pub fn capture_dims(block_px: u32) -> (u32, u32) {
    let extent = grid_extent(block_px, NUM_BLOCKS, COLUMNS);
    (extent.width, extent.height)
}

/// Corrects a block size to the supported set (even, `MIN_BLOCK_PX..=MAX_BLOCK_PX`),
/// recording a non-fatal notice when the value is changed. An odd value rounds
/// down to the next even, a below-range value clamps to the minimum, an
/// above-range value clamps to the maximum. Never panics.
pub fn sanitize_block_px(value: u32, notices: &mut Vec<Notice>) -> u32 {
    // Round an odd value down to the next even so the sampled center stays a
    // whole pixel, then clamp into the supported range.
    let corrected = (value & !1).clamp(MIN_BLOCK_PX, MAX_BLOCK_PX);
    if corrected != value {
        notices.push(Notice {
            kind: NoticeKind::InvalidValue,
            message: format!(
                "pixelbus block_px {value} is not a supported size; using {corrected}"
            ),
        });
    }
    corrected
}

/// Reader configuration. Block size is local configuration; negotiated columns
/// and payload offset come exclusively from a validated addon header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReaderConfig {
    /// Per-channel color match tolerance.
    pub tolerance: u8,
    /// Absence past this after the last heartbeat raises signal loss.
    pub heartbeat_timeout_ms: u64,
    /// The single source of truth for block geometry: the physical-pixel edge
    /// length of each square block. Even, `MIN_BLOCK_PX..=MAX_BLOCK_PX`.
    pub block_px: u32,
    /// Sampling interval while fishing is enabled.
    pub interval_fishing_ms: u64,
    /// Sampling interval otherwise.
    pub interval_idle_ms: u64,
}

/// The complete subset of reader settings that can change while the worker runs.
///
/// Block geometry remains fixed for the process lifetime because the reader and
/// PixelBeacon must agree on the physical square size. The heartbeat timeout is
/// internal rather than user-configurable, so neither value can enter this update
/// path accidentally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveReaderConfig {
    /// Per-channel color match tolerance.
    pub tolerance: u8,
    /// Sampling interval while fishing is enabled.
    pub interval_fishing_ms: u64,
    /// Sampling interval otherwise.
    pub interval_idle_ms: u64,
}

impl From<ReaderConfig> for LiveReaderConfig {
    fn from(config: ReaderConfig) -> Self {
        Self {
            tolerance: config.tolerance,
            interval_fishing_ms: config.interval_fishing_ms,
            interval_idle_ms: config.interval_idle_ms,
        }
    }
}

/// Outcome from waiting for a live reader configuration update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveReaderConfigWait {
    /// One or more complete updates arrived; this is the newest queued value.
    Update(LiveReaderConfig),
    /// The current worker deadline arrived before a configuration update.
    TimedOut,
    /// Every sender was dropped before an update arrived.
    Disconnected,
}

/// Waits for a reader update or the current worker deadline, coalescing a burst
/// of complete messages so the newest immediately available value wins.
pub fn wait_for_live_config(
    receiver: &Receiver<LiveReaderConfig>,
    timeout: Duration,
) -> LiveReaderConfigWait {
    let mut newest = match receiver.recv_timeout(timeout) {
        Ok(config) => config,
        Err(RecvTimeoutError::Timeout) => return LiveReaderConfigWait::TimedOut,
        Err(RecvTimeoutError::Disconnected) => return LiveReaderConfigWait::Disconnected,
    };

    loop {
        match receiver.try_recv() {
            Ok(config) => newest = config,
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => {
                return LiveReaderConfigWait::Update(newest);
            }
        }
    }
}

impl ReaderConfig {
    /// Applies runtime-safe reader fields and reports whether color tolerance
    /// changed. Startup block geometry and the internal heartbeat timeout remain
    /// untouched by construction.
    pub fn apply_live(&mut self, update: LiveReaderConfig) -> bool {
        let tolerance_changed = self.tolerance != update.tolerance;
        self.tolerance = update.tolerance;
        self.interval_fishing_ms = update.interval_fishing_ms;
        self.interval_idle_ms = update.interval_idle_ms;
        tolerance_changed
    }

    /// The legacy status block (B0) sample point.
    pub fn status_point(&self) -> (u32, u32) {
        block_center(self.block_px, 0)
    }
    /// The legacy fishing block (B1) sample point.
    pub fn fishing_point(&self) -> (u32, u32) {
        block_center(self.block_px, 1)
    }
    /// The legacy latency block (B2) sample point.
    pub fn latency_point(&self) -> (u32, u32) {
        block_center(self.block_px, 2)
    }
    /// The legacy weapon-bar block (B3) sample point.
    pub fn weapon_point(&self) -> (u32, u32) {
        block_center(self.block_px, 3)
    }
    /// The legacy combat block (B4) sample point.
    pub fn combat_point(&self) -> (u32, u32) {
        block_center(self.block_px, 4)
    }
    /// The legacy menu block (B5) sample point.
    pub fn menu_point(&self) -> (u32, u32) {
        block_center(self.block_px, 5)
    }
    /// The legacy health block (B6) sample point.
    pub fn health_point(&self) -> (u32, u32) {
        block_center(self.block_px, 6)
    }
    /// The legacy stamina block (B7) sample point.
    pub fn stamina_point(&self) -> (u32, u32) {
        block_center(self.block_px, 7)
    }
    /// The legacy magicka block (B8) sample point.
    pub fn magicka_point(&self) -> (u32, u32) {
        block_center(self.block_px, 8)
    }
    /// The legacy movement block (B9) sample point.
    pub fn movement_point(&self) -> (u32, u32) {
        block_center(self.block_px, 9)
    }
    /// The legacy skill 1 cooldown block (B10) sample point.
    pub fn cooldown_skill_1_point(&self) -> (u32, u32) {
        block_center(self.block_px, 10)
    }
    /// The legacy skill 2 cooldown block (B11) sample point.
    pub fn cooldown_skill_2_point(&self) -> (u32, u32) {
        block_center(self.block_px, 11)
    }
    /// The legacy skill 3 cooldown block (B12) sample point.
    pub fn cooldown_skill_3_point(&self) -> (u32, u32) {
        block_center(self.block_px, 12)
    }
    /// The legacy skill 4 cooldown block (B13) sample point.
    pub fn cooldown_skill_4_point(&self) -> (u32, u32) {
        block_center(self.block_px, 13)
    }
    /// The legacy skill 5 cooldown block (B14) sample point.
    pub fn cooldown_skill_5_point(&self) -> (u32, u32) {
        block_center(self.block_px, 14)
    }
    /// The legacy ultimate cooldown block (B15) sample point.
    pub fn cooldown_ultimate_point(&self) -> (u32, u32) {
        block_center(self.block_px, 15)
    }
    /// The legacy quickslot cooldown block (B16) sample point.
    ///
    /// The first sample point in the project whose `y` is not `block_px / 2`:
    /// index 16 wraps to row 1. Nothing here says so, which is the point. The
    /// row is [`block_center`]'s business and this is the same one-line
    /// derivation every other point uses.
    pub fn quickslot_status_point(&self) -> (u32, u32) {
        block_center(self.block_px, 16)
    }
    /// The legacy quickslot identity high byte block (B17) sample point.
    pub fn quickslot_id_hi_point(&self) -> (u32, u32) {
        block_center(self.block_px, 17)
    }
    /// The legacy quickslot identity middle byte block (B18) sample point.
    pub fn quickslot_id_mid_point(&self) -> (u32, u32) {
        block_center(self.block_px, 18)
    }
    /// The legacy quickslot identity low byte block (B19) sample point.
    pub fn quickslot_id_lo_point(&self) -> (u32, u32) {
        block_center(self.block_px, 19)
    }
    /// The legacy explicit quickslot classification block (B20) sample point.
    pub fn quickslot_state_point(&self) -> (u32, u32) {
        block_center(self.block_px, 20)
    }
    /// The legacy player life-state block (B21) sample point.
    pub fn life_point(&self) -> (u32, u32) {
        block_center(self.block_px, 21)
    }
    /// The legacy player world-state block (B22) sample point.
    pub fn world_point(&self) -> (u32, u32) {
        block_center(self.block_px, 22)
    }
    /// The legacy-grid player roll-dodge block (B23) sample point.
    pub fn roll_dodge_point(&self) -> (u32, u32) {
        block_center(self.block_px, 23)
    }
    /// The legacy-grid bounded travel-state block (B24) sample point.
    pub fn travel_point(&self) -> (u32, u32) {
        block_center(self.block_px, 24)
    }
}

impl Default for ReaderConfig {
    fn default() -> Self {
        Self {
            tolerance: 2,
            heartbeat_timeout_ms: 2000,
            block_px: DEFAULT_BLOCK_PX,
            interval_fishing_ms: 100,
            interval_idle_ms: 1000,
        }
    }
}

/// Selects the worker poll interval from whether a fishing session is active and
/// whether the application is in a position to intercept input.
///
/// While fishing is active the reader must sample, and the fishing state machine
/// must tick, at the fast cadence so transient cast and bite signals are observed
/// in time and the reel is not delayed.
///
/// The fast cadence also applies whenever the application can intercept, because
/// the menu and roll-dodge gates must be observed before generated input can be
/// admitted. The configured fast interval is capped at one quarter of the addon's
/// 1,500 ms roll watchdog, leaving multiple supported samples inside every Active
/// window. A suspended application intercepts and synthesizes nothing, so the
/// uncapped settings retain their meaning outside that safety-authoritative path.
pub const SAFETY_POLL_MAX_MS: u64 = 375;

pub fn poll_interval(fishing_active: bool, can_intercept: bool, cfg: &ReaderConfig) -> u64 {
    if can_intercept {
        cfg.interval_fishing_ms.min(SAFETY_POLL_MAX_MS)
    } else if fishing_active {
        cfg.interval_fishing_ms
    } else {
        cfg.interval_idle_ms
    }
}

/// The minimum accepted sampling interval, in milliseconds.
const MIN_INTERVAL_MS: u64 = 1;
/// The maximum accepted sampling interval, in milliseconds.
const MAX_INTERVAL_MS: u64 = 60_000;

#[derive(Deserialize, Default)]
struct RawPixelBus {
    #[serde(default)]
    tolerance: Option<u8>,
    #[serde(default)]
    block_px: Option<u32>,
    #[serde(default)]
    interval_fishing_ms: Option<u64>,
    #[serde(default)]
    interval_idle_ms: Option<u64>,
}

/// Loads the user-editable reader configuration (tolerance, block size, and
/// sampling intervals) from the opaque `pixelbus` settings value onto a default
/// [`ReaderConfig`]. The heartbeat timeout is not a user setting and keeps its
/// default. Null or absent yields defaults; an out-of-range interval or an
/// unsupported block size falls back with a notice. An absent `block_px` (an
/// older config) defaults to [`DEFAULT_BLOCK_PX`], so existing installs are
/// unchanged.
pub fn load_reader_config(value: &serde_json::Value, notices: &mut Vec<Notice>) -> ReaderConfig {
    let defaults = ReaderConfig::default();
    if value.is_null() {
        return defaults;
    }
    let raw: RawPixelBus = serde_json::from_value(value.clone()).unwrap_or_default();
    ReaderConfig {
        tolerance: raw.tolerance.unwrap_or(defaults.tolerance),
        block_px: raw
            .block_px
            .map(|v| sanitize_block_px(v, notices))
            .unwrap_or(defaults.block_px),
        interval_fishing_ms: checked_interval(
            raw.interval_fishing_ms,
            defaults.interval_fishing_ms,
            "interval_fishing_ms",
            notices,
        ),
        interval_idle_ms: checked_interval(
            raw.interval_idle_ms,
            defaults.interval_idle_ms,
            "interval_idle_ms",
            notices,
        ),
        ..defaults
    }
}

/// Serializes the user-editable reader configuration to the opaque `pixelbus`
/// settings value.
pub fn store_reader_config(config: &ReaderConfig) -> serde_json::Value {
    serde_json::json!({
        "tolerance": config.tolerance,
        "block_px": config.block_px,
        "interval_fishing_ms": config.interval_fishing_ms,
        "interval_idle_ms": config.interval_idle_ms,
    })
}

fn checked_interval(
    value: Option<u64>,
    default: u64,
    name: &str,
    notices: &mut Vec<Notice>,
) -> u64 {
    match value {
        None => default,
        Some(ms) if (MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&ms) => ms,
        Some(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: format!("pixelbus {name} is out of range; using default {default}"),
            });
            default
        }
    }
}

fn within(a: u8, b: u8, tolerance: u8) -> bool {
    a.abs_diff(b) <= tolerance
}

const BINDING_UNAVAILABLE: u8 = 0x00;
const BINDING_UNBOUND: u8 = 0x01;
const BINDING_CONFLICTING: u8 = 0x02;
const BINDING_UNSUPPORTED: u8 = 0x03;
const BINDING_FIRST_CONTROL: u8 = 0x10;
const BINDING_NIBBLE_STEP: u8 = 17;
const BINDING_MAX_CHANNEL_TOLERANCE: u8 = 7;

const fn native_binding_check(action: NativeAction, code: u8) -> u8 {
    ((action.index() as u8)
        .wrapping_mul(5)
        .wrapping_add(code.wrapping_mul(3))
        .wrapping_add(7))
        & 0x0F
}

/// Builds one exact protocol-6 native binding cell for tests and tooling.
pub fn encode_native_binding_cell(action: NativeAction, state: NativeBindingState) -> Rgb {
    let (code, modifiers) = match state {
        NativeBindingState::Unavailable => (BINDING_UNAVAILABLE, ModifierSet::EMPTY),
        NativeBindingState::Unbound => (BINDING_UNBOUND, ModifierSet::EMPTY),
        NativeBindingState::Conflicting => (BINDING_CONFLICTING, ModifierSet::EMPTY),
        NativeBindingState::Unsupported => (BINDING_UNSUPPORTED, ModifierSet::EMPTY),
        NativeBindingState::Valid(chord) => (chord.primary.wire_code(), chord.modifiers),
    };
    Rgb::new(
        (code >> 4) * BINDING_NIBBLE_STEP,
        (code & 0x0F) * BINDING_NIBBLE_STEP,
        (modifiers.bits() << 4) | native_binding_check(action, code),
    )
}

fn decode_binding_nibble(channel: u8, tolerance: u8) -> Option<u8> {
    let tolerance = tolerance.min(BINDING_MAX_CHANNEL_TOLERANCE);
    let rounded = ((u16::from(channel) + u16::from(BINDING_NIBBLE_STEP / 2))
        / u16::from(BINDING_NIBBLE_STEP)) as u8;
    if rounded <= 0x0F && within(channel, rounded * BINDING_NIBBLE_STEP, tolerance) {
        Some(rounded)
    } else {
        None
    }
}

/// Decodes one action-bound protocol-6 RGB cell, failing closed on any mismatch.
pub fn decode_native_binding_cell(
    action: NativeAction,
    sample: Rgb,
    tolerance: u8,
) -> NativeBindingState {
    let Some(high) = decode_binding_nibble(sample.r, tolerance) else {
        return NativeBindingState::Unavailable;
    };
    let Some(low) = decode_binding_nibble(sample.g, tolerance) else {
        return NativeBindingState::Unavailable;
    };
    let code = (high << 4) | low;
    if sample.b & 0x0F != native_binding_check(action, code) {
        return NativeBindingState::Unavailable;
    }
    let modifier_bits = sample.b >> 4;
    match code {
        BINDING_UNAVAILABLE if modifier_bits == 0 => NativeBindingState::Unavailable,
        BINDING_UNBOUND if modifier_bits == 0 => NativeBindingState::Unbound,
        BINDING_CONFLICTING if modifier_bits == 0 => NativeBindingState::Conflicting,
        BINDING_UNSUPPORTED if modifier_bits == 0 => NativeBindingState::Unsupported,
        BINDING_FIRST_CONTROL..=u8::MAX => {
            let Some(primary) = NativeControl::from_wire_code(code) else {
                return NativeBindingState::Unavailable;
            };
            let Some(modifiers) = ModifierSet::from_bits(modifier_bits) else {
                return NativeBindingState::Unavailable;
            };
            NativeBindingState::Valid(NativeChord { primary, modifiers })
        }
        _ => NativeBindingState::Unavailable,
    }
}

/// Decodes the complete fixed-order native binding snapshot independently.
pub fn decode_native_bindings(
    samples: [Option<Rgb>; NativeAction::COUNT],
    tolerance: u8,
) -> NativeBindingSet {
    let mut set = NativeBindingSet::new_unavailable();
    for action in NativeAction::ALL {
        let state = samples[action.index()].map_or(NativeBindingState::Unavailable, |sample| {
            decode_native_binding_cell(action, sample, tolerance)
        });
        set.set(action, state);
    }
    set
}

/// Whether a sample matches the status block magenta within tolerance.
pub fn status_present(sample: Rgb, tolerance: u8) -> bool {
    within(sample.r, 0xFF, tolerance)
        && within(sample.g, 0x00, tolerance)
        && within(sample.b, 0xFF, tolerance)
}

/// Decodes and validates the invariant layout header before any payload point is
/// trusted. A valid legacy heartbeat is the only path that can select the frozen
/// pre-version-14 geometry. Once H0 magic is recognized, every later failure is
/// unavailable and never falls back.
pub fn decode_layout_header(
    samples: LayoutHeaderSamples,
    tolerance: u8,
    block_px: u32,
    surface: Option<Size>,
) -> LayoutState {
    if block_px == 0 {
        return LayoutState::Unavailable(LayoutFailure::InvalidBlockSize);
    }
    let Some(h0) = samples.h0 else {
        return LayoutState::Unavailable(LayoutFailure::Missing);
    };
    let layout_tolerance = tolerance.min(MAX_LAYOUT_TOLERANCE);
    let magic_r = within(h0.r, LAYOUT_MAGIC_R, layout_tolerance);
    let magic_g = within(h0.g, LAYOUT_MAGIC_G, layout_tolerance);
    if !(magic_r && magic_g) {
        if status_present(h0, layout_tolerance) {
            return LayoutState::Ready(BusLayout::legacy());
        }
        return LayoutState::Unavailable(if magic_r || magic_g {
            LayoutFailure::CorruptMagic
        } else {
            LayoutFailure::Missing
        });
    }
    let version = if within(h0.b, LAYOUT_VERSION_CODE, layout_tolerance) {
        LAYOUT_PROTOCOL_VERSION
    } else if within(h0.b, LAYOUT_VERSION_FIVE_CODE, layout_tolerance) {
        5
    } else if within(h0.b, LAYOUT_VERSION_FOUR_CODE, layout_tolerance) {
        4
    } else if within(h0.b, LAYOUT_VERSION_TWO_CODE, layout_tolerance) {
        2
    } else if within(h0.b, LAYOUT_VERSION_THREE_CODE, layout_tolerance) {
        3
    } else if within(h0.b, LAYOUT_VERSION_ONE_CODE, layout_tolerance) {
        1
    } else {
        return LayoutState::Unavailable(LayoutFailure::UnsupportedVersion { observed: h0.b });
    };

    let decode_byte = |sample: Option<Rgb>, marker: u8, failure: LayoutFailure| {
        let sample = sample.ok_or(failure)?;
        let checksum = u16::from(sample.r) + u16::from(sample.b);
        if !within(sample.g, marker, layout_tolerance)
            || checksum.abs_diff(255) > u16::from(layout_tolerance)
        {
            return Err(failure);
        }
        Ok(sample.r)
    };
    let high = match decode_byte(
        samples.h1,
        LAYOUT_HIGH_MARKER,
        LayoutFailure::CorruptHighByte,
    ) {
        Ok(value) => value,
        Err(failure) => return LayoutState::Unavailable(failure),
    };
    let low = match decode_byte(samples.h2, LAYOUT_LOW_MARKER, LayoutFailure::CorruptLowByte) {
        Ok(value) => value,
        Err(failure) => return LayoutState::Unavailable(failure),
    };
    let columns = (u32::from(high) << 8) | u32::from(low);
    let layout = match BusLayout::negotiated_version(columns, version) {
        Ok(layout) => layout,
        Err(failure) => return LayoutState::Unavailable(failure),
    };

    if let Some(surface) = surface {
        let capacity = surface.width / block_px;
        if columns > capacity {
            return LayoutState::Unavailable(LayoutFailure::ExceedsSurface { columns, capacity });
        }
        let extent = layout.extent(block_px);
        if extent.width > surface.width || extent.height > surface.height {
            return LayoutState::Unavailable(LayoutFailure::ExtentExceedsSurface {
                extent,
                surface,
            });
        }
    }
    LayoutState::Ready(layout)
}

/// Decodes the fishing signal from a sample.
pub fn fishing_signal(sample: Rgb, tolerance: u8) -> FishingSignal {
    if within(sample.r, 0x00, tolerance)
        && within(sample.g, 0x80, tolerance)
        && within(sample.b, 0xFF, tolerance)
    {
        FishingSignal::Waiting
    } else if within(sample.r, 0x00, tolerance)
        && within(sample.g, 0xFF, tolerance)
        && within(sample.b, 0x00, tolerance)
    {
        FishingSignal::Bite
    } else {
        FishingSignal::None
    }
}

/// Decodes latency from the latency block, or `None` when the marker or checksum
/// fails validation. The value is the red channel times four.
pub fn decode_latency(sample: Rgb, tolerance: u8) -> Option<u16> {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if within(sample.g, 0xA5, tolerance) && checksum.abs_diff(255) <= u16::from(tolerance) {
        Some(u16::from(sample.r) * 4)
    } else {
        None
    }
}

/// Decodes the weapon-bar block, or `None` when the marker fails validation. The
/// red channel packs the front weapon class in its high nibble and the back class
/// in its low nibble; the blue channel is the active-bar code.
pub fn decode_weapon_bar(sample: Rgb, tolerance: u8) -> Option<WeaponBarSignal> {
    if !within(sample.g, WEAPON_MARKER, tolerance) {
        return None;
    }
    Some(WeaponBarSignal {
        bar: ActiveBar::from_code(sample.b),
        front: WeaponClass::from_code(sample.r >> 4),
        back: WeaponClass::from_code(sample.r & 0x0F),
    })
}

/// Decodes the combat block into its tri-state.
///
/// Validation follows the latency block's marker-and-checksum pattern rather than
/// the weapon block's exact code match: the green marker and the `red + blue`
/// complement are both checked within tolerance, then the red channel selects the
/// state. Any failure yields [`CombatSignal::Unknown`]; there is no nearest match
/// and no default to out of combat, so an addon that draws no combat block (or
/// any unrelated screen content behind that point) can never be read as a state.
pub fn decode_combat(sample: Rgb, tolerance: u8) -> CombatSignal {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, COMBAT_MARKER, tolerance) || checksum.abs_diff(255) > u16::from(tolerance)
    {
        return CombatSignal::Unknown;
    }
    if within(sample.r, COMBAT_IN_RED, tolerance) {
        CombatSignal::InCombat
    } else if within(sample.r, COMBAT_OUT_RED, tolerance) {
        CombatSignal::OutOfCombat
    } else {
        CombatSignal::Unknown
    }
}

/// Decodes the movement block into its tri-state.
///
/// Validation mirrors the combat block exactly: the green marker and the
/// `red + blue` complement are both checked within tolerance, then the red
/// channel selects the state. Any failure yields [`MovementSignal::Unknown`];
/// there is no nearest match and no default to on foot, so an addon older than
/// version 10 (which draws no movement block) and any unrelated screen content
/// behind that point can never be read as a state.
///
/// The on-foot sprint code is actionable. The reserved mounted code and every
/// other unrecognized value remain Unknown rather than inventing a state.
pub fn decode_movement(sample: Rgb, tolerance: u8) -> MovementSignal {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, MOVEMENT_MARKER, tolerance)
        || checksum.abs_diff(255) > u16::from(tolerance)
    {
        return MovementSignal::Unknown;
    }
    if within(sample.r, MOVEMENT_ON_FOOT_RED, tolerance) {
        MovementSignal::OnFoot
    } else if within(sample.r, MOVEMENT_MOUNTED_RED, tolerance) {
        MovementSignal::Mounted
    } else if within(sample.r, MOVEMENT_SPRINT_ON_FOOT_RED, tolerance) {
        MovementSignal::Sprinting
    } else {
        MovementSignal::Unknown
    }
}

/// Decodes B21 into the authoritative player life state.
///
/// Marker, complement checksum, and the discrete payload are all validated.
/// There is no nearest-state fallback: any failure is Unknown and closes the
/// synthesis gate.
pub fn decode_life_state(sample: Rgb, tolerance: u8) -> LifeState {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, LIFE_MARKER, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return LifeState::Unknown;
    }
    let mut matches = [
        (LIFE_ALIVE_RED, LifeState::Alive),
        (
            LIFE_RECOVERING_NO_LOAD_RED,
            LifeState::Recovering(RecoveryPath::NoLoad),
        ),
        (LIFE_DEAD_RED, LifeState::Dead),
        (
            LIFE_RECOVERING_WORLD_RED,
            LifeState::Recovering(RecoveryPath::WorldActivation),
        ),
        (
            LIFE_RECOVERING_GHOST_RED,
            LifeState::Recovering(RecoveryPath::Ghost),
        ),
    ]
    .into_iter()
    .filter(|(code, _)| within(sample.r, *code, tolerance));
    let Some((_, state)) = matches.next() else {
        return LifeState::Unknown;
    };
    if matches.next().is_some() {
        return LifeState::Unknown;
    }
    state
}

/// Decodes B22 into the authoritative world lifecycle state.
///
/// Marker, complement checksum, and the discrete payload are all validated.
/// Unknown is both a valid startup wire value and the fallback for any failure.
pub fn decode_world_state(sample: Rgb, tolerance: u8) -> WorldState {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, WORLD_MARKER, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return WorldState::Unknown;
    }
    let mut matches = [
        (WORLD_UNKNOWN_RED, WorldState::Unknown),
        (WORLD_TRANSITIONING_RED, WorldState::Transitioning),
        (WORLD_ACTIVE_RED, WorldState::Active),
    ]
    .into_iter()
    .filter(|(code, _)| within(sample.r, *code, tolerance));
    let Some((_, state)) = matches.next() else {
        return WorldState::Unknown;
    };
    if matches.next().is_some() {
        return WorldState::Unknown;
    }
    state
}

/// Decodes B23 into the bounded player roll-dodge state.
///
/// Marker, complement checksum, and a uniquely matching discrete payload are
/// required. Every failure is Unknown and therefore closes generated weave work.
pub fn decode_roll_dodge(sample: Rgb, tolerance: u8) -> RollDodgeState {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, ROLL_DODGE_MARKER, tolerance)
        || checksum.abs_diff(255) > u16::from(tolerance)
    {
        return RollDodgeState::Unknown;
    }
    let mut matches = [
        (ROLL_DODGE_UNKNOWN_RED, RollDodgeState::Unknown),
        (ROLL_DODGE_INACTIVE_RED, RollDodgeState::Inactive),
        (ROLL_DODGE_ACTIVE_RED, RollDodgeState::Active),
    ]
    .into_iter()
    .filter(|(code, _)| within(sample.r, *code, tolerance));
    let Some((_, state)) = matches.next() else {
        return RollDodgeState::Unknown;
    };
    if matches.next().is_some() {
        return RollDodgeState::Unknown;
    }
    state
}

/// Decodes B24 into bounded travel state. Every failure is fail-safe Unknown.
pub fn decode_travel_state(sample: Rgb, tolerance: u8) -> TravelState {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, TRAVEL_MARKER, tolerance) || checksum.abs_diff(255) > u16::from(tolerance)
    {
        return TravelState::Unknown;
    }
    let mut matches = [
        (TRAVEL_UNKNOWN_RED, TravelState::Unknown),
        (TRAVEL_INACTIVE_RED, TravelState::Inactive),
        (TRAVEL_PENDING_RED, TravelState::Pending),
    ]
    .into_iter()
    .filter(|(code, _)| within(sample.r, *code, tolerance));
    let Some((_, state)) = matches.next() else {
        return TravelState::Unknown;
    };
    if matches.next().is_some() {
        return TravelState::Unknown;
    }
    state
}

/// Decodes the menu block into its surface.
///
/// Validation mirrors the combat block: the green marker and the `red + blue`
/// complement checksum are both checked within tolerance, then the red channel
/// selects the surface code. Any failure yields `None`; a valid wire code zero
/// yields `Some(MenuSurface::None)`.
pub fn decode_menu(sample: Rgb, tolerance: u8) -> Option<MenuSurface> {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, MENU_MARKER, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return None;
    }
    // Codes are spaced MENU_CODE_STEP apart, so the nearest code is found by
    // rounding and then confirming the sample really is within tolerance of it
    // rather than sitting between two codes.
    let step = u16::from(MENU_CODE_STEP);
    let code = (u16::from(sample.r) + step / 2) / step;
    let Ok(code) = u8::try_from(code) else {
        return None;
    };
    if code > MENU_CODE_MAX {
        return None;
    }
    let expected = code.saturating_mul(MENU_CODE_STEP);
    if !within(sample.r, expected, tolerance) {
        return None;
    }
    MenuSurface::from_code(code)
}

/// Decodes one resource block against its marker.
///
/// Validation follows the latency and combat blocks: the marker and the
/// `red + blue` complement checksum are both checked within tolerance, then the
/// red channel carries the percentage directly rather than indexing a colour
/// table. That choice is what bounds the error: a capture that shifts the payload
/// by one reads as one percent off, where a lookup table would land on whichever
/// entry happened to be nearest in colour space and could be wrong by any amount.
///
/// Payloads slightly above `RESOURCE_MAX_PERCENT`, within tolerance, clamp to it
/// rather than being rejected. A full resource is the ordinary out-of-combat
/// state, so rejecting it on any upward drift would make the most common value the
/// least stable reading on the strip.
pub fn decode_resource(sample: Rgb, marker: u8, tolerance: u8) -> ResourceLevel {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, marker, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return ResourceLevel::Unknown;
    }
    if sample.r > RESOURCE_MAX_PERCENT.saturating_add(tolerance) {
        return ResourceLevel::Unknown;
    }
    ResourceLevel::Percent(sample.r.min(RESOURCE_MAX_PERCENT))
}

/// Decodes all three resource blocks. Each is independent: a sample that fails
/// validation yields [`ResourceLevel::Unknown`] for that resource only.
pub fn decode_resources(
    health: Option<Rgb>,
    stamina: Option<Rgb>,
    magicka: Option<Rgb>,
    tolerance: u8,
) -> ResourceSet {
    ResourceSet {
        health: health.map_or(ResourceLevel::Unknown, |c| {
            decode_resource(c, HEALTH_MARKER, tolerance)
        }),
        stamina: stamina.map_or(ResourceLevel::Unknown, |c| {
            decode_resource(c, STAMINA_MARKER, tolerance)
        }),
        magicka: magicka.map_or(ResourceLevel::Unknown, |c| {
            decode_resource(c, MAGICKA_MARKER, tolerance)
        }),
    }
}

/// Decodes one exact 9-bit Ultimate value from a field-specific marker pair.
pub fn decode_ultimate(
    sample: Rgb,
    low_marker: u8,
    high_marker: u8,
    tolerance: u8,
) -> UltimateValue {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if checksum.abs_diff(255) > u16::from(tolerance) {
        return UltimateValue::Unknown;
    }
    let high = match (
        within(sample.g, low_marker, tolerance),
        within(sample.g, high_marker, tolerance),
    ) {
        (true, false) => 0u16,
        (false, true) => 1u16,
        _ => return UltimateValue::Unknown,
    };
    let value = (high << 8) | u16::from(sample.r);
    if value == ULTIMATE_UNAVAILABLE {
        UltimateValue::Unknown
    } else {
        UltimateValue::Points(value)
    }
}

fn decode_ultimate_telemetry(
    current: Option<Rgb>,
    maximum: Option<Rgb>,
    front_cost: Option<Rgb>,
    back_cost: Option<Rgb>,
    tolerance: u8,
) -> UltimateTelemetry {
    let decode = |sample: Option<Rgb>, low: u8, high: u8| {
        sample.map_or(UltimateValue::Unknown, |sample| {
            decode_ultimate(sample, low, high, tolerance)
        })
    };
    UltimateTelemetry {
        current: decode(
            current,
            ULTIMATE_CURRENT_LOW_MARKER,
            ULTIMATE_CURRENT_HIGH_MARKER,
        ),
        maximum: decode(maximum, ULTIMATE_MAX_LOW_MARKER, ULTIMATE_MAX_HIGH_MARKER),
        front_cost: decode(
            front_cost,
            ULTIMATE_FRONT_LOW_MARKER,
            ULTIMATE_FRONT_HIGH_MARKER,
        ),
        back_cost: decode(
            back_cost,
            ULTIMATE_BACK_LOW_MARKER,
            ULTIMATE_BACK_HIGH_MARKER,
        ),
    }
}

/// Decodes one cooldown block against its marker.
///
/// Validation follows [`decode_resource`]: the marker and the `red + blue`
/// complement are checked within tolerance, then the red channel is read as a
/// step count. Any failure yields [`SlotCooldown::Unknown`]; there is no nearest
/// match and no default to ready, so an addon older than version 11 (which draws
/// no cooldown blocks) and any unrelated screen content behind those points can
/// never be read as a cooldown.
///
/// The step count saturates at `COOLDOWN_MAX_STEPS` rather than wrapping, so a
/// cooldown longer than the encodable range reads as "at least this long" instead
/// of as a small number.
pub fn decode_cooldown(sample: Rgb, marker: u8, tolerance: u8) -> SlotCooldown {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, marker, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return SlotCooldown::Unknown;
    }
    match sample.r {
        COOLDOWN_UNAVAILABLE => SlotCooldown::Unknown,
        0 => SlotCooldown::Ready,
        steps => {
            SlotCooldown::RemainingMs(u16::from(steps.min(COOLDOWN_MAX_STEPS)) * COOLDOWN_STEP_MS)
        }
    }
}

/// Names the slots whose cooldown changed between two sets, for the log entry.
///
/// One entry per changed sample naming only what moved, rather than all six every
/// time. Six slots change constantly during combat, so an entry that always
/// listed all of them would bury the change it exists to make visible, and an
/// entry that said only "cooldowns changed" would be useless for confirming the
/// signal in the field.
fn changed_cooldown_slots(previous: CooldownSet, current: CooldownSet) -> String {
    let mut names = Vec::new();
    for (name, before, after) in [
        ("skill1", previous.skill_1, current.skill_1),
        ("skill2", previous.skill_2, current.skill_2),
        ("skill3", previous.skill_3, current.skill_3),
        ("skill4", previous.skill_4, current.skill_4),
        ("skill5", previous.skill_5, current.skill_5),
        ("ultimate", previous.ultimate, current.ultimate),
    ] {
        if before != after {
            names.push(name);
        }
    }
    names.join(",")
}

/// Decodes the six cooldown blocks into one set, each against its own marker.
#[allow(clippy::too_many_arguments)]
pub fn decode_cooldowns(
    skill_1: Option<Rgb>,
    skill_2: Option<Rgb>,
    skill_3: Option<Rgb>,
    skill_4: Option<Rgb>,
    skill_5: Option<Rgb>,
    ultimate: Option<Rgb>,
    tolerance: u8,
) -> CooldownSet {
    let decode = |sample: Option<Rgb>, marker: u8| {
        sample.map_or(SlotCooldown::Unknown, |c| {
            decode_cooldown(c, marker, tolerance)
        })
    };
    CooldownSet {
        skill_1: decode(skill_1, COOLDOWN_SKILL1_MARKER),
        skill_2: decode(skill_2, COOLDOWN_SKILL2_MARKER),
        skill_3: decode(skill_3, COOLDOWN_SKILL3_MARKER),
        skill_4: decode(skill_4, COOLDOWN_SKILL4_MARKER),
        skill_5: decode(skill_5, COOLDOWN_SKILL5_MARKER),
        ultimate: decode(ultimate, COOLDOWN_ULTIMATE_MARKER),
    }
}

/// Decodes one identity byte block: the byte in red, its mark in green, the
/// complement in blue.
///
/// Unlike every other numeric payload on the bus this one has no reserved value,
/// because all 256 byte values are legal identity bytes. Validity therefore rests
/// entirely on the mark and the complement, which is why each of the three blocks
/// carries its own distinct mark rather than sharing one: without that, an
/// off-by-one in the geometry would read the middle byte as the high byte and
/// every check would pass.
fn decode_id_byte(sample: Rgb, marker: u8, tolerance: u8) -> Option<u8> {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, marker, tolerance) || checksum.abs_diff(255) > u16::from(tolerance) {
        return None;
    }
    Some(sample.r)
}

fn decode_quickslot_classification(sample: Rgb, tolerance: u8) -> Option<QuickslotClassification> {
    let checksum = u16::from(sample.r) + u16::from(sample.b);
    if !within(sample.g, QUICKSLOT_STATE_MARKER, tolerance)
        || checksum.abs_diff(255) > u16::from(tolerance)
    {
        return None;
    }
    let codes = [
        (
            QUICKSLOT_UNAVAILABLE_API,
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::UnsupportedApi),
        ),
        (
            QUICKSLOT_INVALID_SELECTION,
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::InvalidSelection),
        ),
        (
            QUICKSLOT_INCONSISTENT,
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::InconsistentFacts),
        ),
        (QUICKSLOT_EMPTY, QuickslotClassification::Empty),
        (
            QUICKSLOT_NON_POTION_ITEM,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::Item),
        ),
        (
            QUICKSLOT_NON_POTION_COLLECTIBLE,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::Collectible),
        ),
        (
            QUICKSLOT_NON_POTION_QUEST_ITEM,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::QuestItem),
        ),
        (
            QUICKSLOT_NON_POTION_EMOTE,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::Emote),
        ),
        (
            QUICKSLOT_NON_POTION_QUICK_CHAT,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::QuickChat),
        ),
        (
            QUICKSLOT_NON_POTION_OTHER,
            QuickslotClassification::NonPotion(QuickslotNonPotionKind::Other),
        ),
        (
            QUICKSLOT_POTION_DEPLETED,
            QuickslotClassification::Potion(QuickslotPotionAvailability::Depleted),
        ),
        (
            QUICKSLOT_POTION_BLOCKED,
            QuickslotClassification::Potion(QuickslotPotionAvailability::Blocked),
        ),
        (
            QUICKSLOT_POTION_USABLE,
            QuickslotClassification::Potion(QuickslotPotionAvailability::Usable),
        ),
    ];
    let mut matches = codes
        .into_iter()
        .filter(|(code, _)| within(sample.r, *code, tolerance));
    let (_, classification) = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(classification)
}

/// Decodes the five quickslot blocks into one state.
///
/// The cooldown reuses [`decode_cooldown`] against the quickslot mark, so the
/// quantization, the saturation rule, and the ready case are shared with the
/// skill cooldown blocks by construction rather than reimplemented beside them.
///
/// The identity is reported only when there is a potion to identify **and** all
/// three of its blocks decoded. A partial read yields no identity rather than a
/// number assembled from the bytes that happened to survive: two thirds of an
/// identity is a different item, not an approximate one. Classification,
/// cooldown, and identity otherwise degrade independently.
pub fn decode_quickslot(
    status: Option<Rgb>,
    id_hi: Option<Rgb>,
    id_mid: Option<Rgb>,
    id_lo: Option<Rgb>,
    state: Option<Rgb>,
    tolerance: u8,
) -> QuickslotState {
    let cooldown = status.map_or(SlotCooldown::Unknown, |c| {
        decode_cooldown(c, QUICKSLOT_MARKER, tolerance)
    });
    let classification = match state {
        Some(sample) => decode_quickslot_classification(sample, tolerance).unwrap_or(
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::CorruptProtocol),
        ),
        None if status
            .and_then(|sample| decode_id_byte(sample, QUICKSLOT_MARKER, tolerance))
            .is_some() =>
        {
            QuickslotClassification::Unavailable(QuickslotUnavailableReason::LegacyProtocol)
        }
        None => QuickslotClassification::Unavailable(QuickslotUnavailableReason::NoSignal),
    };
    if !matches!(classification, QuickslotClassification::Potion(_)) {
        return QuickslotState {
            classification,
            cooldown,
            item_id: None,
        };
    }
    let byte =
        |sample: Option<Rgb>, marker: u8| sample.and_then(|c| decode_id_byte(c, marker, tolerance));
    let item_id = match (
        byte(id_hi, QUICKSLOT_ID_HI_MARKER),
        byte(id_mid, QUICKSLOT_ID_MID_MARKER),
        byte(id_lo, QUICKSLOT_ID_LO_MARKER),
    ) {
        (Some(hi), Some(mid), Some(lo)) => {
            Some((u32::from(hi) << 16) | (u32::from(mid) << 8) | u32::from(lo))
        }
        _ => None,
    };
    QuickslotState {
        classification,
        cooldown,
        item_id,
    }
}

/// The pixel bus reader state machine.
pub struct PixelBusReader {
    config: ReaderConfig,
    layout: LayoutState,
    last_heartbeat_ms: Option<u64>,
    signal_lost: bool,
    fishing: FishingSignal,
    weapon: Option<WeaponBarSignal>,
    combat: CombatSignal,
    menu: Option<MenuSurface>,
    resources: ResourceSet,
    ultimate: UltimateTelemetry,
    movement: MovementSignal,
    cooldowns: CooldownSet,
    quickslot: QuickslotState,
    native_bindings: NativeBindingSet,
    life: LifeState,
    world: WorldState,
    roll_dodge: RollDodgeState,
    travel: TravelState,
    sample_generation: u64,
    death_episode_observed: bool,
    fishing_config_generation: u64,
    had_heartbeat: bool,
}

/// Applies one worker update boundary to both cadence selection and pixel
/// decoding, returning fail-closed events when tolerance changed.
pub fn apply_live_reader_update(
    poll_config: &mut ReaderConfig,
    reader: &mut PixelBusReader,
    update: LiveReaderConfig,
) -> Option<[PixelBusEvent; 7]> {
    poll_config.apply_live(update);
    reader.apply_live_config(update)
}

impl PixelBusReader {
    /// Creates a reader with the given configuration.
    pub fn new(config: ReaderConfig) -> Self {
        Self {
            config,
            layout: LayoutState::Unknown,
            last_heartbeat_ms: None,
            signal_lost: false,
            fishing: FishingSignal::None,
            weapon: None,
            combat: CombatSignal::Unknown,
            menu: None,
            resources: ResourceSet::new_unknown(),
            ultimate: UltimateTelemetry::new_unknown(),
            movement: MovementSignal::Unknown,
            cooldowns: CooldownSet::new_unknown(),
            quickslot: QuickslotState::new_unknown(),
            native_bindings: NativeBindingSet::new_unavailable(),
            life: LifeState::Unknown,
            world: WorldState::Unknown,
            roll_dodge: RollDodgeState::Unknown,
            travel: TravelState::Unknown,
            sample_generation: 0,
            death_episode_observed: false,
            fishing_config_generation: 0,
            had_heartbeat: false,
        }
    }

    /// The effective configuration used by the running reader.
    pub fn config(&self) -> ReaderConfig {
        self.config
    }

    /// Applies the runtime-safe reader subset. A color-tolerance boundary clears
    /// every cached observation that can authorize generated input and returns the
    /// fail-closed events the worker must route before taking a fresh sample.
    /// Interval-only and identical updates preserve all observations.
    pub fn apply_live_config(&mut self, update: LiveReaderConfig) -> Option<[PixelBusEvent; 7]> {
        if !self.config.apply_live(update) {
            return None;
        }

        self.menu = None;
        self.life = LifeState::Unknown;
        self.world = WorldState::Unknown;
        self.roll_dodge = RollDodgeState::Unknown;
        self.travel = TravelState::Unknown;
        self.fishing = FishingSignal::None;
        self.native_bindings = NativeBindingSet::new_unavailable();
        Some([
            PixelBusEvent::MenuGate(None),
            PixelBusEvent::Life(LifeState::Unknown),
            PixelBusEvent::World(WorldState::Unknown),
            PixelBusEvent::RollDodge(RollDodgeState::Unknown),
            PixelBusEvent::Travel(TravelState::Unknown),
            PixelBusEvent::FishingStopped,
            PixelBusEvent::Bindings(NativeBindingSet::new_unavailable()),
        ])
    }

    /// Whether the signal is currently lost.
    pub fn signal_lost(&self) -> bool {
        self.signal_lost
    }

    /// The most recently validated layout or bounded unavailable reason.
    pub fn layout(&self) -> LayoutState {
        self.layout
    }

    /// Monotonic count of coherent heartbeat-bearing payload captures.
    pub fn sample_generation(&self) -> u64 {
        self.sample_generation
    }

    /// The most recent coherent native ESO binding snapshot.
    pub fn native_bindings(&self) -> NativeBindingSet {
        self.native_bindings
    }

    /// Clears all history so a restarted game republishes even unchanged values.
    pub fn reset(&mut self) {
        let config = self.config;
        *self = Self::new(config);
    }

    /// Invalidates cached world and travel evidence before input resumes.
    ///
    /// The returned fail-closed events synchronize every controller immediately.
    /// The next valid sample then republishes both values even when their encoded
    /// states are unchanged from the observations made before suspension.
    pub fn invalidate_safety_observations(&mut self) -> [PixelBusEvent; 2] {
        self.world = WorldState::Unknown;
        self.travel = TravelState::Unknown;
        [
            PixelBusEvent::World(WorldState::Unknown),
            PixelBusEvent::Travel(TravelState::Unknown),
        ]
    }

    /// Clears the cached Fishing detector signal after its controller changes
    /// configuration. The next valid sample republishes the current cast state,
    /// even when the B1 value itself did not change.
    pub fn invalidate_fishing_observation(&mut self) -> Option<PixelBusEvent> {
        if self.fishing == FishingSignal::None {
            return None;
        }
        self.fishing = FishingSignal::None;
        Some(PixelBusEvent::FishingStopped)
    }

    /// Applies the controller's current Fishing configuration generation once.
    /// A changed generation discards detector history so an explicit re-enable
    /// can be confirmed even when the in-game B1 value is unchanged.
    pub fn synchronize_fishing_config_generation(
        &mut self,
        generation: u64,
    ) -> Option<PixelBusEvent> {
        if generation == self.fishing_config_generation {
            return None;
        }
        self.fishing_config_generation = generation;
        self.invalidate_fishing_observation()
    }

    /// Clears every payload-derived observation exactly once. This is used both
    /// after heartbeat timeout and immediately when recognized layout metadata
    /// becomes invalid, because stale action-driving values are unsafe when the
    /// reader no longer has authoritative payload positions.
    fn lose_signal(&mut self) -> Vec<PixelBusEvent> {
        if self.signal_lost {
            return Vec::new();
        }
        self.signal_lost = true;
        self.had_heartbeat = false;
        self.fishing = FishingSignal::None;
        if self.weapon.is_some() {
            tracing::debug!(
                target: "eso_weave::pixelbus",
                "weapon bar cleared (signal lost)"
            );
        }
        self.weapon = None;

        let mut events = vec![PixelBusEvent::SignalLost];
        if self.combat != CombatSignal::Unknown {
            self.combat = CombatSignal::Unknown;
            events.push(PixelBusEvent::Combat(CombatSignal::Unknown));
        }
        if self.menu.is_some() {
            self.menu = None;
            events.push(PixelBusEvent::MenuGate(None));
        }
        let cleared_resources = ResourceSet::new_unknown();
        if self.resources != cleared_resources {
            self.resources = cleared_resources;
            events.push(PixelBusEvent::Resources(cleared_resources));
        }
        let cleared_ultimate = UltimateTelemetry::new_unknown();
        if self.ultimate != cleared_ultimate {
            self.ultimate = cleared_ultimate;
            events.push(PixelBusEvent::Ultimate(cleared_ultimate));
        }
        if self.movement != MovementSignal::Unknown {
            self.movement = MovementSignal::Unknown;
            events.push(PixelBusEvent::Movement(MovementSignal::Unknown));
        }
        let cleared_cooldowns = CooldownSet::new_unknown();
        if self.cooldowns != cleared_cooldowns {
            self.cooldowns = cleared_cooldowns;
            events.push(PixelBusEvent::Cooldowns(cleared_cooldowns));
        }
        let cleared_quickslot = QuickslotState::new_unknown();
        if self.quickslot != cleared_quickslot {
            self.quickslot = cleared_quickslot;
            events.push(PixelBusEvent::Quickslot(cleared_quickslot));
        }
        let cleared_bindings = NativeBindingSet::new_unavailable();
        if self.native_bindings != cleared_bindings {
            self.native_bindings = cleared_bindings;
            events.push(PixelBusEvent::Bindings(cleared_bindings));
        }
        if self.life != LifeState::Unknown {
            self.life = LifeState::Unknown;
            events.push(PixelBusEvent::Life(LifeState::Unknown));
        }
        if self.world != WorldState::Unknown {
            self.world = WorldState::Unknown;
            events.push(PixelBusEvent::World(WorldState::Unknown));
        }
        if self.roll_dodge != RollDodgeState::Unknown {
            self.roll_dodge = RollDodgeState::Unknown;
            events.push(PixelBusEvent::RollDodge(RollDodgeState::Unknown));
        }
        if self.travel != TravelState::Unknown {
            self.travel = TravelState::Unknown;
            events.push(PixelBusEvent::Travel(TravelState::Unknown));
        }
        events
    }

    /// Observes one set of block samples at `now_ms` and returns the resulting
    /// events.
    pub fn observe(&mut self, samples: BlockSamples, now_ms: u64) -> Vec<PixelBusEvent> {
        self.observe_report(samples, now_ms).events
    }

    /// Decode one sample and expose valid refreshes even when no value changed.
    pub fn observe_report(&mut self, samples: BlockSamples, now_ms: u64) -> PixelSampleReport {
        let mut events = Vec::new();
        let readings = self.observe_into(samples, now_ms, &mut events);
        PixelSampleReport { events, readings }
    }

    fn observe_into(
        &mut self,
        samples: BlockSamples,
        now_ms: u64,
        events: &mut Vec<PixelBusEvent>,
    ) -> Option<PixelReadings> {
        let BlockSamples {
            status: b0,
            fishing: b1,
            latency: b2,
            weapon: b3,
            combat: b4,
            menu: b5,
            health: b6,
            stamina: b7,
            magicka: b8,
            movement: b9,
            cooldown_skill_1: b10,
            cooldown_skill_2: b11,
            cooldown_skill_3: b12,
            cooldown_skill_4: b13,
            cooldown_skill_5: b14,
            cooldown_ultimate: b15,
            quickslot_status: b16,
            quickslot_id_hi: b17,
            quickslot_id_mid: b18,
            quickslot_id_lo: b19,
            quickslot_state: b20,
            life: b21,
            world: b22,
            roll_dodge: b23,
            travel: b24,
            ultimate_current: b25,
            ultimate_max: b26,
            ultimate_front_cost: b27,
            ultimate_back_cost: b28,
            native_bindings: b29_to_b39,
        } = samples;
        let tolerance = self.config.tolerance;
        let heartbeat = b0.is_some_and(|c| status_present(c, tolerance));

        // Raw per-sample diagnostic (TRACE only, never at the default level). This
        // is the in-game signature the operator reads to tell a present heartbeat
        // apart from no heartbeat at all (the strip is not being read), and, once a
        // heartbeat is present, whether the fishing block ever decodes to Waiting.
        let fishing_decoded = b1.map_or(FishingSignal::None, |c| fishing_signal(c, tolerance));
        let heartbeat_age_ms = self
            .last_heartbeat_ms
            .map(|last| now_ms.saturating_sub(last));
        tracing::trace!(
            target: "eso_weave::pixelbus",
            heartbeat,
            ?fishing_decoded,
            ?heartbeat_age_ms,
            ?b0,
            ?b1,
            ?b2,
            ?b3,
            ?b4,
            ?b5,
            now_ms,
            "pixel bus sample"
        );

        // A clear DEBUG signature on the heartbeat acquire and lose transitions, so
        // the operator can tell at a glance whether B0 (the addon signal) is being
        // read at all, without reading every TRACE sample. This changes no emitted
        // event.
        if heartbeat && !self.had_heartbeat {
            tracing::debug!(
                target: "eso_weave::pixelbus",
                ?b0,
                "pixel bus heartbeat acquired"
            );
        } else if !heartbeat && self.had_heartbeat {
            tracing::debug!(
                target: "eso_weave::pixelbus",
                "pixel bus heartbeat lost"
            );
        }
        self.had_heartbeat = heartbeat;

        if heartbeat {
            self.sample_generation = self.sample_generation.wrapping_add(1);
            self.last_heartbeat_ms = Some(now_ms);
            self.signal_lost = false;
            events.push(PixelBusEvent::Heartbeat);

            let native_bindings = decode_native_bindings(b29_to_b39, tolerance);
            if native_bindings != self.native_bindings {
                self.native_bindings = native_bindings;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    ?native_bindings,
                    "native ESO bindings changed"
                );
                events.push(PixelBusEvent::Bindings(native_bindings));
            }

            // Unsafe life transitions close authorization before any observation
            // from this capture can drive work. A recovered Alive transition is
            // held until the current actionable baseline has been republished.
            let life = b21.map_or(LifeState::Unknown, |c| decode_life_state(c, tolerance));
            let life_changed = life != self.life;
            if matches!(life, LifeState::Dead | LifeState::Recovering(_)) {
                self.death_episode_observed = true;
            }
            let recovered = life_changed && life == LifeState::Alive && self.death_episode_observed;
            if life_changed {
                self.life = life;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    signal = ?life,
                    sample_generation = self.sample_generation,
                    "player life state detected"
                );
                if !recovered {
                    events.push(PixelBusEvent::Life(life));
                }
            }

            // B22 describes whether the rest of this captured payload belongs
            // to a complete active-world baseline. Recovery republishes it even
            // when unchanged so controllers cannot reuse pre-death state.
            let world = b22.map_or(WorldState::Unknown, |c| decode_world_state(c, tolerance));
            if world != self.world || recovered {
                self.world = world;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    signal = ?world,
                    "player world state detected"
                );
                events.push(PixelBusEvent::World(world));
            }

            // B23 is safety-authoritative for generated weaves and therefore
            // precedes any event that could hand work to a synthesis controller.
            let roll_dodge =
                b23.map_or(RollDodgeState::Unknown, |c| decode_roll_dodge(c, tolerance));
            if roll_dodge != self.roll_dodge || recovered {
                self.roll_dodge = roll_dodge;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    signal = ?roll_dodge,
                    "player roll-dodge state detected"
                );
                events.push(PixelBusEvent::RollDodge(roll_dodge));
            }

            // B24 is authoritative for every synthesis path and precedes work.
            let travel = b24.map_or(TravelState::Unknown, |c| decode_travel_state(c, tolerance));
            if travel != self.travel || recovered {
                self.travel = travel;
                tracing::debug!(target: "eso_weave::pixelbus", signal = ?travel, "player travel state detected");
                events.push(PixelBusEvent::Travel(travel));
            }

            // The menu block authorizes generated input and must recover before
            // any Fishing edge from the same captured frame is routed.
            let menu = b5.and_then(|c| decode_menu(c, tolerance));
            if menu != self.menu || recovered {
                self.menu = menu;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    surface = ?menu,
                    gates = menu.is_none_or(MenuSurface::gates),
                    "menu surface changed"
                );
                events.push(PixelBusEvent::MenuGate(menu));
            }

            if fishing_decoded != self.fishing {
                match fishing_decoded {
                    FishingSignal::Waiting => events.push(PixelBusEvent::FishingStarted),
                    FishingSignal::Bite => events.push(PixelBusEvent::BiteDetected),
                    FishingSignal::None => events.push(PixelBusEvent::FishingStopped),
                }
                self.fishing = fishing_decoded;
            }

            let latency = b2.and_then(|c| decode_latency(c, tolerance));
            if let Some(latency) = latency {
                events.push(PixelBusEvent::Latency(latency));
            }

            // The weapon-bar block is optional (older addons omit it). Emit only on
            // a change in the decoded signal, so per-attack redraws never churn.
            //
            // Note the deliberate difference from the combat block below: a weapon
            // sample that does not decode normally leaves the last good value in
            // place, and signal loss clears it. Death recovery is the exception:
            // B3 must be forced current or Unknown before Alive reopens input.
            // Combat state does not hold. See the clarification recorded in
            // specs/031-combat-state-block/spec.md.
            let weapon = b3.and_then(|c| decode_weapon_bar(c, tolerance));
            match weapon {
                Some(signal) if self.weapon != Some(signal) || recovered => {
                    self.weapon = Some(signal);
                    tracing::debug!(
                        target: "eso_weave::pixelbus",
                        ?signal,
                        "weapon bar detected"
                    );
                    events.push(PixelBusEvent::WeaponBar(signal));
                }
                None if recovered => {
                    self.weapon = None;
                    tracing::debug!(
                        target: "eso_weave::pixelbus",
                        "weapon bar cleared (life recovered without valid B3)"
                    );
                    events.push(PixelBusEvent::WeaponBar(WeaponBarSignal::new_unknown()));
                }
                _ => {}
            }

            // The combat block is optional in the same sense, but a sample that
            // does not decode clears the state to Unknown rather than holding it.
            // Holding would let a stale "in combat" survive an addon downgrade or a
            // mid-session reload, which is exactly the false reading the tri-state
            // exists to prevent.
            let combat = b4.map_or(CombatSignal::Unknown, |c| decode_combat(c, tolerance));
            if combat != self.combat {
                self.combat = combat;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    signal = ?combat,
                    "combat state detected"
                );
                events.push(PixelBusEvent::Combat(combat));
            }

            // The movement block follows the combat block byte for byte, including
            // the clear-on-non-decode behaviour: a stale "mounted" surviving an
            // addon downgrade is the same false reading in a different signal.
            let movement = b9.map_or(MovementSignal::Unknown, |c| decode_movement(c, tolerance));
            if movement != self.movement || recovered {
                self.movement = movement;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    signal = ?movement,
                    "movement state detected"
                );
                events.push(PixelBusEvent::Movement(movement));
            }

            // The six cooldown blocks travel as one set, following the resource
            // blocks: a single weave can move most of them within one sample, and
            // six events plus six log lines for one action would bury the signal
            // this block exists to make visible.
            let cooldowns = decode_cooldowns(b10, b11, b12, b13, b14, b15, tolerance);
            if cooldowns != self.cooldowns || recovered {
                let previous = self.cooldowns;
                self.cooldowns = cooldowns;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    changed = %changed_cooldown_slots(previous, cooldowns),
                    "slot cooldowns detected"
                );
                events.push(PixelBusEvent::Cooldowns(cooldowns));
            }

            // The five quickslot blocks travel as one state, following the
            // resource and cooldown blocks. Clearing on a non-decoding sample
            // rather than holding follows the combat block, and matters more
            // here than anywhere before it: the consumer this observable exists
            // for synthesizes a keypress, so a stale "there is a ready potion"
            // surviving an addon downgrade would become a stale action.
            let quickslot = decode_quickslot(b16, b17, b18, b19, b20, tolerance);
            if quickslot != self.quickslot || recovered {
                self.quickslot = quickslot;
                tracing::debug!(
                    target: "eso_weave::pixelbus",
                    cooldown = ?quickslot.cooldown,
                    item_id = ?quickslot.item_id,
                    classification = ?quickslot.classification,
                    is_usable_potion = quickslot.is_usable_potion(),
                    "quickslot state detected"
                );
                events.push(PixelBusEvent::Quickslot(quickslot));
            }

            // Resources clear on a non-decoding sample like the two blocks above.
            // Logged at TRACE, not DEBUG: these change many times a second in
            // combat, and at DEBUG they would push every other line out of the
            // live log, which is the tool used to diagnose everything else.
            let resources = decode_resources(b6, b7, b8, tolerance);
            if resources != self.resources || recovered {
                self.resources = resources;
                tracing::trace!(
                    target: "eso_weave::pixelbus",
                    ?resources,
                    "resources changed"
                );
                events.push(PixelBusEvent::Resources(resources));
            }

            let ultimate = decode_ultimate_telemetry(b25, b26, b27, b28, tolerance);
            if ultimate != self.ultimate {
                self.ultimate = ultimate;
                tracing::trace!(target: "eso_weave::pixelbus", ?ultimate, "ultimate changed");
                events.push(PixelBusEvent::Ultimate(ultimate));
            }

            if recovered {
                events.push(PixelBusEvent::Life(LifeState::Alive));
                self.death_episode_observed = false;
                // A cast edge observed while Life was still closed is deliberately
                // not replayed. Force the next heartbeat to publish current cast
                // evidence as a genuinely post-recovery observation.
                self.fishing = FishingSignal::None;
            }

            return Some(PixelReadings {
                sample_generation: self.sample_generation,
                observed_at_ms: now_ms,
                native_bindings,
                life,
                world,
                roll_dodge,
                travel,
                menu,
                fishing: fishing_decoded,
                latency,
                weapon,
                combat,
                movement,
                cooldowns,
                quickslot,
                resources,
                ultimate,
            });
        }
        if let Some(last) = self.last_heartbeat_ms {
            if !self.signal_lost && now_ms.saturating_sub(last) > self.config.heartbeat_timeout_ms {
                events.extend(self.lose_signal());
            }
        }
        None
    }

    /// Samples every configured block point and observes them (the runtime path).
    pub fn sample_and_observe(
        &mut self,
        sampler: &dyn SurfaceSampler,
        now_ms: u64,
    ) -> Vec<PixelBusEvent> {
        let surface = sampler.display().map(|measured| measured.surface);
        self.sample_and_observe_with_surface(sampler, now_ms, surface)
    }

    /// Runtime variant that reuses a surface measurement already taken by the
    /// display detector, avoiding a second operating-system query per tick.
    pub fn sample_and_observe_with_surface(
        &mut self,
        sampler: &dyn SurfaceSampler,
        now_ms: u64,
        surface: Option<Size>,
    ) -> Vec<PixelBusEvent> {
        self.sample_report_with_surface(sampler, now_ms, surface)
            .events
    }

    /// Sample the negotiated layout once and report both ordered events and
    /// readings from the same payload. A layout change precedes its payload.
    pub fn sample_report_with_surface(
        &mut self,
        sampler: &dyn SurfaceSampler,
        now_ms: u64,
        surface: Option<Size>,
    ) -> PixelSampleReport {
        let block_px = self.config.block_px;
        let header_extent = grid_extent(block_px, LAYOUT_HEADER_BLOCKS, LAYOUT_HEADER_BLOCKS);
        let desired = match self.layout {
            LayoutState::Ready(layout) => layout.extent(block_px),
            LayoutState::Unknown | LayoutState::Unavailable(_) => header_extent,
        };
        let prepared = surface.map_or(desired, |surface| {
            Size::new(
                desired.width.min(surface.width),
                desired.height.min(surface.height),
            )
        });
        sampler.prepare(prepared);

        let header_point = |cell| cell_center(block_px, cell, LAYOUT_HEADER_BLOCKS);
        let (h0x, h0y) = header_point(0);
        let (h1x, h1y) = header_point(1);
        let (h2x, h2y) = header_point(2);
        let layout_state = decode_layout_header(
            LayoutHeaderSamples {
                h0: sampler.sample(h0x, h0y),
                h1: sampler.sample(h1x, h1y),
                h2: sampler.sample(h2x, h2y),
            },
            self.config.tolerance,
            block_px,
            surface,
        );

        let mut events = Vec::new();
        if layout_state != self.layout {
            self.layout = layout_state;
            tracing::info!(
                target: "eso_weave::pixelbus",
                state = ?layout_state,
                block_px,
                "pixel bus layout changed"
            );
            events.push(PixelBusEvent::Layout(layout_state));
        }

        let LayoutState::Ready(layout) = layout_state else {
            // Missing pixels retain the ordinary heartbeat grace period for
            // transient loading and compositor loss. Recognized invalid geometry
            // is different: payload positions are known to be untrustworthy, so
            // action-driving state is cleared in this same batch.
            if !matches!(
                layout_state,
                LayoutState::Unavailable(LayoutFailure::Missing)
            ) {
                events.extend(self.lose_signal());
            }
            let readings = self.observe_into(BlockSamples::default(), now_ms, &mut events);
            return PixelSampleReport { events, readings };
        };
        let required = layout.extent(block_px);
        if required.width > prepared.width || required.height > prepared.height {
            sampler.prepare(required);
        }

        let point = |index| layout.payload_point(block_px, index);
        let sample = |index| {
            let (x, y) = point(index);
            sampler.sample(x, y)
        };
        let samples = BlockSamples {
            status: sample(0),
            fishing: sample(1),
            latency: sample(2),
            weapon: sample(3),
            combat: sample(4),
            menu: sample(5),
            health: sample(6),
            stamina: sample(7),
            magicka: sample(8),
            movement: sample(9),
            cooldown_skill_1: sample(10),
            cooldown_skill_2: sample(11),
            cooldown_skill_3: sample(12),
            cooldown_skill_4: sample(13),
            cooldown_skill_5: sample(14),
            cooldown_ultimate: sample(15),
            quickslot_status: sample(16),
            quickslot_id_hi: sample(17),
            quickslot_id_mid: sample(18),
            quickslot_id_lo: sample(19),
            quickslot_state: sample(20),
            life: sample(21),
            world: if layout.supports_world_state() {
                sample(22)
            } else {
                None
            },
            roll_dodge: if layout.supports_roll_dodge() {
                sample(23)
            } else {
                None
            },
            travel: if layout.supports_travel() {
                sample(24)
            } else {
                None
            },
            ultimate_current: if layout.supports_ultimate() {
                sample(25)
            } else {
                None
            },
            ultimate_max: if layout.supports_ultimate() {
                sample(26)
            } else {
                None
            },
            ultimate_front_cost: if layout.supports_ultimate() {
                sample(27)
            } else {
                None
            },
            ultimate_back_cost: if layout.supports_ultimate() {
                sample(28)
            } else {
                None
            },
            native_bindings: if layout.supports_native_bindings() {
                std::array::from_fn(|index| sample(29 + index as u32))
            } else {
                [None; NativeAction::COUNT]
            },
        };
        let readings = self.observe_into(samples, now_ms, &mut events);
        PixelSampleReport { events, readings }
    }
}
