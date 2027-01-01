use eso_weave::automation::{Automation, Descriptor, Registry, Request, Trigger, View};
use eso_weave::fishing::{DetectorEvent, FishingConfig, FishingController, MockFishingSink};
use eso_weave::game::observations::*;
use eso_weave::input::{
    BindingTable, InputEngine, KeyboardControl, ModifierSet, NativeAction, NativeBindingSet,
    NativeBindingState, NativeChord, NativeControl,
};
use eso_weave::pixelbus::{LifeState, MovementSignal, TravelState, WorldState};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

const SESSION: Session = Session {
    game: 1,
    player: Some(4),
};

struct TestFeature {
    id: &'static str,
    request: Request,
    resets: Arc<AtomicUsize>,
    timer: bool,
}

impl Automation for TestFeature {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: self.id,
            required: &[Kind::Movement],
            optional: &[Kind::Speed],
            events: &[Pulse::FishingStarted],
            timer: self.timer,
        }
    }
    fn decide(&mut self, view: View<'_>, trigger: Trigger) -> Option<Request> {
        assert_eq!(
            view.get(Kind::Movement)?.value,
            Fact::Movement(MovementSignal::OnFoot)
        );
        assert!(view.get(Kind::Speed).is_none());
        match trigger {
            Trigger::Timer if self.timer => Some(self.request),
            Trigger::Event(e) if e.pulse == Pulse::FishingStarted => Some(self.request),
            _ => None,
        }
    }
    fn reset(&mut self) {
        self.resets.fetch_add(1, Ordering::Relaxed);
    }
}

struct Fixture {
    input: InputEngine,
    registry: Registry,
    fishing: FishingController,
    sink: MockFishingSink,
    facts: Observations,
    due: u64,
    resets: Arc<AtomicUsize>,
}

impl Fixture {
    fn new() -> Self {
        let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
        input.set_game_active(true);
        input.set_focused(true);
        input.set_menu_gated(false);
        input.set_life_gated(false);
        input.set_world_gated(false);
        input.set_travel_gated(false);
        let mut bindings = NativeBindingSet::new_unavailable();
        bindings.set(
            NativeAction::Interact,
            NativeBindingState::Valid(NativeChord {
                primary: NativeControl::Keyboard(KeyboardControl::E),
                modifiers: ModifierSet::EMPTY,
            }),
        );
        input.set_native_bindings(bindings);
        let mut sink = MockFishingSink::new();
        let cfg = FishingConfig::default();
        let mut fishing = FishingController::new(cfg);
        fishing.set_game_environment(true, true, 0, &mut sink);
        fishing.set_life_state(LifeState::Alive);
        fishing.set_world_state(WorldState::Active);
        fishing.set_travel_state(TravelState::Inactive);
        fishing.set_gated(false, 0, &mut sink);
        fishing.set_enabled(true, 0, &mut sink);
        fishing.on_event(DetectorEvent::FishingStarted, 10, &mut sink);
        fishing.on_event(DetectorEvent::BiteDetected, 20, &mut sink);
        let reel = 20 + u64::from(cfg.reel_delay_ms);
        fishing.tick(reel, &mut sink);
        sink.clear();
        let due = reel + u64::from(cfg.recast_delay_ms);
        let mut facts = Observations::new(SESSION, 20);
        facts.start(Source::Beacon, 1);
        facts.publish(
            stamp(1, due - 2),
            Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
            due - 2,
        );
        let registry = Registry::new(input.fishing_gates());
        Self {
            input,
            registry,
            fishing,
            sink,
            facts,
            due,
            resets: Arc::default(),
        }
    }

    fn register(&mut self, id: &'static str, request: Request, timer: bool) -> bool {
        self.registry.register(
            TestFeature {
                id,
                request,
                timer,
                resets: self.resets.clone(),
            },
            true,
        )
    }

    fn arm(&mut self) {
        let now = self.due - 1;
        let event = self
            .facts
            .publish(stamp(2, now), Update::Event(Pulse::FishingStarted), now)
            .unwrap();
        self.registry.event(event, &self.facts, &self.fishing, now);
    }

    fn tick(&mut self, now: u64) {
        self.registry
            .tick(&self.facts, &mut self.fishing, now, &mut self.sink);
    }
}

fn stamp(order: u64, observed_ms: u64) -> Stamp {
    Stamp {
        session: SESSION,
        source: Source::Beacon,
        run: 1,
        order,
        observed_ms,
        confidence: 100,
    }
}

#[test]
fn two_features_share_one_operation_and_optional_loss_preserves_base_timing() {
    let mut f = Fixture::new();
    let recast = Request::Recast { until_ms: f.due };
    assert!(f.register("one", recast, false));
    assert!(!f.register("one", recast, true));
    assert!(f.register("two", recast, true));
    f.arm();
    f.tick(f.due - 1);
    assert!(f.sink.ops.is_empty());
    f.tick(f.due);
    assert_eq!(f.sink.ops.len(), 2);
    assert!(f.fishing.pending_recast_id().is_none());
    f.tick(f.due + 1);
    assert_eq!(f.sink.ops.len(), 2);
}

#[test]
fn cancellation_wins_in_either_registration_order_without_restarting_the_session() {
    for reverse in [true, false] {
        let mut f = Fixture::new();
        let mut requests = [
            ("a", Request::Recast { until_ms: f.due }),
            ("b", Request::CancelRecast { until_ms: f.due }),
        ];
        if reverse {
            requests.reverse();
        }
        for (id, request) in requests {
            f.register(id, request, false);
        }
        f.arm();
        f.tick(f.due);
        assert!(f.sink.ops.is_empty());
        assert!(!f.fishing.enabled());
    }
}

#[test]
fn stale_cancellation_is_dropped_without_cancelling_an_independent_base_recast() {
    for case in 0..9 {
        let mut f = Fixture::new();
        f.register(
            "test",
            Request::CancelRecast {
                until_ms: if case == 0 { f.due - 1 } else { f.due },
            },
            false,
        );
        f.arm();
        match case {
            0 => {}
            1 => {
                f.registry.set_enabled("test", false);
                f.registry.set_enabled("test", true);
            }
            2 => {
                f.input.set_focused(false);
                f.input.set_focused(true);
            }
            3 => {
                f.facts.reset(Session { game: 2, ..SESSION });
            }
            4 => {
                f.facts
                    .publish(stamp(3, f.due), Update::Invalidate(Kind::Movement), f.due);
            }
            5 => {
                f.facts
                    .publish(stamp(3, f.due), Update::Invalidate(Kind::Movement), f.due);
                f.facts.publish(
                    stamp(4, f.due),
                    Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
                    f.due,
                );
            }
            6 => f
                .input
                .set_native_bindings(NativeBindingSet::new_unavailable()),
            7 => {
                f.input.set_suspended(true);
                f.input.set_suspended(false);
                f.input.set_world_gated(false);
                f.input.set_travel_gated(false);
            }
            _ => {
                f.input.set_menu_gated(true);
                f.input.set_menu_gated(false);
            }
        }
        f.tick(f.due);
        // The mock base sink is independent of external gates. Only the test
        // feature's attempted cancellation must be suppressed here.
        assert_eq!(f.sink.ops.len(), 2, "case {case}");
        assert!(f.fishing.enabled());
        if case == 1 {
            assert!(f.resets.load(Ordering::Relaxed) > 0);
        }
    }
}

#[test]
fn a_closed_gate_at_event_time_cannot_replay_the_request_after_recovery() {
    let mut f = Fixture::new();
    f.register("test", Request::CancelRecast { until_ms: f.due }, false);
    f.input.set_life_gated(true);
    f.arm();
    f.input.set_life_gated(false);
    f.tick(f.due);
    assert_eq!(f.sink.ops.len(), 2);
}

#[test]
fn worker_routes_in_sample_order_and_potion_never_uses_retained_presentation_values() {
    use eso_weave::app::routing::ReaderPipeline;
    use eso_weave::game::{FocusObservation, GameState, Presence, ProcessObservation};
    use eso_weave::pixelbus::{PixelBusEvent as E, ResourceLevel, ResourceSet};
    use eso_weave::potion::{AutoPotionConfig, AutoPotionController};
    use eso_weave::weave::{WeaveConfig, WeaveEngine};
    let mut f = Fixture::new();
    let mut pipeline = ReaderPipeline::new(30, &f.input);
    pipeline.local.processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Focused,
        },
        0,
    );
    let game = GameState::default();
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut potion = AutoPotionController::new(AutoPotionConfig::default());
    let mut resources = ResourceSet::new_unknown();
    resources.health = ResourceLevel::Percent(34);
    let events = [
        E::Resources(resources),
        E::Life(LifeState::Dead),
        E::FishingStarted,
        E::Life(LifeState::Alive),
    ];
    for event in events {
        eso_weave::app::route_reader_safety_gate(event, &f.input);
    }
    for event in events {
        pipeline.route(
            event,
            &game,
            &mut weave,
            &mut f.fishing,
            &mut potion,
            &f.input,
            3,
            &mut f.sink,
        );
        if event == E::FishingStarted {
            assert_eq!(
                pipeline.local.view().get(Kind::Life, 3).unwrap().value,
                Fact::Life(LifeState::Dead)
            );
            assert!(f.input.is_life_gated());
        }
    }
    assert!(!f.input.is_life_gated());
    assert_eq!(pipeline.potion_readings(33).resources, resources);
    assert_eq!(
        pipeline.potion_readings(34).resources,
        ResourceSet::new_unknown()
    );
    assert_eq!(weave.resources(), resources);
    assert!(f.sink.ops.is_empty());
}

#[test]
fn a_copied_occurrence_cannot_cross_a_gate_or_replacement_run() {
    for mode in ["gate", "run", "old"] {
        let mut f = Fixture::new();
        f.register("test", Request::CancelRecast { until_ms: f.due }, false);
        let now = f.due - 1;
        let event = f
            .facts
            .publish(stamp(2, now), Update::Event(Pulse::FishingStarted), now)
            .unwrap();
        match mode {
            "gate" => {
                f.input.set_menu_gated(true);
                f.registry.event(event, &f.facts, &f.fishing, now);
                f.input.set_menu_gated(false);
            }
            "run" => {
                f.facts.start(Source::Beacon, 2);
                f.facts.publish(
                    Stamp {
                        run: 2,
                        ..stamp(1, now)
                    },
                    Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
                    now,
                );
            }
            _ => {
                f.facts.publish(
                    stamp(3, now),
                    Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
                    now,
                );
            }
        }
        f.registry.event(event, &f.facts, &f.fishing, now);
        f.tick(f.due);
        assert!(f.fishing.enabled(), "replayed after {mode}");
    }
}

#[test]
fn read_only_feature_can_observe_without_an_interact_binding() {
    let mut f = Fixture::new();
    f.input
        .set_native_bindings(NativeBindingSet::new_unavailable());
    f.register("observer", Request::CancelRecast { until_ms: f.due }, true);
    f.tick(f.due);
    f.registry.set_enabled("observer", false);
    assert_eq!(f.resets.load(Ordering::Relaxed), 1);
    assert!(f.fishing.enabled());
}

#[test]
fn changed_controller_settings_reset_feature_state_before_another_decision() {
    let mut f = Fixture::new();
    f.register("settings", Request::CancelRecast { until_ms: f.due }, false);
    f.arm();
    let mut cfg = FishingConfig::default();
    cfg.reel_delay_ms += 1;
    f.fishing.apply_config(cfg);
    f.tick(f.due);
    assert_eq!(f.resets.load(Ordering::Relaxed), 1);
    assert!(f.sink.ops.is_empty());
}

#[test]
fn real_worker_order_cancels_only_an_unsent_recast_and_respects_manual_confirmation() {
    use eso_weave::app::routing::ReaderPipeline;
    use eso_weave::game::{FocusObservation, GameState, Presence, ProcessObservation};
    use eso_weave::pixelbus::PixelBusEvent as E;
    use eso_weave::potion::{AutoPotionConfig, AutoPotionController};
    use eso_weave::weave::{WeaveConfig, WeaveEngine};
    for manual in [false, true] {
        let mut f = Fixture::new();
        let mut pipeline = ReaderPipeline::new(50, &f.input);
        pipeline.local.processes(
            ProcessObservation {
                game: Presence::Present,
                launcher: Presence::Absent,
                focus: FocusObservation::Focused,
            },
            0,
        );
        let game = GameState::default();
        let mut weave = WeaveEngine::new(WeaveConfig::default());
        let mut potion = AutoPotionController::new(AutoPotionConfig::default());
        let mut events = vec![E::Movement(MovementSignal::OnFoot), E::BiteDetected];
        if manual {
            events.push(E::FishingStarted);
        }
        let decision = TestFeature {
            id: "worker",
            request: Request::CancelRecast { until_ms: f.due },
            resets: f.resets.clone(),
            timer: true,
        };
        pipeline.features.register(decision, true);
        for event in events {
            pipeline.route(
                event,
                &game,
                &mut weave,
                &mut f.fishing,
                &mut potion,
                &f.input,
                f.due - 1,
                &mut f.sink,
            );
        }
        pipeline
            .features
            .tick(pipeline.local.view(), &mut f.fishing, f.due, &mut f.sink);
        assert_eq!(f.fishing.enabled(), manual);
        assert!(f.sink.ops.is_empty());
    }
}
