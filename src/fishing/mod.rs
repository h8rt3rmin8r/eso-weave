//! Fishing Controller: a pure, event-and-tick-driven fishing state machine.
//!
//! The [`FishingController`] consumes [`DetectorEvent`]s (from a [`BiteDetector`])
//! and clock ticks, driving the Disabled, Armed, Waiting, Reeling, Recast state
//! machine. All delays and timeouts are deadlines evaluated against an injected
//! millisecond clock, so the controller never blocks. The native Interact action
//! is emitted through the [`FishingSink`] seam. On [`DetectorEvent::SignalLost`]
//! the controller disables fishing and cancels any pending interact rather than
//! blind-firing. The controller depends on the input engine and the pixel bus
//! reader, not on the weave engine.

pub mod detector;

pub use detector::{map_event, BiteDetector, PixelBusDetector, StubDetector};

use serde::Deserialize;

use crate::config::{Notice, NoticeKind};
use crate::input::{
    FishingAuthorizationEpoch, FishingGates, InputBackend, Key, LifeGate, NativeAction,
    NativeActionExecutor, Transition, WorldTravelGate,
};
use crate::pixelbus::{LifeState, TravelState, WorldState};

/// The maximum accepted value for a fishing timing parameter, in milliseconds.
const MAX_TIMING_MS: u32 = 60_000;

/// The typed events a [`BiteDetector`] emits (no latency).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectorEvent {
    /// The signal is live (observed; drives no state change on its own).
    Heartbeat,
    /// A cast became active and is waiting.
    FishingStarted,
    /// A bite occurred.
    BiteDetected,
    /// Fishing stopped (the cast ended without an active bite path).
    FishingStopped,
    /// The beacon heartbeat was lost.
    SignalLost,
}

/// The observable controller state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishingState {
    /// Not fishing; emits nothing.
    Disabled,
    /// Cast sent; awaiting FishingStarted until the arm timeout.
    Armed,
    /// Cast active; awaiting a bite.
    Waiting,
    /// Bite seen; awaiting the reel deadline to emit the reel interact.
    Reeling,
    /// Reel emitted; awaiting the recast deadline, then the recast interact, then
    /// FishingStarted.
    Recast,
}

/// Why the controller last returned to Disabled. Recorded when it disables and
/// cleared when a new cast starts, so the UI can explain an idle state instead of
/// reverting silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The player turned fishing off.
    UserStop,
    /// Current self positions confirmed departure from the original spot.
    LeftFishingSpot,
    /// The arm timeout fired without a cast confirmation.
    NoCastDetected,
    /// The beacon signal was lost while a session was active.
    SignalLost,
    /// The ESO client exited while fishing was requested.
    GameInactive,
    /// The ESO client lost keyboard focus while a session was active.
    Unfocused,
    /// ESO Weave was suspended while fishing was requested.
    Suspended,
    /// The player is dead, recovering, or not authoritatively known alive.
    PlayerUnavailable,
    /// The world is loading or has no authoritative active baseline.
    WorldUnavailable,
    /// A cancellable travel attempt is pending or cannot be ruled out.
    TravelPending,
    /// Runtime fishing settings changed while a session was requested or active.
    SettingsChanged,
    /// Native Interact authority could not admit the requested action.
    InteractUnavailable,
}

/// The kind of the controller's single pending deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerKind {
    /// In Armed: disarm to Disabled if it fires.
    ArmTimeout,
    /// In Reeling: emit the reel interact if it fires.
    ReelDue,
    /// In Recast: emit the recast interact if it fires.
    RecastDue,
    /// In Recast after the recast interact: re-cast (return to Armed) if it fires.
    RecastArmTimeout,
}

/// User-configurable fishing preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FishingConfig {
    /// End the request after confirmed departure when self position is available.
    pub stop_on_departure: bool,
    /// Maximum wait for FishingStarted after a cast or recast, in milliseconds.
    pub arm_timeout_ms: u32,
    /// Delay after BiteDetected before the reel interact, in milliseconds.
    pub reel_delay_ms: u32,
    /// Delay after reeling before the recast interact, in milliseconds.
    pub recast_delay_ms: u32,
}

impl Default for FishingConfig {
    fn default() -> Self {
        Self {
            stop_on_departure: false,
            // 8000 ms gives the cast confirmation adequate margin over addon
            // render and interact-registration latency now that the worker polls
            // at the fishing cadence; provisional pending in-game validation.
            arm_timeout_ms: 8000,
            reel_delay_ms: 100,
            recast_delay_ms: 3000,
        }
    }
}

#[derive(Deserialize, Default)]
struct RawFishing {
    #[serde(default)]
    arm_timeout_ms: Option<u32>,
    #[serde(default)]
    reel_delay_ms: Option<u32>,
    #[serde(default)]
    recast_delay_ms: Option<u32>,
}

impl FishingConfig {
    /// Loads the fishing configuration from the opaque `fishing` settings value.
    /// A null value yields defaults; an out-of-range timing falls back to its
    /// default with an [`NoticeKind::InvalidValue`] notice. Legacy gameplay-key
    /// fields are ignored because ESO is the sole binding authority.
    pub fn load(value: &serde_json::Value, notices: &mut Vec<Notice>) -> FishingConfig {
        if value.is_null() {
            return FishingConfig::default();
        }
        let raw: RawFishing = serde_json::from_value(value.clone()).unwrap_or_default();
        let defaults = FishingConfig::default();
        FishingConfig {
            stop_on_departure: match value.get("stop_on_departure") {
                None => false,
                Some(serde_json::Value::Bool(enabled)) => *enabled,
                Some(_) => {
                    notices.push(Notice {
                        kind: NoticeKind::InvalidValue,
                        message: "fishing stop_on_departure must be a boolean, using false".into(),
                    });
                    false
                }
            },
            arm_timeout_ms: checked(
                raw.arm_timeout_ms,
                defaults.arm_timeout_ms,
                "arm_timeout_ms",
                notices,
            ),
            reel_delay_ms: checked(
                raw.reel_delay_ms,
                defaults.reel_delay_ms,
                "reel_delay_ms",
                notices,
            ),
            recast_delay_ms: checked(
                raw.recast_delay_ms,
                defaults.recast_delay_ms,
                "recast_delay_ms",
                notices,
            ),
        }
    }

    /// Serializes the fishing configuration to the opaque `fishing` settings value.
    pub fn store(&self) -> serde_json::Value {
        serde_json::json!({
            "stop_on_departure": self.stop_on_departure,
            "arm_timeout_ms": self.arm_timeout_ms,
            "reel_delay_ms": self.reel_delay_ms,
            "recast_delay_ms": self.recast_delay_ms,
        })
    }
}

fn checked(value: Option<u32>, default: u32, name: &str, notices: &mut Vec<Notice>) -> u32 {
    match value {
        None => default,
        Some(ms) if ms <= MAX_TIMING_MS => ms,
        Some(_) => {
            notices.push(Notice {
                kind: NoticeKind::InvalidValue,
                message: format!("fishing {name} is out of range; using default {default}"),
            });
            default
        }
    }
}

/// The seam through which the controller synthesizes the native Interact chord.
pub trait FishingSink {
    /// Captures authorization for the next scheduled interact.
    fn arm_authorization(&mut self) {}

    /// Synthesizes one complete interact and reports whether it was admitted.
    fn interact(&mut self) -> bool;
}

/// A test sink that records each emitted key transition in order.
#[derive(Debug, Default)]
pub struct MockFishingSink {
    /// The ordered log of emitted key operations.
    pub ops: Vec<(Key, Transition)>,
}

impl MockFishingSink {
    /// Creates an empty mock sink.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the recorded operations.
    pub fn clear(&mut self) {
        self.ops.clear();
    }
}

impl FishingSink for MockFishingSink {
    fn interact(&mut self) -> bool {
        let key = Key::E;
        self.ops.push((key, Transition::Down));
        self.ops.push((key, Transition::Up));
        true
    }
}

/// A real sink that drives the input engine's synthesis. Never panics or blocks.
pub struct RealFishingSink<B: InputBackend> {
    executor: NativeActionExecutor<B>,
    admitted_epoch: Option<FishingAuthorizationEpoch>,
}

impl<B: InputBackend> RealFishingSink<B> {
    /// Creates a real sink over the given input backend.
    pub fn new(backend: B, gates: FishingGates) -> Self {
        Self {
            executor: NativeActionExecutor::new(backend, gates),
            admitted_epoch: None,
        }
    }
}

impl<B: InputBackend> FishingSink for RealFishingSink<B> {
    fn arm_authorization(&mut self) {
        self.admitted_epoch = Some(self.executor.current_epoch());
    }

    fn interact(&mut self) -> bool {
        let epoch = self
            .admitted_epoch
            .take()
            .unwrap_or_else(|| self.executor.current_epoch());
        self.executor.execute(NativeAction::Interact, epoch)
    }
}

/// The fishing controller state machine.
pub struct FishingController {
    config: FishingConfig,
    config_generation: u64,
    // A pause can retire a cast without ending the player's request.
    request_generation: u64,
    confirmation_after_ms: u64,
    requested_enabled: bool,
    state: FishingState,
    deadline: Option<(u64, TimerKind)>,
    // Local operation identity survives menu deferral and never resets on re-enable.
    recast_generation: Option<u64>,
    stop_reason: Option<StopReason>,
    gated: bool,
    suspended: bool,
    suspension_recovery_required: bool,
    game_active: bool,
    focused: bool,
    life: LifeState,
    life_gate: LifeGate,
    world: WorldState,
    travel: TravelState,
    world_travel_gate: Option<WorldTravelGate>,
}

/// How long an interact deferred by the menu gate waits before trying again.
/// Short enough that fishing resumes promptly when the surface closes, and long
/// enough that a gated session is not busy-retrying.
const GATE_DEFER_MS: u64 = 100;

impl FishingController {
    /// Creates a controller in the Disabled state.
    pub fn new(config: FishingConfig) -> Self {
        Self::with_life_gate(config, LifeGate::default())
    }

    /// Creates a controller attached to the independently updated synthesis gate.
    pub fn with_life_gate(config: FishingConfig, life_gate: LifeGate) -> Self {
        Self {
            config,
            config_generation: 0,
            request_generation: 0,
            confirmation_after_ms: 0,
            requested_enabled: false,
            state: FishingState::Disabled,
            deadline: None,
            recast_generation: Some(0),
            stop_reason: None,
            gated: true,
            suspended: false,
            suspension_recovery_required: false,
            game_active: false,
            focused: false,
            life: LifeState::Unknown,
            life_gate,
            world: WorldState::Unknown,
            travel: TravelState::Unknown,
            world_travel_gate: None,
        }
    }

    /// Creates a controller attached to all independently updated safety gates.
    pub fn with_safety_gates(
        config: FishingConfig,
        life_gate: LifeGate,
        world_travel_gate: WorldTravelGate,
    ) -> Self {
        let mut controller = Self::with_life_gate(config, life_gate);
        controller.world_travel_gate = Some(world_travel_gate);
        controller
    }

    /// Whether the operator has requested fishing. Runtime and focus can pause
    /// the effective session without silently changing this choice.
    pub fn enabled(&self) -> bool {
        self.requested_enabled
    }

    pub(crate) fn request_id(&self) -> Option<u64> {
        self.requested_enabled.then_some(self.request_generation)
    }

    /// An automatic cast can run directly from a reader edge or focus recovery,
    /// without a pending timer. End the request itself, including recovery.
    pub(crate) fn stop_on_departure(&mut self, request: u64) {
        if self.config.stop_on_departure && self.request_id() == Some(request) {
            self.requested_enabled = false;
            self.suspension_recovery_required = false;
            self.disable(StopReason::LeftFishingSpot);
        }
    }

    /// A return to Waiting before a scheduled recast can be a bite timeout.
    /// Only an admitted cast or an accepted manual recovery can mark a spot.
    pub(crate) fn awaiting_confirmation(&self, frame_ms: u64) -> bool {
        frame_ms > self.confirmation_after_ms
            && (self.state == FishingState::Disabled
                || matches!(
                    self.deadline,
                    Some((_, TimerKind::ArmTimeout | TimerKind::RecastArmTimeout))
                ))
    }

    /// The current observable state.
    pub fn state(&self) -> FishingState {
        self.state
    }

    /// Why fishing last returned to Disabled, if it has since startup and a new
    /// cast has not since cleared it. Only meaningful while [`state`](Self::state)
    /// is Disabled.
    pub fn stop_reason(&self) -> Option<StopReason> {
        self.stop_reason
    }

    /// The controller's configuration.
    pub fn config(&self) -> &FishingConfig {
        &self.config
    }

    /// Monotonic revision used by the pixel worker to discard detector state
    /// captured under an older Fishing configuration.
    pub fn config_generation(&self) -> u64 {
        self.config_generation
    }

    /// Applies a new runtime configuration without synthesizing input.
    ///
    /// An identical configuration is a strict no-op. Changing configuration
    /// while fishing is requested or active clears that request, the current
    /// state, transient recovery, and any pending deadline. The operator must
    /// explicitly re-enable fishing before the new configuration can synthesize
    /// an interact.
    pub fn apply_config(&mut self, config: FishingConfig) {
        if self.config == config {
            return;
        }
        self.config = config;
        self.config_generation = self.config_generation.wrapping_add(1);
        if self.requested_enabled || self.state != FishingState::Disabled {
            self.requested_enabled = false;
            self.suspension_recovery_required = false;
            self.disable(StopReason::SettingsChanged);
        }
    }

    /// Enables or disables fishing. Enabling from Disabled arms and casts once;
    /// enabling when already active, or disabling when already Disabled, is a
    /// no-op. Disabling from any active state returns to Disabled and cancels any
    /// pending interact, emitting nothing.
    pub fn set_enabled(&mut self, enabled: bool, now_ms: u64, sink: &mut dyn FishingSink) {
        if enabled && !self.requested_enabled {
            self.request_generation = self.request_generation.wrapping_add(1);
            self.confirmation_after_ms = now_ms;
        }
        self.requested_enabled = enabled;
        if enabled {
            if self.suspended {
                self.suspension_recovery_required = true;
            }
            if self.state == FishingState::Disabled {
                if !self.game_active {
                    self.stop_reason = Some(StopReason::GameInactive);
                    return;
                }
                if !self.focused {
                    self.stop_reason = Some(StopReason::Unfocused);
                    return;
                }
                if self.gated {
                    self.stop_reason = None;
                    return;
                }
                if self.block_for_safety() {
                    return;
                }
                tracing::debug!(target: "eso_weave::fishing", "fishing enabled");
                sink.arm_authorization();
                self.cast(now_ms, sink);
            }
        } else {
            self.suspension_recovery_required = false;
            if self.state != FishingState::Disabled {
                self.disable(StopReason::UserStop);
            } else {
                self.stop_reason = Some(StopReason::UserStop);
            }
        }
    }

    /// Handles a detector event.
    pub fn on_event(&mut self, event: DetectorEvent, now_ms: u64, sink: &mut dyn FishingSink) {
        if !matches!(event, DetectorEvent::SignalLost | DetectorEvent::Heartbeat)
            && self.block_for_safety()
        {
            return;
        }
        match event {
            DetectorEvent::SignalLost => {
                if self.requested_enabled || self.state != FishingState::Disabled {
                    self.requested_enabled = false;
                    self.suspension_recovery_required = false;
                    if self.state != FishingState::Disabled {
                        self.disable(StopReason::SignalLost);
                    } else {
                        self.stop_reason = Some(StopReason::SignalLost);
                    }
                }
            }
            DetectorEvent::Heartbeat => {}
            DetectorEvent::FishingStarted => {
                if self.requested_enabled
                    && self.state == FishingState::Disabled
                    && self.game_active
                    && self.focused
                    && !self.gated
                    && !self.life_gate.is_gated()
                    && !self.world.gates()
                    && !self.travel.gates()
                {
                    tracing::debug!(target: "eso_weave::fishing", "fresh manual cast detected after life-state recovery");
                    self.state = FishingState::Waiting;
                    self.stop_reason = None;
                    self.deadline = None;
                    self.suspension_recovery_required = false;
                    return;
                }
                if matches!(self.state, FishingState::Armed | FishingState::Recast) {
                    tracing::debug!(
                        target: "eso_weave::fishing",
                        "cast detected; waiting for bite"
                    );
                    self.state = FishingState::Waiting;
                    self.deadline = None;
                }
            }
            DetectorEvent::BiteDetected => {
                if matches!(self.state, FishingState::Waiting | FishingState::Armed) {
                    tracing::debug!(
                        target: "eso_weave::fishing",
                        "bite detected; reeling in {} ms",
                        self.config.reel_delay_ms
                    );
                    self.state = FishingState::Reeling;
                    sink.arm_authorization();
                    self.deadline = Some((
                        now_ms + u64::from(self.config.reel_delay_ms),
                        TimerKind::ReelDue,
                    ));
                }
            }
            DetectorEvent::FishingStopped => {
                if matches!(
                    self.state,
                    FishingState::Waiting | FishingState::Reeling | FishingState::Recast
                ) {
                    // Cancel any pending interact and re-cast (heartbeat is live).
                    tracing::debug!(
                        target: "eso_weave::fishing",
                        "cast ended without a resolved bite; recasting"
                    );
                    sink.arm_authorization();
                    if self.gated {
                        self.schedule_recast(now_ms + GATE_DEFER_MS);
                    } else {
                        self.cast(now_ms, sink);
                    }
                }
            }
        }
    }

    fn schedule_recast(&mut self, at_ms: u64) {
        // On exhaustion, ordinary timer operation continues without reusing an ID.
        self.recast_generation = self.recast_generation.and_then(|id| id.checked_add(1));
        self.state = FishingState::Recast;
        self.deadline = Some((at_ms, TimerKind::RecastDue));
    }

    /// The pending recast within this controller's lifetime. A recast already
    /// sent and awaiting confirmation is a different phase with no pending ID.
    pub fn pending_recast_id(&self) -> Option<u64> {
        match self.deadline {
            Some((_, TimerKind::RecastDue)) => self.recast_generation,
            _ => None,
        }
    }

    /// Honor only the pending recast, using its existing deadline, gates and
    /// armed authorization. Returns true only after the sink admits Interact.
    pub fn request_recast_if_due(&mut self, now_ms: u64, sink: &mut dyn FishingSink) -> bool {
        if self.pending_recast_id().is_none() {
            return false;
        }
        self.tick(now_ms, sink);
        matches!(self.deadline, Some((_, TimerKind::RecastArmTimeout)))
    }

    /// Cancel only an unsent recast. Recovery cannot start another cast until
    /// the player enables Fishing again. Saved timing preferences stay intact.
    pub fn cancel_pending_recast(&mut self) -> bool {
        if self.pending_recast_id().is_none() {
            return false;
        }
        self.requested_enabled = false;
        self.suspension_recovery_required = false;
        self.clear_session();
        true
    }

    /// Fires the pending deadline if it is due at `now_ms`.
    pub fn tick(&mut self, now_ms: u64, sink: &mut dyn FishingSink) {
        if self.block_for_safety() {
            return;
        }
        let Some((at_ms, kind)) = self.deadline else {
            return;
        };
        if now_ms < at_ms {
            return;
        }
        // The menu gate defers the two autonomous interacts. They are the ones
        // that fire unbidden while the operator may be typing; re-arming the same
        // deadline keeps the state machine consistent with what the game actually
        // received, which dropping the interact would not.
        if self.gated && matches!(kind, TimerKind::ReelDue | TimerKind::RecastDue) {
            tracing::debug!(
                target: "eso_weave::fishing",
                "menu gate active; deferring {kind:?}"
            );
            self.deadline = Some((now_ms + GATE_DEFER_MS, kind));
            return;
        }
        match kind {
            TimerKind::ArmTimeout => {
                self.requested_enabled = false;
                self.suspension_recovery_required = false;
                self.disable(StopReason::NoCastDetected);
            }
            TimerKind::ReelDue => {
                if self.send_interact(sink) {
                    tracing::debug!(
                        target: "eso_weave::fishing",
                        "reel interact sent; recast in {} ms",
                        self.config.recast_delay_ms
                    );
                    sink.arm_authorization();
                    self.schedule_recast(now_ms + u64::from(self.config.recast_delay_ms));
                }
            }
            TimerKind::RecastDue => {
                if self.send_interact(sink) {
                    self.confirmation_after_ms = now_ms;
                    tracing::debug!(
                        target: "eso_weave::fishing",
                        "recast interact sent; awaiting cast confirmation for {} ms",
                        self.config.arm_timeout_ms
                    );
                    sink.arm_authorization();
                    self.deadline = Some((
                        now_ms + u64::from(self.config.arm_timeout_ms),
                        TimerKind::RecastArmTimeout,
                    ));
                }
            }
            TimerKind::RecastArmTimeout => {
                tracing::debug!(
                    target: "eso_weave::fishing",
                    "recast unconfirmed; casting again"
                );
                self.cast(now_ms, sink);
            }
        }
    }

    /// Sets whether a native game UI surface is gating input.
    ///
    /// While set, the controller defers the initial cast, reel, and recast
    /// interacts rather than sending them, so an autonomous keypress cannot land
    /// in a chat message the operator is composing. A requested initial cast
    /// starts when the first valid Gameplay observation opens the startup gate.
    /// Deferred session interacts retry shortly; the state machine is never
    /// advanced past an interact that was not actually sent, so its state always
    /// matches what the game received.
    ///
    /// Defaults to `true` so unavailable startup evidence is fail closed.
    pub fn set_gated(&mut self, gated: bool, now_ms: u64, sink: &mut dyn FishingSink) {
        let was_gated = self.gated;
        self.gated = gated;
        if was_gated
            && !gated
            && self.requested_enabled
            && self.state == FishingState::Disabled
            && self.stop_reason.is_none()
            && self.game_active
            && self.focused
            && !self.suspended
            && !self.suspension_recovery_required
            && !self.block_for_safety()
        {
            tracing::debug!(target: "eso_weave::fishing", "fishing started after gameplay menu evidence arrived");
            sink.arm_authorization();
            self.cast(now_ms, sink);
        }
    }

    /// Applies the application suspension gate.
    ///
    /// Suspending cancels active work and its deadline while preserving the
    /// operator's requested setting. Resuming emits nothing; a fresh manual
    /// cast observation or an explicit off-then-on request is required.
    pub fn set_suspended(&mut self, suspended: bool) {
        if suspended && (self.requested_enabled || self.state != FishingState::Disabled) {
            self.suspension_recovery_required = true;
        }
        self.suspended = suspended;
        if suspended {
            self.block_for_safety();
        }
    }

    /// Applies the authoritative life-state gate.
    ///
    /// A non-Alive state cancels pending autonomous work but preserves the
    /// operator's request. Returning to Alive emits nothing; a fresh manual cast
    /// observation or a new toggle is required before fishing can proceed.
    pub fn set_life_state(&mut self, life: LifeState) {
        self.life = life;
        self.life_gate.set(life.gates());
        self.block_for_safety();
    }

    /// Applies authoritative world lifecycle state.
    pub fn set_world_state(&mut self, world: WorldState) {
        self.world = world;
        self.block_for_safety();
    }

    /// Applies bounded travel state.
    pub fn set_travel_state(&mut self, travel: TravelState) {
        self.travel = travel;
        self.block_for_safety();
    }

    /// Updates the process and focus gates together. Losing either gate pauses an
    /// active session without changing the requested toggle; restoring both
    /// gates re-arms that request as a fresh cast.
    pub fn set_game_environment(
        &mut self,
        active: bool,
        focused: bool,
        now_ms: u64,
        sink: &mut dyn FishingSink,
    ) {
        self.game_active = active;
        self.focused = focused;
        if !active {
            self.gated = true;
            self.life = LifeState::Unknown;
            self.life_gate.set(true);
            self.world = WorldState::Unknown;
            self.travel = TravelState::Unknown;
            self.on_game_inactive();
        } else if !focused {
            if self.state != FishingState::Disabled {
                self.disable(StopReason::Unfocused);
            } else if self.requested_enabled {
                self.stop_reason = Some(StopReason::Unfocused);
            }
        } else if self.requested_enabled
            && self.state == FishingState::Disabled
            && !self.suspended
            && !self.suspension_recovery_required
            && !self.life_gate.is_gated()
            && !self.world.gates()
            && !self.travel.gates()
            && matches!(
                self.stop_reason,
                Some(StopReason::GameInactive | StopReason::Unfocused)
            )
        {
            tracing::debug!(target: "eso_weave::fishing", "fishing resumed after game context returned");
            sink.arm_authorization();
            self.cast(now_ms, sink);
        }
    }

    /// Cancels an active session when the ESO process leaves the active state.
    pub fn on_game_inactive(&mut self) {
        if self.state != FishingState::Disabled {
            self.disable(StopReason::GameInactive);
        } else if self.requested_enabled {
            self.stop_reason = Some(StopReason::GameInactive);
        }
    }

    /// Enters Armed, emits one interact (the cast), arms the arm timeout, and
    /// clears any prior stop reason now that a fresh session is starting.
    fn cast(&mut self, now_ms: u64, sink: &mut dyn FishingSink) {
        if self.gated || self.block_for_safety() {
            return;
        }
        if self.send_interact(sink) {
            self.confirmation_after_ms = now_ms;
            tracing::debug!(
                target: "eso_weave::fishing",
                "cast interact sent; armed with a {} ms cast-confirmation window",
                self.config.arm_timeout_ms
            );
            self.stop_reason = None;
            self.state = FishingState::Armed;
            self.suspension_recovery_required = false;
            self.deadline = Some((
                now_ms + u64::from(self.config.arm_timeout_ms),
                TimerKind::ArmTimeout,
            ));
        }
    }

    /// Returns to Disabled, clears any pending deadline, and records why; emits
    /// nothing.
    fn disable(&mut self, reason: StopReason) {
        tracing::debug!(target: "eso_weave::fishing", "fishing disabled: {reason:?}");
        self.clear_session();
        self.stop_reason = Some(reason);
    }

    fn clear_session(&mut self) {
        self.state = FishingState::Disabled;
        self.deadline = None;
        self.stop_reason = None;
    }

    fn block_for_safety(&mut self) -> bool {
        let shared_world_gated = self
            .world_travel_gate
            .as_ref()
            .is_some_and(WorldTravelGate::world_is_gated);
        let shared_travel_gated = self
            .world_travel_gate
            .as_ref()
            .is_some_and(WorldTravelGate::travel_is_gated);
        let reason = if self.suspended {
            Some(StopReason::Suspended)
        } else if self.life_gate.is_gated() {
            Some(StopReason::PlayerUnavailable)
        } else if shared_world_gated || self.world.gates() {
            Some(StopReason::WorldUnavailable)
        } else if shared_travel_gated || self.travel.gates() {
            Some(StopReason::TravelPending)
        } else {
            None
        };
        let Some(reason) = reason else {
            return false;
        };
        if self.requested_enabled || self.state != FishingState::Disabled {
            if self.state != FishingState::Disabled {
                self.disable(reason);
            } else {
                self.stop_reason = Some(reason);
                self.deadline = None;
            }
        }
        true
    }

    /// Emits one interact: a key press followed by a key release.
    fn send_interact(&mut self, sink: &mut dyn FishingSink) -> bool {
        if sink.interact() {
            true
        } else {
            self.disable(StopReason::InteractUnavailable);
            false
        }
    }
}
