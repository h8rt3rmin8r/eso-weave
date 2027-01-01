//! Reader-event routing (pure): maps a pixel bus reader event to subsystem calls.

use crate::app::UiIntent;
use crate::automation::Registry;
use crate::fishing::{map_event, FishingController, FishingSink, FishingState};
use crate::game::observations::{local::LocalObservations, Fact, Kind};
use crate::game::{GameState, SurfaceObservation};
use crate::input::{Action, InputEngine};
use crate::pixelbus::{
    PixelBusEvent, PixelSampleReport, QuickslotState, ResourceSet, UltimateTelemetry,
};
use crate::potion::{AutoPotionController, PotionReadings};
use crate::weave::WeaveEngine;

/// Publishes safety-authoritative reader evidence without taking a controller lock.
///
/// The pixel worker calls this for the captured batch before it waits for the
/// weave mutex. Only gate-closing transitions are published here. A safe recovery
/// opens its gate inside [`route_reader_event`] after the controller state is
/// synchronized, so a newly intercepted key cannot race with stale worker state.
pub fn route_reader_safety_gate(event: PixelBusEvent, input: &InputEngine) {
    match event {
        PixelBusEvent::Bindings(bindings) => input.set_native_bindings(bindings),
        PixelBusEvent::Life(life) if life.gates() => input.set_life_gated(true),
        PixelBusEvent::RollDodge(roll_dodge) if roll_dodge.gates() => input.set_roll_gated(true),
        PixelBusEvent::World(world) if world.gates() => input.set_world_gated(true),
        PixelBusEvent::Travel(travel) if travel.gates() => input.set_travel_gated(true),
        PixelBusEvent::MenuGate(surface)
            if surface.is_none_or(crate::pixelbus::MenuSurface::gates) =>
        {
            input.set_menu_gated(true);
        }
        PixelBusEvent::SignalLost => {
            input.set_native_bindings(crate::input::NativeBindingSet::new_unavailable());
            input.set_menu_gated(true);
            input.set_life_gated(true);
            input.set_roll_gated(true);
            input.set_world_gated(true);
            input.set_travel_gated(true);
        }
        _ => {}
    }
}

/// Maps an application-level toggle action (delivered by a hotkey) to the same
/// [`UiIntent`] the corresponding GUI button raises, so a hotkey and its button
/// reach one shared state, one persistence mark, and one display path.
///
/// - `ToggleSuspend` maps to [`UiIntent::ToggleSuspend`] (the intent reads and
///   flips the live suspend state itself).
/// - `ToggleFishing` maps to [`UiIntent::SetFishing`] with the negation of the
///   current on/off state, matching the Fishing button.
/// - `ToggleAutoPotion` maps to [`UiIntent::SetAutoPotion`] the same way.
/// - Any non-toggle action maps to `None`; weave actions never travel this path.
pub fn app_toggle_intent(
    action: Action,
    fishing_on: bool,
    auto_potion_on: bool,
) -> Option<UiIntent> {
    match action {
        Action::ToggleSuspend => Some(UiIntent::ToggleSuspend),
        Action::ToggleFishing => Some(UiIntent::SetFishing(!fishing_on)),
        Action::ToggleAutoPotion => Some(UiIntent::SetAutoPotion(!auto_potion_on)),
        _ => None,
    }
}

/// Routes one reader event to the weave engine and the fishing controller.
///
/// - `Latency(ms)` sets the weave engine's current latency (nothing to fishing).
/// - `WeaponBar(signal)` sets the weave engine's active bar and weapon classes.
/// - `Combat(signal)` stores the decoded combat state (nothing acts on it).
/// - `MenuGate(surface)` sets the menu gate on the input engine, the fishing
///   controller, and the auto-potion controller, so none starts new work while a
///   game UI surface is up.
/// - `Resources(set)` stores the decoded resource levels for the next auto-potion tick.
/// - `Movement(signal)` stores movement and updates the auto-potion sprint gate.
/// - `Life(signal)` updates every synthesis boundary from one authority.
/// - `RollDodge(signal)` updates the generated-weave hook and worker gates.
/// - `Cooldowns(set)` stores the decoded slot cooldowns (nothing acts on them).
/// - `Quickslot(state)` stores the decoded quickslot state for the next auto-potion tick.
/// - `SignalLost` clears the weave latency, disables fishing, and marks the
///   auto-potion beacon unavailable without clearing its requested setting.
/// - `FishingStarted`, `BiteDetected`, `FishingStopped` reach the controller.
/// - `Heartbeat` marks the auto-potion beacon available and reaches fishing.
///
/// The fishing forwarding reuses [`map_event`], so the reader-to-detector mapping
/// has one source of truth; latency is set before the map, so a `Latency` event
/// (which maps to `None`) never reaches fishing.
pub fn route_reader_event(
    event: PixelBusEvent,
    weave: &mut WeaveEngine,
    fishing: &mut FishingController,
    potion: &mut AutoPotionController,
    input: &InputEngine,
    now_ms: u64,
    sink: &mut dyn FishingSink,
) {
    route_reader_safety_gate(event, input);
    match event {
        PixelBusEvent::Bindings(bindings) => {
            input.set_native_bindings(bindings);
            return;
        }
        PixelBusEvent::Layout(layout) => {
            weave.set_layout(layout);
            return;
        }
        PixelBusEvent::Latency(ms) => {
            weave.set_latency(Some(ms));
            return;
        }
        PixelBusEvent::WeaponBar(signal) => {
            weave.set_weapon_bar(signal);
            return;
        }
        PixelBusEvent::Combat(signal) => {
            weave.set_combat(signal);
            return;
        }
        PixelBusEvent::Resources(set) => {
            weave.set_resources(set);
            return;
        }
        PixelBusEvent::Ultimate(ultimate) => {
            weave.set_ultimate(ultimate);
            return;
        }
        PixelBusEvent::Movement(signal) => {
            weave.set_movement(signal);
            potion.set_movement(signal);
            return;
        }
        PixelBusEvent::Life(life) => {
            weave.set_life(life);
            fishing.set_life_state(life);
            potion.set_life_state(life);
            input.set_life_gated(life.gates());
            return;
        }
        PixelBusEvent::RollDodge(roll_dodge) => {
            weave.set_roll_dodge(roll_dodge);
            input.set_roll_gated(roll_dodge.gates());
            return;
        }
        PixelBusEvent::World(world) => {
            weave.set_world(world);
            fishing.set_world_state(world);
            potion.set_world_state(world);
            input.set_world_gated(world.gates());
            return;
        }
        PixelBusEvent::Travel(travel) => {
            weave.set_travel(travel);
            fishing.set_travel_state(travel);
            potion.set_travel_state(travel);
            input.set_travel_gated(travel.gates());
            return;
        }
        PixelBusEvent::Cooldowns(set) => {
            weave.set_cooldowns(set);
            return;
        }
        PixelBusEvent::Quickslot(state) => {
            weave.set_quickslot(state);
            return;
        }
        PixelBusEvent::MenuGate(surface) => {
            // Missing surface evidence is not gameplay. Only a positively decoded
            // gameplay surface may release any synthesis path.
            let gates = surface.is_none_or(crate::pixelbus::MenuSurface::gates);
            input.set_menu_gated(gates);
            fishing.set_gated(gates, now_ms, sink);
            // The auto-potion controller is gated directly, for the same reason
            // the fishing controller is: it synthesizes on its own timers and
            // never passes through interception, so gating interception alone
            // would leave it firing into a chat message being composed.
            potion.set_gated(gates);
            weave.set_menu(surface.unwrap_or(crate::pixelbus::MenuSurface::None));
            return;
        }
        PixelBusEvent::SignalLost => {
            weave.set_latency(None);
            let life = crate::pixelbus::LifeState::Unknown;
            weave.set_life(life);
            weave.set_roll_dodge(crate::pixelbus::RollDodgeState::Unknown);
            weave.set_world(crate::pixelbus::WorldState::Unknown);
            weave.set_travel(crate::pixelbus::TravelState::Unknown);
            weave.set_movement(crate::pixelbus::MovementSignal::Unknown);
            fishing.set_life_state(life);
            fishing.set_world_state(crate::pixelbus::WorldState::Unknown);
            fishing.set_travel_state(crate::pixelbus::TravelState::Unknown);
            potion.set_life_state(life);
            potion.set_world_state(crate::pixelbus::WorldState::Unknown);
            potion.set_travel_state(crate::pixelbus::TravelState::Unknown);
            potion.set_movement(crate::pixelbus::MovementSignal::Unknown);
            potion.on_signal_lost();
        }
        PixelBusEvent::Heartbeat => potion.on_heartbeat(),
        _ => {}
    }
    if let Some(detector_event) = map_event(event) {
        fishing.on_event(detector_event, now_ms, sink);
    }
}

/// Routes the observation axes that contribute to the truthful Game Context.
pub fn route_game_observation(event: PixelBusEvent, game: &GameState, now_ms: u64) {
    match event {
        PixelBusEvent::Heartbeat => game.observe_heartbeat(now_ms),
        PixelBusEvent::SignalLost => game.signal_lost(now_ms),
        PixelBusEvent::World(world) => game.observe_world(world),
        PixelBusEvent::MenuGate(surface) => game.observe_surface(
            match surface {
                Some(surface) => SurfaceObservation::Observed(surface),
                None => SurfaceObservation::Unavailable,
            },
            now_ms,
        ),
        _ => {}
    }
}

/// Routes one worker event through both current game observations and subsystem
/// consumers. Every worker branch uses this after publishing lock-free safety
/// closures so invalidation events cannot leave Game State falsely coherent.
#[allow(clippy::too_many_arguments)]
pub fn route_reader_observation(
    event: PixelBusEvent,
    game: &GameState,
    weave: &mut WeaveEngine,
    fishing: &mut FishingController,
    potion: &mut AutoPotionController,
    input: &InputEngine,
    now_ms: u64,
    sink: &mut dyn FishingSink,
) {
    route_game_observation(event, game, now_ms);
    route_reader_event(event, weave, fishing, potion, input, now_ms, sink);
}

/// Lives on the existing reader worker. No snapshot or callback crosses the
/// hook thread, and no UI refresh is needed to advance or expire observations.
pub struct ReaderPipeline {
    pub local: LocalObservations,
    pub features: Registry,
    position_clock_ms: u64,
}

impl ReaderPipeline {
    pub fn new(heartbeat_timeout_ms: u64, input: &InputEngine) -> Self {
        Self {
            local: LocalObservations::new(heartbeat_timeout_ms),
            features: Registry::new(input.fishing_gates()),
            position_clock_ms: 0,
        }
    }

    /// Inspect every measurement, including returns to the original spot
    /// within a single queue drain. Silence alone cannot advance the rule.
    pub fn drain_positions(
        &mut self,
        control: &crate::fragcap::Control,
        fishing: &mut FishingController,
        now_ms: u64,
    ) {
        self.drain_through(control, fishing, now_ms, now_ms);
    }

    /// Do not attribute queued measurements to a world this capture revokes.
    /// A confirmation needs the last position available at capture time.
    /// Drain any later arrivals before the next controller tick.
    pub fn drain_before_report(
        &mut self,
        control: &crate::fragcap::Control,
        fishing: &mut FishingController,
        now_ms: u64,
        report: &PixelSampleReport,
    ) {
        use crate::pixelbus::WorldState;
        if report.events.iter().any(|event| {
            matches!(
                event,
                PixelBusEvent::SignalLost
                    | PixelBusEvent::World(WorldState::Unknown | WorldState::Transitioning)
            )
        }) || report
            .readings
            .as_ref()
            .is_some_and(|r| r.world != WorldState::Active)
        {
            return;
        }
        let through = report
            .readings
            .as_ref()
            .filter(|_| report.events.contains(&PixelBusEvent::FishingStarted))
            .map_or(now_ms, |r| r.observed_at_ms.min(now_ms));
        self.drain_through(control, fishing, now_ms, through);
    }

    fn drain_through(
        &mut self,
        control: &crate::fragcap::Control,
        fishing: &mut FishingController,
        now_ms: u64,
        through: u64,
    ) {
        self.position_clock_ms = now_ms;
        control.drain_with(&mut self.local, now_ms, through, |facts| {
            self.features.observe_fishing(facts, fishing, now_ms, false);
        });
    }

    /// Deliver a capture after the pre-lock safety pass. Unchanged gates have
    /// no change event but are fresh at the fishing edge. Other readings in
    /// the final snapshot may still be ahead of that edge.
    #[allow(clippy::too_many_arguments)]
    pub fn route_report(
        &mut self,
        report: PixelSampleReport,
        game: &GameState,
        weave: &mut WeaveEngine,
        fishing: &mut FishingController,
        potion: &mut AutoPotionController,
        input: &InputEngine,
        now_ms: u64,
        sink: &mut dyn FishingSink,
    ) {
        use PixelBusEvent::{BiteDetected, FishingStarted, FishingStopped, Life};
        let mut events = report.events.into_iter();
        let mut refreshed = false;
        while let Some(event) = events.next() {
            if matches!(event, FishingStarted | BiteDetected | FishingStopped) {
                if let Some(readings) = &report.readings {
                    let defer_life = events.as_slice().iter().any(|e| matches!(e, Life(_)));
                    self.local.refresh_gates(readings, defer_life);
                    refreshed = true;
                }
            }
            self.route(event, game, weave, fishing, potion, input, now_ms, sink);
        }
        if let Some(readings) = report.readings {
            if refreshed {
                self.local.refresh_payload(readings);
            } else {
                self.local.refresh(readings);
            }
        }
    }

    /// Only decoded events come through here. Synthetic config resets have
    /// no corresponding in-game occurrence and invalidate evidence directly.
    #[allow(clippy::too_many_arguments)]
    pub fn route(
        &mut self,
        event: PixelBusEvent,
        game: &GameState,
        weave: &mut WeaveEngine,
        fishing: &mut FishingController,
        potion: &mut AutoPotionController,
        input: &InputEngine,
        now_ms: u64,
        sink: &mut dyn FishingSink,
    ) {
        let pulse = self.local.event(event, now_ms);
        let confirming =
            matches!(event, PixelBusEvent::FishingStarted) && fishing.awaiting_confirmation(now_ms);
        route_reader_observation(event, game, weave, fishing, potion, input, now_ms, sink);
        if let Some(pulse) = pulse {
            // Sampling and lock contention can delay a report. Use processing
            // time for freshness but never anchor a cast to a later delivery.
            let current_ms = now_ms.max(self.position_clock_ms);
            if confirming
                && fishing.state() == FishingState::Waiting
                && self
                    .local
                    .view()
                    .position_evidence(current_ms)
                    .is_some_and(|e| e.received_ms <= now_ms)
            {
                self.features
                    .observe_fishing(self.local.view(), fishing, current_ms, true);
            }
            self.features
                .event(pulse, self.local.view(), fishing, now_ms);
        }
    }

    pub fn potion_readings(&self, now_ms: u64) -> PotionReadings {
        let current = |kind| self.local.view().get(kind, now_ms).map(|r| r.value);
        PotionReadings {
            resources: match current(Kind::Resources) {
                Some(Fact::Resources(v)) => v,
                _ => ResourceSet::new_unknown(),
            },
            ultimate: match current(Kind::Ultimate) {
                Some(Fact::Ultimate(v)) => v,
                _ => UltimateTelemetry::new_unknown(),
            },
            quickslot: match current(Kind::Quickslot) {
                Some(Fact::Quickslot(v)) => v,
                _ => QuickslotState::new_unknown(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::app_toggle_intent;
    use crate::app::UiIntent;
    use crate::input::Action;

    #[test]
    fn suspend_toggle_maps_to_toggle_suspend_regardless_of_the_others() {
        for fishing_on in [false, true] {
            for potion_on in [false, true] {
                match app_toggle_intent(Action::ToggleSuspend, fishing_on, potion_on) {
                    Some(UiIntent::ToggleSuspend) => {}
                    other => panic!(
                        "expected ToggleSuspend (fishing_on={fishing_on}, potion_on={potion_on}, some={})",
                        other.is_some()
                    ),
                }
            }
        }
    }

    #[test]
    fn fishing_toggle_negates_the_current_state() {
        match app_toggle_intent(Action::ToggleFishing, false, false) {
            Some(UiIntent::SetFishing(true)) => {}
            _ => panic!("fishing off must map to SetFishing(true)"),
        }
        match app_toggle_intent(Action::ToggleFishing, true, false) {
            Some(UiIntent::SetFishing(false)) => {}
            _ => panic!("fishing on must map to SetFishing(false)"),
        }
    }

    #[test]
    fn auto_potion_toggle_negates_the_current_state() {
        match app_toggle_intent(Action::ToggleAutoPotion, false, false) {
            Some(UiIntent::SetAutoPotion(true)) => {}
            _ => panic!("auto-potion off must map to SetAutoPotion(true)"),
        }
        match app_toggle_intent(Action::ToggleAutoPotion, false, true) {
            Some(UiIntent::SetAutoPotion(false)) => {}
            _ => panic!("auto-potion on must map to SetAutoPotion(false)"),
        }
    }

    #[test]
    fn each_toggle_reads_only_its_own_state() {
        // Fishing's intent must not depend on the auto-potion state, and vice
        // versa. Two booleans in one signature is exactly where they get crossed.
        match app_toggle_intent(Action::ToggleFishing, false, true) {
            Some(UiIntent::SetFishing(true)) => {}
            _ => panic!("fishing must read the fishing state, not the potion state"),
        }
        match app_toggle_intent(Action::ToggleAutoPotion, true, false) {
            Some(UiIntent::SetAutoPotion(true)) => {}
            _ => panic!("auto-potion must read the potion state, not the fishing state"),
        }
    }

    #[test]
    fn non_toggle_actions_map_to_none() {
        for action in [
            Action::Skill1,
            Action::Skill2,
            Action::Skill3,
            Action::Skill4,
            Action::Skill5,
            Action::Ultimate,
            Action::Synergy,
        ] {
            assert!(
                app_toggle_intent(action, false, false).is_none(),
                "{action:?} must not map to an app-toggle intent"
            );
        }
    }
}
