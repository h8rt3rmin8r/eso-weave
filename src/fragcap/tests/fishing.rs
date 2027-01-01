//! Synthetic v2 delivery and PixelBeacon edges on one controlled reader clock.
use super::*;
use crate::app::routing::{route_reader_safety_gate, ReaderPipeline};
use crate::fishing::{FishingConfig, FishingController, FishingSink, FishingState, StopReason};
use crate::game::GameState;
use crate::input::{
    BindingTable, InputEngine, KeyboardControl, ModifierSet, NativeAction, NativeBindingSet,
    NativeBindingState, NativeChord, NativeControl,
};
use crate::pixelbus::{LifeState, MenuSurface, PixelBusEvent as E, TravelState};
use crate::potion::{AutoPotionConfig, AutoPotionController};
use crate::weave::{WeaveConfig, WeaveEngine};

#[derive(Default)]
struct Interacts {
    now: u64,
    times: Vec<u64>,
}

impl FishingSink for Interacts {
    fn interact(&mut self) -> bool {
        self.times.push(self.now);
        true
    }
}

struct Trace {
    control: Control,
    feed: Feed,
    cursor: u64,
    pipeline: ReaderPipeline,
    input: InputEngine,
    game: GameState,
    weave: WeaveEngine,
    potion: AutoPotionController,
    fishing: FishingController,
    sink: Interacts,
}

impl Trace {
    fn new(stop_on_departure: bool, context: Option<Value>) -> Self {
        let mut f = Fixture::new();
        if let Some(reply) = context {
            f.join(reply);
        } else {
            f.c.set_enabled(false);
        }
        let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
        input.set_game_active(true);
        input.set_focused(true);
        let mut bindings = NativeBindingSet::new_unavailable();
        bindings.set(
            NativeAction::Interact,
            NativeBindingState::Valid(NativeChord {
                primary: NativeControl::Keyboard(KeyboardControl::E),
                modifiers: ModifierSet::EMPTY,
            }),
        );
        input.set_native_bindings(bindings);
        let mut pipeline = ReaderPipeline::new(1800, &input);
        pipeline.local = f.local;
        let mut trace = Self {
            control: f.c,
            feed: f.feed,
            cursor: 6,
            pipeline,
            input,
            game: GameState::default(),
            weave: WeaveEngine::new(WeaveConfig::default()),
            potion: AutoPotionController::new(AutoPotionConfig::default()),
            fishing: FishingController::new(FishingConfig {
                arm_timeout_ms: 700,
                reel_delay_ms: 100,
                recast_delay_ms: 500,
                stop_on_departure,
            }),
            sink: Interacts::default(),
        };
        trace
            .fishing
            .set_game_environment(true, true, 16, &mut trace.sink);
        for event in [
            E::Life(LifeState::Alive),
            E::World(WorldState::Active),
            E::Travel(TravelState::Inactive),
            E::MenuGate(Some(MenuSurface::None)),
        ] {
            trace.beacon(17, event);
        }
        trace.start(20);
        trace
    }

    fn start(&mut self, ms: u64) {
        self.sink.now = ms;
        self.fishing.set_enabled(true, ms, &mut self.sink);
    }

    fn send(&mut self, row: Value, ms: u64) {
        self.feed
            .accept(
                row.to_string().as_bytes(),
                Receipt {
                    ms,
                    wall_ns: WALL + ms * 1_000_000,
                },
                Some(TARGET),
            )
            .unwrap();
    }

    fn queue(&mut self, ms: u64, x: i64) {
        self.queue_with(ms, x, |_| {});
    }

    fn queue_with(&mut self, ms: u64, x: i64, edit: impl FnOnce(&mut Value)) {
        // Each interpreted event references its preceding filtered frame.
        self.send(
            envelope("progress", json!({"next_cursor":self.cursor+1})),
            ms,
        );
        let mut row = position(self.cursor + 1, WALL + ms * 1_000_000);
        let e = &mut row["event"];
        e["position"]["x"] = json!(x);
        e["facts"]["x"]["value"] = json!(x);
        e["facts"]["x"]["raw_value"] = json!(x * 100);
        e["position"]
            .as_object_mut()
            .unwrap()
            .remove("speed_units_per_s");
        edit(e);
        self.send(row, ms);
        self.cursor += 2;
    }

    fn drain(&mut self, ms: u64) {
        self.sink.now = ms;
        self.pipeline
            .drain_positions(&self.control, &mut self.fishing, ms);
    }

    fn beacon(&mut self, ms: u64, edge: E) {
        self.drain(ms);
        self.route(ms, edge);
    }

    fn route(&mut self, ms: u64, edge: E) {
        route_reader_safety_gate(edge, &self.input);
        self.pipeline.route(
            edge,
            &self.game,
            &mut self.weave,
            &mut self.fishing,
            &mut self.potion,
            &self.input,
            ms,
            &mut self.sink,
        );
    }

    fn tick(&mut self, ms: u64) {
        self.drain(ms);
        self.pipeline.features.tick(
            self.pipeline.local.view(),
            &mut self.fishing,
            ms,
            &mut self.sink,
        );
    }

    fn focus(&mut self, ms: u64, focused: bool) {
        self.input.set_focused(focused);
        self.pipeline.local.processes(
            ProcessObservation {
                game: Presence::Present,
                launcher: Presence::Absent,
                focus: if focused {
                    FocusObservation::Focused
                } else {
                    FocusObservation::Unfocused
                },
            },
            ms,
        );
        self.drain(ms);
        self.fishing
            .set_game_environment(true, focused, ms, &mut self.sink);
    }

    fn anchored() -> Self {
        let mut t = Self::new(true, Some(snapshot()));
        t.queue(25, 0);
        t.beacon(30, E::FishingStarted);
        assert_eq!(t.control.status(), Status::Live);
        assert_eq!(t.fishing.state(), FishingState::Waiting);
        t
    }

    fn left(&self, expected: &[u64]) {
        assert_eq!(self.sink.times, expected);
        assert!(!self.fishing.enabled());
        assert_eq!(self.fishing.state(), FishingState::Disabled);
        assert_eq!(
            self.fishing.stop_reason(),
            Some(StopReason::LeftFishingSpot)
        );
    }
}

#[test]
fn departure_observes_the_position_available_at_the_decoded_cast_edge() {
    use crate::pixelbus::{BlockSamples, PixelBusReader, ReaderConfig, Rgb};
    let mut t = Trace::new(true, Some(snapshot()));
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut blocks = BlockSamples {
        status: Some(Rgb::new(255, 0, 255)),
        world: Some(Rgb::new(0xE0, 0xCC, 0x1F)),
        roll_dodge: Some(Rgb::new(0x80, 0xF9, 0x7F)),
        travel: Some(Rgb::new(0x80, 0x13, 0x7F)),
        life: Some(Rgb::new(0x20, 0x89, 0xDF)),
        menu: Some(Rgb::new(0, 0xD2, 255)),
        ..Default::default()
    };
    reader.observe_report(blocks, 20);
    blocks.fishing = Some(Rgb::new(0, 128, 255));
    let report = reader.observe_report(blocks, 30);
    assert!(report.events.contains(&E::FishingStarted));
    t.queue(25, 0);
    t.queue(50, 6);
    t.pipeline
        .drain_before_report(&t.control, &mut t.fishing, 60, &report);
    t.pipeline.route_report(
        report,
        &t.game,
        &mut t.weave,
        &mut t.fishing,
        &mut t.potion,
        &t.input,
        30,
        &mut t.sink,
    );
    t.tick(60);
    for ms in [100, 350, 700] {
        t.queue(ms, 10);
        t.tick(ms);
    }
    t.left(&[20]);
}

#[test]
fn departure_requires_a_new_cast_after_a_jump_or_scene_change() {
    for reason in ["jump", "scene_sync"] {
        let mut t = Trace::anchored();
        t.queue(100, 10);
        t.queue(350, 10);
        t.queue_with(700, 10, |e| e["position"]["continuity"] = json!(reason));
        t.tick(700);
        assert!(t.fishing.enabled());
        // No late anchor. A subsequent confirmed cast can start a fresh comparison.
        t.beacon(710, E::FishingStopped);
        t.beacon(720, E::FishingStarted);
        for ms in [800, 1100, 1400] {
            t.queue(ms, 0);
            t.tick(ms);
        }
        t.left(&[20, 710]);
    }
}

#[test]
fn departure_respects_registry_disable_and_reset() {
    let mut t = Trace::anchored();
    t.pipeline.features.set_enabled("fishing.departure", false);
    for ms in [100, 350, 700] {
        t.queue(ms, 10);
        t.tick(ms);
    }
    assert!(t.fishing.enabled());
    t.pipeline.features.set_enabled("fishing.departure", true);
    for ms in [800, 1050, 1400] {
        t.queue(ms, 10);
        t.tick(ms);
    }
    assert!(t.fishing.enabled());
}

#[test]
fn gradual_departure_wins_over_an_immediate_recast_and_requires_a_new_request() {
    let mut t = Trace::anchored();
    for (ms, x) in [(50, 3), (100, 6), (150, 9), (400, 10)] {
        t.queue(ms, x);
        t.tick(ms);
    }
    assert!(t.fishing.enabled());
    t.queue(700, 11);
    t.beacon(700, E::FishingStopped);
    t.left(&[20]);
    t.queue(800, 0);
    t.tick(800);
    t.left(&[20]);
    t.start(810);
    assert_eq!(t.sink.times, [20, 810]);
}

#[test]
fn departure_at_the_deadline_prevents_a_scheduled_recast_or_its_unconfirmed_retry() {
    for retry in [false, true] {
        let mut t = Trace::anchored();
        t.beacon(100, E::BiteDetected);
        let due = if retry {
            t.tick(200);
            t.tick(700);
            1400
        } else {
            700
        };
        t.queue(due - 550, 10);
        t.tick(due - 550);
        if !retry {
            t.tick(200);
        }
        t.queue(due - 250, 10);
        t.tick(due - 250);
        t.tick(due - 1);
        assert!(t.fishing.enabled());
        t.queue(due, 10);
        t.tick(due);
        t.left(if retry { &[20, 200, 700] } else { &[20, 200] });
    }
}

#[test]
fn departure_blocks_menu_and_focus_recovery() {
    for lose_focus in [false, true] {
        let mut t = Trace::anchored();
        t.beacon(100, E::BiteDetected);
        t.tick(200);
        t.queue(220, 9);
        t.tick(220);
        if lose_focus {
            t.focus(300, false);
        } else {
            t.beacon(300, E::MenuGate(Some(MenuSurface::Inventory)));
        }
        t.queue(550, 10);
        t.tick(700);
        assert!(t.fishing.enabled());
        t.queue(800, 11);
        if lose_focus {
            t.focus(800, true);
        } else {
            t.beacon(800, E::MenuGate(Some(MenuSurface::None)));
        }
        t.tick(800);
        t.left(&[20, 200]);
    }
}

#[test]
fn a_return_and_a_complete_departure_are_each_observed_inside_a_batch() {
    let mut t = Trace::anchored();
    for ms in [120, 300] {
        t.queue(ms, 9);
        t.tick(ms);
    }
    // An intermediate return to the boundary breaks the outside streak.
    t.queue(450, 8);
    t.queue(700, 10);
    t.tick(700);
    assert!(t.fishing.enabled());
    // The player returns after a complete departure in this second batch.
    // The last point alone cannot undo a stop or start a fresh cast.
    t.queue(800, 11);
    t.queue(1250, 12);
    t.queue(1350, 0);
    t.tick(1350);
    t.left(&[20]);
}

#[test]
fn departure_uses_a_sent_cast_and_never_the_return_to_waiting_after_a_bite_timeout() {
    // The initial confirmation had no position. Only a subsequent sent cast
    // can establish the missing anchor, never an unsolicited waiting signal.
    for sent in [false, true] {
        let mut t = Trace::new(true, Some(snapshot()));
        t.beacon(30, E::FishingStarted);
        t.beacon(100, E::BiteDetected);
        t.tick(200);
        t.queue(210, 0);
        if !sent {
            t.beacon(220, E::FishingStarted);
        }
        t.tick(700);
        if sent {
            t.beacon(710, E::FishingStarted);
        }
        for ms in [800, 1050, 1400] {
            t.queue(ms, 10);
            t.tick(ms);
        }
        if sent {
            t.left(&[20, 200, 700]);
        } else {
            assert_eq!(t.sink.times, [20, 200]);
            assert_eq!(t.fishing.state(), FishingState::Waiting);
            t.beacon(1410, E::SignalLost);
            assert_eq!(t.fishing.stop_reason(), Some(StopReason::SignalLost));
        }
    }
}

#[test]
fn departure_does_not_use_a_queued_position_after_world_or_signal_loss() {
    for loss in [E::SignalLost, E::World(WorldState::Unknown)] {
        let mut t = Trace::anchored();
        t.queue(100, 9);
        t.queue(300, 9);
        t.tick(300);
        t.queue(720, 10);
        let report = crate::pixelbus::PixelSampleReport {
            events: vec![loss],
            readings: None,
        };
        route_reader_safety_gate(loss, &t.input);
        t.pipeline
            .drain_before_report(&t.control, &mut t.fishing, 730, &report);
        t.route(710, loss);
        t.tick(730);
        assert_eq!(
            t.fishing.stop_reason(),
            Some(if loss == E::SignalLost {
                StopReason::SignalLost
            } else {
                StopReason::WorldUnavailable
            })
        );
    }
}

#[test]
fn departure_never_drops_a_queued_return_newer_than_the_drain_clock() {
    let mut t = Trace::anchored();
    t.queue(100, 9);
    t.queue(300, 9);
    t.queue(402, 0);
    t.tick(400);
    t.queue(700, 10);
    t.tick(700);
    assert!(t.fishing.enabled());
}

#[test]
fn departure_ignores_a_confirmation_captured_before_the_current_request() {
    let mut t = Trace::new(true, Some(snapshot()));
    t.queue(25, 0);
    t.drain(30);
    t.fishing.set_enabled(false, 40, &mut t.sink);
    t.start(50);
    t.route(35, E::FishingStarted);
    for ms in [100, 350, 700] {
        t.queue(ms, 9);
        t.tick(ms);
    }
    assert!(t.fishing.enabled());
}

#[test]
fn departure_keeps_the_original_spot_when_a_report_waits_for_the_worker() {
    let mut t = Trace::anchored();
    t.beacon(100, E::BiteDetected);
    t.tick(200);
    t.tick(700);
    // The recast confirmation was captured before the new position arrived.
    t.queue(750, 6);
    t.drain(760);
    t.route(710, E::FishingStarted);
    for ms in [800, 1100, 1400] {
        t.queue(ms, 10);
        t.tick(ms);
    }
    t.left(&[20, 200, 700]);
}

#[test]
fn departure_cannot_backfill_a_cast_with_a_late_delivery() {
    let mut t = Trace::new(true, Some(snapshot()));
    t.queue(31, 0); // The clock allowance maps this back to 30 ms.
    t.drain(50);
    t.route(30, E::FishingStarted);
    for ms in [100, 350, 700] {
        t.queue(ms, 9);
        t.tick(ms);
    }
    assert!(t.fishing.enabled());
}

#[test]
fn departure_rejects_regressing_worker_time_instead_of_skipping_a_return() {
    let mut t = Trace::anchored();
    for ms in [100, 300] {
        t.queue(ms, 9);
        t.tick(ms);
    }
    t.send(envelope("progress", json!({"next_cursor":t.cursor+1})), 301);
    t.feed
        .accept(
            position(t.cursor + 1, WALL + 301_000_000)
                .to_string()
                .as_bytes(),
            Receipt {
                ms: 301,
                wall_ns: WALL + 311_000_000,
            },
            Some(TARGET),
        )
        .unwrap();
    t.cursor += 2;
    t.tick(301);
    assert!(t.pipeline.local.view().get(Kind::Position, 301).is_none());
    t.queue(700, 9);
    t.tick(700);
    assert!(t.fishing.enabled());
}

#[test]
fn a_nearby_confirmed_recast_does_not_move_the_departure_anchor() {
    let mut t = Trace::anchored();
    t.beacon(100, E::BiteDetected);
    t.queue(150, 5);
    t.tick(200);
    t.tick(700);
    t.beacon(710, E::FishingStarted);
    for (ms, x) in [(800, 9), (1000, 10), (1400, 11)] {
        t.queue(ms, x);
        t.tick(ms);
    }
    t.left(&[20, 200, 700]);
}

#[derive(Clone, Copy, Debug)]
enum Delivery {
    Off,
    FeatureOff,
    Undeclared,
    Replay,
    Stale,
    Gap,
    Reconnect,
    OptOut,
}

fn fallback(case: Delivery) -> Vec<u64> {
    let mut context = snapshot();
    match case {
        Delivery::Undeclared => {
            for name in ["stream_context", "context_seq", "context_age_ns"] {
                context.as_object_mut().unwrap().remove(name);
            }
        }
        Delivery::Replay => context["stream_context"]["origin"] = json!("replay"),
        _ => {}
    }
    let connected = !matches!(case, Delivery::Off);
    let mut t = Trace::new(
        !matches!(case, Delivery::FeatureOff),
        connected.then_some(context),
    );
    if connected {
        t.queue(25, 0);
    }
    t.beacon(30, E::FishingStarted);
    if connected {
        t.queue(50, 9);
        t.queue(120, 10);
    }
    t.beacon(450, E::BiteDetected);
    t.tick(549);
    t.tick(550);
    match case {
        Delivery::Gap => {
            t.send(event(t.cursor, json!({"event_type":"gap"})), 600);
            t.cursor += 1;
            // A new declaration restores the producer, not the old spot.
            t.send(
                event(
                    t.cursor,
                    json!({"stream_context":declaration(),
                "observed_at_ns": WALL + 601_000_000}),
                ),
                601,
            );
            t.cursor += 1;
        }
        Delivery::Reconnect => {
            t.feed.rejoin(600);
            let mut reply = snapshot();
            reply["accepted_from_seq"] = json!(t.cursor);
            reply["next_seq"] = json!(t.cursor);
            t.send(reply, 601);
        }
        Delivery::OptOut => t.control.set_enabled(false),
        _ => {}
    }
    if connected && !matches!(case, Delivery::Stale | Delivery::OptOut) {
        t.queue(700, 11);
    }
    t.tick(1049);
    t.tick(1050);
    if matches!(case, Delivery::Stale) {
        t.feed.tick(1120, Some(TARGET));
        t.tick(1120);
        assert!(t.pipeline.local.view().get(Kind::Position, 1120).is_none());
    }
    // Even three fresh readings after recovery cannot replace a missed cast.
    if connected && !matches!(case, Delivery::OptOut) {
        for ms in [1150, 1400, 1730] {
            t.queue(ms, 12);
            t.tick(ms);
        }
    }
    if matches!(
        case,
        Delivery::Gap | Delivery::Reconnect | Delivery::Stale | Delivery::FeatureOff
    ) {
        assert_eq!(t.control.status(), Status::Live, "{case:?}");
    }
    t.tick(1749);
    t.tick(1750);
    assert_eq!(t.fishing.state(), FishingState::Armed, "{case:?}");
    t.sink.times
}

#[test]
fn departure_opt_out_and_unavailable_evidence_match_standalone_interact_times() {
    let standalone = fallback(Delivery::Off);
    assert_eq!(standalone, [20, 550, 1050, 1750]);
    for case in [
        Delivery::FeatureOff,
        Delivery::Undeclared,
        Delivery::Replay,
        Delivery::Stale,
        Delivery::Gap,
        Delivery::Reconnect,
        Delivery::OptOut,
    ] {
        assert_eq!(fallback(case), standalone, "{case:?}");
    }
}
