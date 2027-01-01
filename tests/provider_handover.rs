//! Compare standalone and dual-provider traces on the same virtual clock.
use eso_weave::automation::{Automation, Descriptor, Registry, Request, Trigger, View};
use eso_weave::fishing::{
    DetectorEvent, FishingConfig, FishingController, FishingState, MockFishingSink,
};
use eso_weave::game::observations::{
    Fact, Kind, Observations, Rule, Session, Source, Stamp, Update,
};
use eso_weave::input::{
    BindingTable, InputEngine, Key, KeyboardControl, ModifierSet, NativeAction, NativeBindingSet,
    NativeBindingState, NativeChord, NativeControl, Transition,
};
use eso_weave::pixelbus::{
    LifeState, QuickslotClassification, QuickslotPotionAvailability, QuickslotState, ResourceLevel,
    ResourceSet, SlotCooldown, TravelState, UltimateTelemetry, WorldState,
};
use eso_weave::potion::{
    AutoPotionConfig, AutoPotionController, AutoPotionState, BlockReason, MockAutoPotionSink,
    PotionReadings, ResourceWatch,
};
use std::sync::mpsc::{channel, Sender};

const OTHER: Source = Source::Adapter("fixture");

struct Probe(Sender<(u64, Source, bool, bool)>);

impl Automation for Probe {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "handover-probe",
            required: &[Kind::Resources],
            optional: &[Kind::Speed],
            events: &[],
            timer: true,
        }
    }

    fn decide(&mut self, view: View<'_>, _: Trigger) -> Option<Request> {
        self.0
            .send((
                view.now_ms,
                view.get(Kind::Resources)?.stamp.source,
                view.get(Kind::Speed).is_some(),
                view.pending_recast.is_some(),
            ))
            .unwrap();
        // Offer the operation once, before optional evidence disappears.
        (view.now_ms == 13).then_some(Request::Recast { until_ms: 22 })
    }

    fn reset(&mut self) {}
}

fn trace(connected: bool) -> Vec<(u64, Key, Transition)> {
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
    let mut registry = Registry::new(input.fishing_gates());
    let (tx, rx) = channel();

    let session = Session {
        game: 1,
        player: Some(7),
    };
    let mut facts = Observations::new(session, 100);
    facts.start(Source::Beacon, 1);
    if connected {
        assert!(registry.register(Probe(tx), true));
        facts.start(OTHER, 1);
        facts.set_rule(
            Kind::Resources,
            Rule {
                sources: &[OTHER, Source::Beacon],
                max_age_ms: 100,
                min_confidence: 100,
            },
        );
        facts.set_rule(
            Kind::Speed,
            Rule {
                sources: &[OTHER],
                max_age_ms: 100,
                min_confidence: 100,
            },
        );
    }

    let mut fishing = FishingController::new(FishingConfig {
        reel_delay_ms: 10,
        recast_delay_ms: 10,
        ..FishingConfig::default()
    });
    let mut interact = MockFishingSink::new();
    fishing.set_game_environment(true, true, 0, &mut interact);
    fishing.set_life_state(LifeState::Alive);
    fishing.set_world_state(WorldState::Active);
    fishing.set_travel_state(TravelState::Inactive);
    fishing.set_gated(false, 0, &mut interact);
    fishing.set_enabled(true, 0, &mut interact);

    let mut potion = AutoPotionController::new(AutoPotionConfig {
        health: ResourceWatch {
            enabled: true,
            threshold: 50,
        },
        retry_interval_ms: 30,
        ..AutoPotionConfig::default()
    });
    let mut quickslot = MockAutoPotionSink::new();
    potion.set_game_active(true);
    potion.set_focused(true);
    potion.on_heartbeat();
    potion.set_gated(false);
    potion.set_life_state(LifeState::Alive);
    potion.set_world_state(WorldState::Active);
    potion.set_travel_state(TravelState::Inactive);
    potion.set_enabled(true);

    let low = Update::Fact(Fact::Resources(ResourceSet {
        health: ResourceLevel::Percent(10),
        ..ResourceSet::new_unknown()
    }));
    let mut presses = Vec::new();
    for now in 0..=30 {
        let mut publish = |source, order, update| {
            let stamp = Stamp {
                session,
                source,
                order,
                run: 1,
                observed_ms: now,
                confidence: 100,
            };
            assert!(
                facts.publish(stamp, update, now).is_none(),
                "facts cannot produce a fishing event"
            );
        };
        match now {
            0 => {
                publish(Source::Beacon, 1, low);
                if connected {
                    publish(OTHER, 1, low);
                    publish(OTHER, 2, Update::Fact(Fact::Speed(0)));
                }
            }
            1 | 27 => fishing.on_event(DetectorEvent::FishingStarted, now, &mut interact),
            2 => fishing.on_event(DetectorEvent::BiteDetected, now, &mut interact),
            21 if connected => publish(OTHER, 3, Update::Invalidate(Kind::Speed)),
            // The recast was sent at 22. ESO has yet to confirm it.
            23 if connected => publish(OTHER, 4, Update::Invalidate(Kind::Resources)),
            24 if connected => publish(OTHER, 5, low),
            _ => {}
        }
        registry.tick(&facts, &mut fishing, now, &mut interact);
        if connected {
            let source = if now == 23 { Source::Beacon } else { OTHER };
            assert_eq!(
                rx.try_recv().unwrap(),
                (now, source, now < 21, (13..=22).contains(&now))
            );
        }
        let Fact::Resources(resources) = facts.get(Kind::Resources, now).unwrap().value else {
            unreachable!()
        };
        let state = potion.tick(
            PotionReadings {
                resources,
                ultimate: UltimateTelemetry::new_unknown(),
                quickslot: QuickslotState {
                    classification: QuickslotClassification::Potion(
                        QuickslotPotionAvailability::Usable,
                    ),
                    cooldown: SlotCooldown::Ready,
                    item_id: None,
                },
            },
            now,
            &mut quickslot,
        );
        if (1..30).contains(&now) {
            assert_eq!(state, AutoPotionState::Blocked(BlockReason::RetryInterval));
        }
        for (key, edge) in interact.ops.drain(..).chain(quickslot.ops.drain(..)) {
            presses.push((now, key, edge));
        }
    }
    assert_eq!(fishing.state(), FishingState::Waiting);
    presses
}

#[test]
fn handover_before_cast_confirmation_preserves_every_press_and_retry_deadline() {
    let standalone = trace(false);
    let expected: Vec<_> = [
        (0, Key::E),
        (0, Key::Q),
        (12, Key::E),
        (22, Key::E),
        (30, Key::Q),
    ]
    .into_iter()
    .flat_map(|(now, key)| [(now, key, Transition::Down), (now, key, Transition::Up)])
    .collect();
    assert_eq!(standalone, expected);
    assert_eq!(trace(true), standalone);
}
