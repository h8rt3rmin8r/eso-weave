//! Weave Engine: maps handed-off actions to skill slots and runs their weave
//! sequences under a global cooldown, through a testable sink seam.
//!
//! The correctness-critical logic is the pure [`sequence::sequence_for`] builder
//! and the cooldown gate in [`WeaveEngine::handle`], both testable with
//! [`MockSink`] and a virtual clock. [`RealSink`] and real waiting are thin.

pub mod sequence;
pub mod types;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::config::{Notice, NoticeKind, Settings};
use crate::input::{
    Action, AuthorizationEpoch, CombatChordPlan, CombatRequirement, InputBackend, InputEngine, Key,
    MouseButton, NativeControl, NativeModifier, Transition, WeaveGates,
};
use crate::pixelbus::{
    ActiveBar, CombatSignal, CooldownSet, LayoutState, LifeState, MenuSurface, MovementSignal,
    QuickslotState, ResourceSet, RollDodgeState, TravelState, UltimateTelemetry, WeaponBarSignal,
    WeaponClass, WorldState,
};

pub use sequence::{effective_delay, sequence_for, sequence_for_adapted};
pub use types::{
    InputOp, LatencyConfig, SkillSlot, SlotOverrides, TimingConfig, WeaveStep, WeaveType,
    MAX_LATENCY_BONUS_MS,
};

/// The maximum accepted timing value, in milliseconds (a generous upper bound).
const MAX_TIMING_MS: u32 = 60_000;

/// The seven skill slots plus the per-bar timing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeaveConfig {
    /// The seven skill slots (index 1 through 7).
    pub slots: [SkillSlot; 7],
    /// The front (primary) bar timing profile.
    pub timing: TimingConfig,
    /// The back (backup) bar timing profile.
    pub timing_back: TimingConfig,
    /// When true, each bar's heavy-attack delay follows the detected weapon class.
    pub auto_timing: bool,
}

impl Default for WeaveConfig {
    fn default() -> Self {
        let slot = |index: u8, active: bool| SkillSlot {
            index,
            weave_type: WeaveType::LightAttack,
            active,
            overrides: SlotOverrides::default(),
        };
        WeaveConfig {
            slots: [
                slot(1, true),
                slot(2, true),
                slot(3, true),
                slot(4, true),
                slot(5, true),
                slot(6, false),
                slot(7, false),
            ],
            timing: TimingConfig::default(),
            timing_back: TimingConfig::default(),
            auto_timing: false,
        }
    }
}

/// The default heavy-attack delay (ms) for a weapon class, or `None` to keep the
/// profile's own value. These are community estimates (see the master
/// specification R1 appendix) pending in-game validation; one-hand-and-shield is a
/// flagged estimate not yet measured.
pub fn heavy_preset(class: WeaponClass) -> Option<u32> {
    match class {
        WeaponClass::DualWield => Some(640),
        WeaponClass::TwoHanded => Some(1050),
        WeaponClass::SwordAndShield => Some(900),
        WeaponClass::Bow => Some(1380),
        WeaponClass::DestructionStaff => Some(1180),
        WeaponClass::RestorationStaff => Some(1360),
        WeaponClass::Unknown => None,
    }
}

/// The effective timing for the active bar: the back profile when the back bar is
/// active, otherwise the front profile (which also covers an unknown bar). When
/// auto timing is on and the class is known, the bar's heavy-attack delay is
/// replaced with the weapon-class preset.
pub fn effective_timing(
    front: &TimingConfig,
    back: &TimingConfig,
    auto_timing: bool,
    active_bar: ActiveBar,
    front_class: WeaponClass,
    back_class: WeaponClass,
) -> TimingConfig {
    let (base, class) = match active_bar {
        ActiveBar::Back => (back, back_class),
        ActiveBar::Front | ActiveBar::Unknown => (front, front_class),
    };
    let mut timing = *base;
    if auto_timing {
        if let Some(d_heavy) = heavy_preset(class) {
            timing.d_heavy = d_heavy;
        }
    }
    timing
}

/// The execution seam: synthesized operations, waits, and a monotonic clock.
pub trait WeaveSink {
    /// Starts one handed-off sequence. Production sinks use this boundary to
    /// reset cancellation only after the worker has re-validated its gates.
    fn begin_sequence(&mut self) {}
    /// Performs one synthesized operation.
    fn emit(&mut self, op: InputOp);
    /// Waits the given number of milliseconds.
    fn wait(&mut self, ms: u32);
    /// Returns a monotonic millisecond timestamp.
    fn now_ms(&self) -> u64;
    /// Whether this sequence successfully emitted at least one generated down
    /// event. Cooldown accounting begins only after this admission boundary.
    fn sequence_emitted(&self) -> bool;
}

/// A test sink: records each operation and wait as an ordered [`WeaveStep`] log
/// and advances a virtual clock on `wait`.
#[derive(Debug, Default)]
pub struct MockSink {
    /// The ordered log of emitted operations and waits.
    pub log: Vec<WeaveStep>,
    clock_ms: u64,
    sequence_emitted: bool,
}

impl MockSink {
    /// Creates an empty mock sink with the clock at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the virtual clock to a specific millisecond value.
    pub fn set_now(&mut self, ms: u64) {
        self.clock_ms = ms;
    }

    /// Clears the recorded log without changing the clock.
    pub fn clear_log(&mut self) {
        self.log.clear();
    }
}

impl WeaveSink for MockSink {
    fn begin_sequence(&mut self) {
        self.sequence_emitted = false;
    }

    fn emit(&mut self, op: InputOp) {
        if matches!(
            op,
            InputOp::Chord(_, Transition::Down)
                | InputOp::Key(_, Transition::Down)
                | InputOp::Mouse(_, Transition::Down)
        ) {
            self.sequence_emitted = true;
        }
        self.log.push(WeaveStep::Emit(op));
    }

    fn wait(&mut self, ms: u32) {
        self.log.push(WeaveStep::Wait(ms));
        self.clock_ms += u64::from(ms);
    }

    fn now_ms(&self) -> u64 {
        self.clock_ms
    }

    fn sequence_emitted(&self) -> bool {
        self.sequence_emitted
    }
}

/// A real sink: drives Input Engine synthesis and sleeps the worker thread.
pub struct RealSink<B: InputBackend> {
    backend: B,
    origin: Instant,
    gates: WeaveGates,
    admitted_epoch: Option<AuthorizationEpoch>,
    active_epoch: AuthorizationEpoch,
    sequence_cancelled: bool,
    sequence_emitted: bool,
    pressed_modifiers: Vec<NativeModifier>,
    pressed_primaries: Vec<NativeControl>,
    pressed_keys: Vec<Key>,
    pressed_mouse: Vec<MouseButton>,
}

impl<B: InputBackend> RealSink<B> {
    /// Creates a real sink over the given input backend.
    pub fn new(backend: B, gates: WeaveGates) -> Self {
        let admitted_epoch = gates.current_epoch();
        Self {
            backend,
            origin: Instant::now(),
            gates,
            admitted_epoch: None,
            active_epoch: admitted_epoch,
            sequence_cancelled: false,
            sequence_emitted: false,
            pressed_modifiers: Vec::new(),
            pressed_primaries: Vec::new(),
            pressed_keys: Vec::new(),
            pressed_mouse: Vec::new(),
        }
    }

    /// Associates the next sequence with the request's admission generation.
    pub fn set_admitted_epoch(&mut self, epoch: AuthorizationEpoch) {
        self.admitted_epoch = Some(epoch);
    }

    fn cleanup_modifiers(&mut self) {
        let mut position = self.pressed_modifiers.len();
        while position > 0 {
            position -= 1;
            let modifier = self.pressed_modifiers[position];
            if self.gates.physical_modifiers().contains(modifier.flag()) {
                continue;
            }
            if let Err(error) = self.backend.synthesize_modifier(modifier, Transition::Up) {
                tracing::warn!(target: "eso_weave::weave", "modifier cleanup failed: {error}");
            } else {
                self.pressed_modifiers.remove(position);
            }
        }
    }

    fn cleanup_primaries(&mut self) {
        let mut position = self.pressed_primaries.len();
        while position > 0 {
            position -= 1;
            let primary = self.pressed_primaries[position];
            if let Err(error) = self.backend.synthesize_native(primary, Transition::Up) {
                tracing::warn!(target: "eso_weave::weave", "primary cleanup failed: {error}");
            } else {
                self.pressed_primaries.remove(position);
            }
        }
        let mut position = self.pressed_mouse.len();
        while position > 0 {
            position -= 1;
            let button = self.pressed_mouse[position];
            if self
                .backend
                .synthesize_mouse(button, Transition::Up)
                .is_ok()
            {
                self.pressed_mouse.remove(position);
            }
        }
        let mut position = self.pressed_keys.len();
        while position > 0 {
            position -= 1;
            let key = self.pressed_keys[position];
            if self.backend.synthesize(key, Transition::Up).is_ok() {
                self.pressed_keys.remove(position);
            }
        }
        self.cleanup_modifiers();
    }

    fn cancel(&mut self) {
        self.sequence_cancelled = true;
        self.cleanup_primaries();
    }
}

impl<B: InputBackend> WeaveSink for RealSink<B> {
    fn begin_sequence(&mut self) {
        self.cleanup_primaries();
        self.active_epoch = self
            .admitted_epoch
            .take()
            .unwrap_or_else(|| self.gates.current_epoch());
        self.sequence_cancelled = !self.gates.admits(self.active_epoch);
        self.sequence_emitted = false;
    }

    fn emit(&mut self, op: InputOp) {
        if !self.gates.admits(self.active_epoch) {
            self.cancel();
        }
        if let InputOp::Key(key, transition) = op {
            if transition == Transition::Down && self.sequence_cancelled {
                return;
            }
            if transition == Transition::Up && !self.pressed_keys.contains(&key) {
                return;
            }
            if self.backend.synthesize(key, transition).is_ok() {
                match transition {
                    Transition::Down => {
                        self.pressed_keys.push(key);
                        self.sequence_emitted = true;
                    }
                    Transition::Up => {
                        if let Some(position) = self
                            .pressed_keys
                            .iter()
                            .rposition(|pressed| *pressed == key)
                        {
                            self.pressed_keys.remove(position);
                        }
                    }
                }
            }
            return;
        }
        if let InputOp::Mouse(button, transition) = op {
            if transition == Transition::Down && self.sequence_cancelled {
                return;
            }
            if transition == Transition::Up && !self.pressed_mouse.contains(&button) {
                return;
            }
            if self.backend.synthesize_mouse(button, transition).is_ok() {
                match transition {
                    Transition::Down => {
                        self.pressed_mouse.push(button);
                        self.sequence_emitted = true;
                    }
                    Transition::Up => {
                        if let Some(position) = self
                            .pressed_mouse
                            .iter()
                            .rposition(|pressed| *pressed == button)
                        {
                            self.pressed_mouse.remove(position);
                        }
                    }
                }
            }
            return;
        }
        let InputOp::Chord(chord, transition) = op else {
            unreachable!()
        };
        match transition {
            Transition::Down => {
                if self.sequence_cancelled {
                    return;
                }
                self.cleanup_modifiers();
                if !self.pressed_modifiers.is_empty() {
                    self.cancel();
                    return;
                }
                let physical = self.gates.physical_modifiers();
                if !physical.is_subset_of(chord.modifiers) {
                    self.cancel();
                    return;
                }
                for modifier in NativeModifier::ORDERED {
                    if chord.modifiers.contains(modifier.flag())
                        && !physical.contains(modifier.flag())
                    {
                        if !self.gates.admits(self.active_epoch) {
                            self.cancel();
                            return;
                        }
                        match self.backend.synthesize_modifier(modifier, Transition::Down) {
                            Ok(()) => self.pressed_modifiers.push(modifier),
                            Err(error) => {
                                tracing::warn!(target: "eso_weave::weave", "modifier synthesis failed: {error}");
                                self.cleanup_modifiers();
                                self.cancel();
                                return;
                            }
                        }
                    }
                }
                // Generating a modifier crosses the platform boundary. A gate
                // may have closed since admission, even if it has reopened.
                if !self.gates.admits(self.active_epoch) {
                    self.cancel();
                    return;
                }
                let result = self
                    .backend
                    .synthesize_native(chord.primary, Transition::Down);
                if result.is_ok() {
                    if !chord.primary.is_momentary() {
                        self.pressed_primaries.push(chord.primary);
                    }
                    self.sequence_emitted = true;
                }
                self.cleanup_modifiers();
                if let Err(error) = result {
                    tracing::warn!(target: "eso_weave::weave", "primary synthesis failed: {error}");
                    self.cancel();
                }
            }
            Transition::Up => {
                let Some(position) = self
                    .pressed_primaries
                    .iter()
                    .rposition(|primary| *primary == chord.primary)
                else {
                    return;
                };
                if let Err(error) = self
                    .backend
                    .synthesize_native(chord.primary, Transition::Up)
                {
                    tracing::warn!(target: "eso_weave::weave", "primary release failed: {error}");
                } else {
                    self.pressed_primaries.remove(position);
                }
            }
        }
    }

    fn wait(&mut self, ms: u32) {
        let deadline = Instant::now() + Duration::from_millis(u64::from(ms));
        while !self.sequence_cancelled {
            if !self.gates.admits(self.active_epoch) {
                self.cancel();
                break;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }

    fn now_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }

    fn sequence_emitted(&self) -> bool {
        self.sequence_emitted
    }
}

impl<B: InputBackend> Drop for RealSink<B> {
    fn drop(&mut self) {
        self.cleanup_primaries();
    }
}

/// The weave engine: maps actions to slots and runs sequences under cooldown.
pub struct WeaveEngine {
    config: WeaveConfig,
    last_weave_ms: Option<u64>,
    latency: LatencyConfig,
    current_latency: Option<u16>,
    active_bar: ActiveBar,
    front_class: WeaponClass,
    back_class: WeaponClass,
    combat: CombatSignal,
    movement: MovementSignal,
    life: LifeState,
    roll_dodge: RollDodgeState,
    world: WorldState,
    travel: TravelState,
    cooldowns: CooldownSet,
    quickslot: QuickslotState,
    menu: MenuSurface,
    resources: ResourceSet,
    ultimate: UltimateTelemetry,
    layout: LayoutState,
}

impl WeaveEngine {
    /// Creates an engine with the given configuration. Latency adaptation is off
    /// and no current latency or weapon-bar state is known until set.
    pub fn new(config: WeaveConfig) -> Self {
        Self {
            config,
            last_weave_ms: None,
            latency: LatencyConfig::default(),
            current_latency: None,
            active_bar: ActiveBar::Unknown,
            front_class: WeaponClass::Unknown,
            back_class: WeaponClass::Unknown,
            combat: CombatSignal::Unknown,
            movement: MovementSignal::Unknown,
            life: LifeState::Unknown,
            roll_dodge: RollDodgeState::Unknown,
            world: WorldState::Unknown,
            travel: TravelState::Unknown,
            cooldowns: CooldownSet::new_unknown(),
            quickslot: QuickslotState::new_unknown(),
            menu: MenuSurface::None,
            resources: ResourceSet::new_unknown(),
            ultimate: UltimateTelemetry::new_unknown(),
            layout: LayoutState::Unknown,
        }
    }

    /// Records the decoded combat state.
    ///
    /// Deliberately inert: nothing in this engine reads it, and no timing, input,
    /// or fishing behavior depends on it. It lives here because the engine is
    /// already the shared home for every beacon-derived observable and is already
    /// behind the mutex both the reader thread and the interface thread take.
    /// `tests/weave.rs` asserts the engine behaves identically for all three
    /// values, so wiring combat into a decision has to be a deliberate change that
    /// breaks that test rather than an accident.
    pub fn set_combat(&mut self, combat: CombatSignal) {
        self.combat = combat;
    }

    /// The last decoded combat state.
    pub fn combat(&self) -> CombatSignal {
        self.combat
    }

    /// Records the decoded movement state, for display only.
    ///
    /// Inert for the same reasons and in the same way as [`Self::set_combat`]:
    /// nothing in this engine reads it, and no timing, input, or fishing behavior
    /// depends on it. `tests/weave.rs` asserts the engine behaves identically for
    /// every value, so gating anything on movement has to be a deliberate change
    /// that breaks that test rather than an accident.
    pub fn set_movement(&mut self, movement: MovementSignal) {
        self.movement = movement;
    }

    /// The last decoded movement state.
    pub fn movement(&self) -> MovementSignal {
        self.movement
    }

    /// Records the authoritative player life state used by the worker-side gate.
    pub fn set_life(&mut self, life: LifeState) {
        self.life = life;
    }

    /// The last decoded player life state.
    pub fn life(&self) -> LifeState {
        self.life
    }

    /// Records the bounded roll-dodge state used by the worker-side gate.
    pub fn set_roll_dodge(&mut self, roll_dodge: RollDodgeState) {
        self.roll_dodge = roll_dodge;
    }

    /// The last decoded roll-dodge state.
    pub fn roll_dodge(&self) -> RollDodgeState {
        self.roll_dodge
    }

    /// Records authoritative world lifecycle state.
    pub fn set_world(&mut self, world: WorldState) {
        self.world = world;
    }

    /// The last decoded world lifecycle state.
    pub fn world(&self) -> WorldState {
        self.world
    }

    /// Records bounded travel state.
    pub fn set_travel(&mut self, travel: TravelState) {
        self.travel = travel;
    }

    /// The last decoded bounded travel state.
    pub fn travel(&self) -> TravelState {
        self.travel
    }

    /// Records the decoded slot cooldowns, for display only.
    ///
    /// Inert for the same reasons as [`Self::set_combat`]: nothing in this engine
    /// reads them, and no timing, input, or fishing behavior depends on them.
    /// They are stored here on the expectation that a later feature schedules
    /// against real cooldowns instead of the estimated presets, and wiring that up
    /// has to be a deliberate change that breaks a test rather than an accident.
    pub fn set_cooldowns(&mut self, cooldowns: CooldownSet) {
        self.cooldowns = cooldowns;
    }

    /// The last decoded slot cooldowns.
    pub fn cooldowns(&self) -> CooldownSet {
        self.cooldowns
    }

    /// Records the decoded quickslot state, for display only.
    ///
    /// Inert for the same reasons as [`Self::set_cooldowns`], and more pointedly:
    /// the feature that consumes this one acts by synthesizing a keypress, which
    /// puts it on a constitution NON-NEGOTIABLE surface. Storing the observable
    /// first, with a test asserting the engine behaves identically for every
    /// value of it, means the wiring can only ever be a deliberate change that
    /// breaks that test.
    pub fn set_quickslot(&mut self, quickslot: QuickslotState) {
        self.quickslot = quickslot;
    }

    /// The last decoded quickslot state.
    pub fn quickslot(&self) -> QuickslotState {
        self.quickslot
    }

    /// Records the decoded game UI surface, for display only.
    ///
    /// The gate that actually suppresses input lives on the input engine and the
    /// fishing controller; this copy exists so the interface can show the operator
    /// which surface is responsible when the application stops intercepting.
    /// Nothing in this engine reads it.
    pub fn set_menu(&mut self, menu: MenuSurface) {
        self.menu = menu;
    }

    /// The last decoded game UI surface.
    pub fn menu(&self) -> MenuSurface {
        self.menu
    }

    /// Records the decoded resource levels, for display only.
    ///
    /// Deliberately inert, exactly like the combat state above: nothing in this
    /// engine reads it, and no timing or input behavior depends on it.
    /// `tests/weave_engine.rs` asserts the engine behaves identically across
    /// resource values, so wiring them into a decision has to break that test.
    pub fn set_resources(&mut self, resources: ResourceSet) {
        self.resources = resources;
    }

    /// The last decoded resource levels.
    pub fn resources(&self) -> ResourceSet {
        self.resources
    }

    /// Records exact Ultimate values for display only.
    pub fn set_ultimate(&mut self, ultimate: UltimateTelemetry) {
        self.ultimate = ultimate;
    }

    /// The last decoded exact Ultimate values.
    pub fn ultimate(&self) -> UltimateTelemetry {
        self.ultimate
    }

    /// Records the decoded pixel-bus geometry for diagnostics and display only.
    pub fn set_layout(&mut self, layout: LayoutState) {
        self.layout = layout;
    }

    /// The last decoded pixel-bus geometry.
    pub fn layout(&self) -> LayoutState {
        self.layout
    }

    /// Clears every game-derived observation when the client exits.
    pub fn clear_game_observations(&mut self) {
        self.current_latency = None;
        self.active_bar = ActiveBar::Unknown;
        self.front_class = WeaponClass::Unknown;
        self.back_class = WeaponClass::Unknown;
        self.combat = CombatSignal::Unknown;
        self.movement = MovementSignal::Unknown;
        self.life = LifeState::Unknown;
        self.roll_dodge = RollDodgeState::Unknown;
        self.world = WorldState::Unknown;
        self.travel = TravelState::Unknown;
        self.cooldowns = CooldownSet::new_unknown();
        self.quickslot = QuickslotState::new_unknown();
        self.menu = MenuSurface::None;
        self.resources = ResourceSet::new_unknown();
        self.ultimate = UltimateTelemetry::new_unknown();
        self.layout = LayoutState::Unknown;
    }

    /// Records the decoded weapon-bar state (active bar and each bar's weapon
    /// class), which selects the active timing profile and the auto-timing preset.
    pub fn set_weapon_bar(&mut self, signal: WeaponBarSignal) {
        self.active_bar = signal.bar;
        self.front_class = signal.front;
        self.back_class = signal.back;
    }

    /// The currently active weapon bar.
    pub fn active_bar(&self) -> ActiveBar {
        self.active_bar
    }

    /// The detected weapon classes on the front and back bars.
    pub fn weapon_classes(&self) -> (WeaponClass, WeaponClass) {
        (self.front_class, self.back_class)
    }

    /// The effective timing for the currently active bar (profile plus any
    /// weapon-class preset when auto timing is on).
    pub fn current_timing(&self) -> TimingConfig {
        effective_timing(
            &self.config.timing,
            &self.config.timing_back,
            self.config.auto_timing,
            self.active_bar,
            self.front_class,
            self.back_class,
        )
    }

    /// Sets the current server latency, or clears it (for example on signal loss)
    /// when `None`. While the latency is cleared, the base delays are used
    /// unchanged.
    pub fn set_latency(&mut self, latency: Option<u16>) {
        self.current_latency = latency;
    }

    /// The current latency-adaptation configuration.
    pub fn latency_config(&self) -> &LatencyConfig {
        &self.latency
    }

    /// The current known latency, or `None` when unknown.
    pub fn current_latency(&self) -> Option<u16> {
        self.current_latency
    }

    /// Replaces the latency-adaptation configuration.
    pub fn set_latency_config(&mut self, latency: LatencyConfig) {
        self.latency = latency;
    }

    /// The current configuration.
    pub fn config(&self) -> &WeaveConfig {
        &self.config
    }

    /// Mutable access to the configuration, for editing skill slots and timing
    /// from the GUI.
    pub fn config_mut(&mut self) -> &mut WeaveConfig {
        &mut self.config
    }

    /// The slot bound to an action, if the action is a weave action.
    pub fn slot_for_action(&self, action: Action) -> Option<&SkillSlot> {
        let index = index_for_action(action)?;
        self.config.slots.iter().find(|slot| slot.index == index)
    }

    /// Handles a handed-off action: if it maps to an active slot and the global
    /// cooldown has elapsed, runs the slot's sequence through the sink. A request
    /// inside the cooldown window is dropped without running a sequence.
    pub fn handle<S: WeaveSink>(&mut self, action: Action, plan: CombatChordPlan, sink: &mut S) {
        let Some(slot) = self.slot_for_action(action).copied() else {
            return;
        };
        if !slot.active {
            return;
        }
        // Re-check after handoff. Death can arrive after the hook suppressed and
        // queued a physical key but before this worker executes it.
        if self.life.gates() {
            return;
        }
        if self.roll_dodge.gates() {
            return;
        }
        if self.world.gates() || self.travel.gates() {
            return;
        }

        let now = sink.now_ms();
        let timing = self.current_timing();
        if let Some(last) = self.last_weave_ms {
            if now.saturating_sub(last) < u64::from(timing.global_cooldown) {
                return;
            }
        }
        sink.begin_sequence();

        for step in sequence_for_adapted(&slot, &timing, plan, self.current_latency, &self.latency)
        {
            match step {
                WeaveStep::Emit(op) => sink.emit(op),
                WeaveStep::Wait(ms) => sink.wait(ms),
            }
        }
        if sink.sequence_emitted() {
            self.last_weave_ms = Some(now);
        }
    }

    /// Sets each weave action's activity in the Input Engine from its slot's
    /// active flag, so inactive slots pass their key through (FR-002).
    pub fn apply_activity(&self, engine: &InputEngine) {
        for slot in &self.config.slots {
            if let Some(action) = action_for_index(slot.index) {
                engine.set_action_active(action, slot.active);
                engine.set_combat_requirement(action, requirement_for(slot.weave_type));
            }
        }
    }

    /// Loads the timing and skills sections from settings, returning fallback
    /// notices for invalid values.
    pub fn load(&mut self, settings: &Settings) -> Vec<Notice> {
        let mut notices = Vec::new();
        let (front, back, auto) = load_timing(&settings.timing, &mut notices);
        self.config.timing = front;
        self.config.timing_back = back;
        self.config.auto_timing = auto;
        load_skills(&settings.skills, &mut self.config.slots, &mut notices);
        self.latency = load_latency(&settings.latency, &mut notices);
        notices
    }

    /// Writes the timing and skills sections into settings for persistence.
    pub fn store(&self, settings: &mut Settings) {
        let timing = TimingJson {
            global_cooldown: self.config.timing.global_cooldown,
            d_weave: self.config.timing.d_weave,
            d_heavy: self.config.timing.d_heavy,
            d_bash: self.config.timing.d_bash,
            back_global_cooldown: Some(self.config.timing_back.global_cooldown),
            back_d_weave: Some(self.config.timing_back.d_weave),
            back_d_heavy: Some(self.config.timing_back.d_heavy),
            back_d_bash: Some(self.config.timing_back.d_bash),
            auto_timing: self.config.auto_timing,
        };
        settings.timing = serde_json::to_value(timing).unwrap_or(serde_json::Value::Null);

        let skills: BTreeMap<String, SkillJson> = self
            .config
            .slots
            .iter()
            .map(|slot| {
                (
                    format!("slot{}", slot.index),
                    SkillJson {
                        weave_type: slot.weave_type.as_str().to_string(),
                        active: slot.active,
                        d_weave: slot.overrides.d_weave,
                        d_heavy: slot.overrides.d_heavy,
                        d_bash: slot.overrides.d_bash,
                    },
                )
            })
            .collect();
        settings.skills = serde_json::to_value(skills).unwrap_or(serde_json::Value::Null);

        let latency = LatencyJson {
            enabled: self.latency.enabled,
            k: self.latency.k,
        };
        settings.latency = serde_json::to_value(latency).unwrap_or(serde_json::Value::Null);
    }
}

fn action_for_index(index: u8) -> Option<Action> {
    match index {
        1 => Some(Action::Skill1),
        2 => Some(Action::Skill2),
        3 => Some(Action::Skill3),
        4 => Some(Action::Skill4),
        5 => Some(Action::Skill5),
        6 => Some(Action::Ultimate),
        7 => Some(Action::Synergy),
        _ => None,
    }
}

fn requirement_for(weave_type: WeaveType) -> CombatRequirement {
    match weave_type {
        WeaveType::LightAttack | WeaveType::HeavyAttack => CombatRequirement::LIGHT_OR_HEAVY,
        WeaveType::BashAttack => CombatRequirement::BASH,
        WeaveType::BlockCasting => CombatRequirement::BLOCK_CAST,
    }
}

fn index_for_action(action: Action) -> Option<u8> {
    match action {
        Action::Skill1 => Some(1),
        Action::Skill2 => Some(2),
        Action::Skill3 => Some(3),
        Action::Skill4 => Some(4),
        Action::Skill5 => Some(5),
        Action::Ultimate => Some(6),
        Action::Synergy => Some(7),
        Action::ToggleSuspend | Action::ToggleFishing | Action::ToggleAutoPotion => None,
    }
}

#[derive(Serialize, Deserialize)]
struct TimingJson {
    global_cooldown: u32,
    d_weave: u32,
    d_heavy: u32,
    d_bash: u32,
    // The back-bar profile and auto flag are optional so older configs (front
    // only) still load; when absent the back profile mirrors the front and auto is
    // off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    back_global_cooldown: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    back_d_weave: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    back_d_heavy: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    back_d_bash: Option<u32>,
    #[serde(default)]
    auto_timing: bool,
}

#[derive(Deserialize, Default)]
struct RawTiming {
    global_cooldown: Option<u32>,
    d_weave: Option<u32>,
    d_heavy: Option<u32>,
    d_bash: Option<u32>,
    back_global_cooldown: Option<u32>,
    back_d_weave: Option<u32>,
    back_d_heavy: Option<u32>,
    back_d_bash: Option<u32>,
    #[serde(default)]
    auto_timing: bool,
}

/// The valid inclusive maximum for the latency scale factor `k` (minimum 0.0).
const K_MAX: f64 = 4.0;

fn load_latency(value: &serde_json::Value, notices: &mut Vec<Notice>) -> LatencyConfig {
    if value.is_null() {
        return LatencyConfig::default();
    }
    let raw: RawLatency = serde_json::from_value(value.clone()).unwrap_or_default();
    let defaults = LatencyConfig::default();
    let k = match raw.k {
        None => defaults.k,
        Some(k) if k.is_finite() && (0.0..=K_MAX).contains(&k) => k,
        Some(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: format!(
                    "latency k is not finite or out of range; using default {}",
                    defaults.k
                ),
            });
            defaults.k
        }
    };
    LatencyConfig {
        enabled: raw.enabled.unwrap_or(defaults.enabled),
        k,
    }
}

#[derive(Deserialize, Default)]
struct RawLatency {
    enabled: Option<bool>,
    k: Option<f64>,
}

#[derive(Serialize, Deserialize)]
struct LatencyJson {
    enabled: bool,
    k: f64,
}

#[derive(Serialize, Deserialize)]
struct SkillJson {
    weave_type: String,
    active: bool,
    #[serde(default)]
    d_weave: Option<u32>,
    #[serde(default)]
    d_heavy: Option<u32>,
    #[serde(default)]
    d_bash: Option<u32>,
}

/// Loads the front and back timing profiles and the auto-timing flag. The back
/// profile mirrors the front when its fields are absent (older configs), so the
/// section stays back-compatible.
fn load_timing(
    value: &serde_json::Value,
    notices: &mut Vec<Notice>,
) -> (TimingConfig, TimingConfig, bool) {
    if value.is_null() {
        let d = TimingConfig::default();
        return (d, d, false);
    }
    let raw: RawTiming = serde_json::from_value(value.clone()).unwrap_or_default();
    let defaults = TimingConfig::default();
    let front = TimingConfig {
        global_cooldown: checked(
            raw.global_cooldown,
            defaults.global_cooldown,
            "global_cooldown",
            notices,
        ),
        d_weave: checked(raw.d_weave, defaults.d_weave, "d_weave", notices),
        d_heavy: checked(raw.d_heavy, defaults.d_heavy, "d_heavy", notices),
        d_bash: checked(raw.d_bash, defaults.d_bash, "d_bash", notices),
    };
    let back = TimingConfig {
        global_cooldown: checked(
            raw.back_global_cooldown,
            front.global_cooldown,
            "back_global_cooldown",
            notices,
        ),
        d_weave: checked(raw.back_d_weave, front.d_weave, "back_d_weave", notices),
        d_heavy: checked(raw.back_d_heavy, front.d_heavy, "back_d_heavy", notices),
        d_bash: checked(raw.back_d_bash, front.d_bash, "back_d_bash", notices),
    };
    (front, back, raw.auto_timing)
}

fn checked(value: Option<u32>, default: u32, name: &str, notices: &mut Vec<Notice>) -> u32 {
    match value {
        None => default,
        Some(ms) if ms <= MAX_TIMING_MS => ms,
        Some(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: format!("timing {name} is out of range; using default {default}"),
            });
            default
        }
    }
}

fn load_skills(value: &serde_json::Value, slots: &mut [SkillSlot; 7], notices: &mut Vec<Notice>) {
    if value.is_null() {
        return;
    }
    let raw: BTreeMap<String, SkillJson> = match serde_json::from_value(value.clone()) {
        Ok(raw) => raw,
        Err(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: "skills section is malformed; using defaults".to_string(),
            });
            return;
        }
    };

    for slot in slots.iter_mut() {
        let Some(entry) = raw.get(&format!("slot{}", slot.index)) else {
            continue;
        };
        match WeaveType::parse(&entry.weave_type) {
            Some(weave_type) => slot.weave_type = weave_type,
            None => notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: format!(
                    "slot{} has unknown weave type {}; using default",
                    slot.index, entry.weave_type
                ),
            }),
        }
        slot.active = entry.active;
        slot.overrides = SlotOverrides {
            d_weave: entry.d_weave,
            d_heavy: entry.d_heavy,
            d_bash: entry.d_bash,
        };
    }
}
