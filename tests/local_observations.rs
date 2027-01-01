use eso_weave::game::observations::local::LocalObservations;
use eso_weave::game::observations::{Fact, Kind, Pulse, Source};
use eso_weave::game::{FocusObservation, GameRuntime, Presence, ProcessObservation};
use eso_weave::pixelbus::{
    BlockSamples, FishingSignal, LifeState, MenuSurface, PixelBusEvent, PixelBusReader,
    ReaderConfig, Rgb,
};

fn process(game: Presence, focus: FocusObservation) -> ProcessObservation {
    ProcessObservation {
        game,
        launcher: Presence::Absent,
        focus,
    }
}

fn active() -> LocalObservations {
    let mut local = LocalObservations::new(100);
    local.processes(process(Presence::Present, FocusObservation::Focused), 0);
    local
}

fn waiting() -> BlockSamples {
    BlockSamples {
        status: Some(Rgb::new(255, 0, 255)),
        fishing: Some(Rgb::new(0, 128, 255)),
        latency: Some(Rgb::new(25, 0xA5, 230)),
        weapon: Some(Rgb::new(0x12, 0x5A, 1)),
        life: Some(Rgb::new(0x20, 0x89, 0xDF)),
        menu: Some(Rgb::new(0, 0xD2, 255)),
        ..Default::default()
    }
}

fn sample(
    local: &mut LocalObservations,
    reader: &mut PixelBusReader,
    blocks: BlockSamples,
    now: u64,
) -> Vec<Pulse> {
    let report = reader.observe_report(blocks, now);
    let pulses = report
        .events
        .into_iter()
        .filter_map(|event| local.event(event, now).map(|o| o.pulse))
        .collect();
    if let Some(readings) = report.readings {
        local.refresh(readings);
    }
    pulses
}

#[test]
fn only_fishing_edges_emit_pulses_and_each_has_its_current_fact() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut local = active();
    let mut blocks = waiting();
    for (now, color, signal, pulse) in [
        (
            1,
            blocks.fishing,
            FishingSignal::Waiting,
            Pulse::FishingStarted,
        ),
        (
            2,
            Some(Rgb::new(0, 255, 0)),
            FishingSignal::Bite,
            Pulse::BiteDetected,
        ),
        (3, None, FishingSignal::None, Pulse::FishingStopped),
    ] {
        blocks.fishing = color;
        let report = reader.observe_report(blocks, now);
        let mut events = report
            .events
            .into_iter()
            .filter_map(|e| local.event(e, now));
        let occurrence = events.next().unwrap();
        assert_eq!(events.next(), None);
        assert_eq!(occurrence.pulse, pulse);
        let current = local.view().get(Kind::Fishing, now).unwrap();
        assert_eq!(current.value, Fact::Fishing(signal));
        assert_eq!(current.stamp.source, Source::Beacon);
        assert_eq!(occurrence.stamp.order, current.stamp.order + 1);
        local.refresh(report.readings.unwrap());
        assert_eq!(
            local.view().get(Kind::Fishing, now).unwrap().since,
            current.since
        );
    }
}

#[test]
fn refreshes_renew_unchanged_decodes_but_never_held_or_missing_values() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut local = active();
    assert_eq!(
        sample(&mut local, &mut reader, waiting(), 1),
        [Pulse::FishingStarted]
    );
    let initial = local.view().get(Kind::Menu, 1).unwrap();
    assert_eq!(initial.value, Fact::Menu(MenuSurface::None));
    assert!(sample(&mut local, &mut reader, waiting(), 90).is_empty());
    let renewed = local.view().get(Kind::Menu, 102).unwrap();
    assert_eq!(renewed.since, initial.since);
    assert_eq!(renewed.stamp.observed_ms, 90);
    assert!(local.view().get(Kind::Weapon, 102).is_some());
    assert_eq!(
        local.view().get(Kind::Latency, 102).unwrap().value,
        Fact::Latency(100)
    );
    let invalid = BlockSamples {
        weapon: None,
        latency: None,
        menu: None,
        life: None,
        ..waiting()
    };
    assert!(sample(&mut local, &mut reader, invalid, 110).is_empty());
    for kind in [Kind::Weapon, Kind::Latency, Kind::Menu, Kind::Life] {
        assert_eq!(local.view().get(kind, 110), None);
    }
    local.event(PixelBusEvent::Heartbeat, 120);
    local.set_timeout(20);
    assert!(local.view().get(Kind::Fishing, 130).is_some());
    assert_eq!(local.view().get(Kind::Fishing, 131), None);
    assert!(local.view().get(Kind::Focus, 131).is_some());
}

#[test]
fn loss_and_runtime_transitions_clear_only_their_own_evidence() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut local = active();
    let session = local.view().session();
    assert_eq!(session.player, None);
    sample(&mut local, &mut reader, waiting(), 1);
    local.processes(process(Presence::Present, FocusObservation::Unfocused), 2);
    assert_eq!(
        local.view().get(Kind::Focus, 2).unwrap().value,
        Fact::Focus(FocusObservation::Unfocused)
    );
    assert_eq!(local.view().session(), session);
    assert!(local.view().get(Kind::Life, 2).is_some());
    assert_eq!(local.event(PixelBusEvent::SignalLost, 3), None);
    assert!(local.view().get(Kind::Focus, 3).is_some());
    assert_eq!(local.view().get(Kind::Life, 3), None);
    assert!(sample(&mut local, &mut reader, waiting(), 4).is_empty());
    assert!(local.view().get(Kind::Life, 4).is_some());

    local.processes(process(Presence::Absent, FocusObservation::Focused), 5);
    let stopped = local.view().session();
    assert_ne!(stopped, session);
    assert_eq!(
        local.view().get(Kind::Runtime, 5).unwrap().value,
        Fact::Runtime(GameRuntime::Inactive)
    );
    assert_eq!(local.view().get(Kind::Focus, 5), None);
    assert_eq!(local.view().get(Kind::Life, 5), None);
    assert_eq!(local.event(PixelBusEvent::FishingStarted, 6), None);
    assert!(sample(&mut local, &mut reader, waiting(), 7).is_empty());
    assert_eq!(local.view().get(Kind::Life, 7), None);
    local.processes(process(Presence::Present, FocusObservation::Focused), 8);
    assert_ne!(local.view().session(), stopped);
    assert_eq!(local.view().get(Kind::Fishing, 8), None);
}

#[test]
fn recovering_sample_never_presents_alive_to_an_earlier_cast() {
    let mut local = active();
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let dead = BlockSamples {
        life: Some(Rgb::new(0x80, 0x89, 0x7F)),
        fishing: None,
        ..waiting()
    };
    sample(&mut local, &mut reader, dead, 1);
    let report = reader.observe_report(waiting(), 2);
    let mut pulses = 0;
    for event in report.events {
        if let Some(cast) = local.event(event, 2) {
            assert_eq!(cast.pulse, Pulse::FishingStarted);
            assert_eq!(
                local.view().get(Kind::Life, 2).unwrap().value,
                Fact::Life(LifeState::Dead)
            );
            pulses += 1;
        }
    }
    assert_eq!(pulses, 1);
    local.refresh(report.readings.unwrap());
    assert_eq!(
        local.view().get(Kind::Life, 2).unwrap().value,
        Fact::Life(LifeState::Alive)
    );
    assert_eq!(
        sample(&mut local, &mut reader, waiting(), 3),
        [Pulse::FishingStarted]
    );
    assert!(sample(&mut local, &mut reader, waiting(), 4).is_empty());
}

#[test]
fn old_report_cannot_reestablish_readings_after_signal_loss_or_restart() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut local = active();
    let old = reader.observe_report(waiting(), 1).readings.unwrap();
    local.refresh(old);
    local.event(PixelBusEvent::SignalLost, 2);
    local.refresh(old);
    assert_eq!(local.view().get(Kind::Life, 2), None);
    local.processes(process(Presence::Absent, FocusObservation::Unknown), 3);
    local.processes(process(Presence::Present, FocusObservation::Focused), 4);
    local.refresh(old);
    assert_eq!(local.view().get(Kind::Life, 4), None);
}

#[test]
fn configuration_invalidations_withdraw_facts_without_synthesizing_edges() {
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let mut local = active();
    sample(&mut local, &mut reader, waiting(), 1);
    local.invalidate_fishing(2);
    assert_eq!(local.view().get(Kind::Fishing, 2), None);
    assert!(local.view().get(Kind::Life, 2).is_some());
    local.invalidate_beacon();
    assert_eq!(local.view().get(Kind::Life, 2), None);
    assert!(local.view().get(Kind::Focus, 2).is_some());
    assert!(sample(&mut local, &mut reader, waiting(), 3).is_empty());
    assert_eq!(
        local.view().get(Kind::Fishing, 3).unwrap().value,
        Fact::Fishing(FishingSignal::Waiting)
    );
}

#[test]
fn a_cast_after_a_sampling_gap_sees_only_the_current_preceding_facts() {
    use eso_weave::app::routing::{route_reader_safety_gate, ReaderPipeline};
    use eso_weave::automation::{Automation, Descriptor, Request, Trigger, View};
    use eso_weave::fishing::{FishingConfig, FishingController, MockFishingSink};
    use eso_weave::game::GameState;
    use eso_weave::input::{BindingTable, InputEngine};
    use eso_weave::potion::{AutoPotionConfig, AutoPotionController};
    use eso_weave::weave::{WeaveConfig, WeaveEngine};
    use std::sync::mpsc::{channel, Sender};

    struct CastProbe(Sender<u64>);
    impl Automation for CastProbe {
        fn descriptor(&self) -> Descriptor {
            Descriptor {
                id: "cast-before-latency",
                required: &[
                    Kind::Life,
                    Kind::World,
                    Kind::Dodge,
                    Kind::Travel,
                    Kind::Menu,
                ],
                optional: &[Kind::Latency],
                events: &[Pulse::FishingStarted],
                timer: false,
            }
        }
        fn decide(&mut self, view: View<'_>, _: Trigger) -> Option<Request> {
            for &kind in self.descriptor().required {
                assert_eq!(view.get(kind).unwrap().stamp.observed_ms, view.now_ms);
            }
            // Latency follows the fishing edge, even when the same frame decoded it.
            if view.now_ms == 102 {
                assert!(view.get(Kind::Latency).is_none());
            }
            self.0.send(view.now_ms).unwrap();
            None
        }
        fn reset(&mut self) {}
    }

    let (input, _rx) = InputEngine::new(BindingTable::default(), 4);
    input.set_game_active(true);
    input.set_focused(true);
    let mut pipeline = ReaderPipeline::new(100, &input);
    pipeline
        .local
        .processes(process(Presence::Present, FocusObservation::Focused), 0);
    let (tx, rx) = channel();
    assert!(pipeline.features.register(CastProbe(tx), true));
    let mut reader = PixelBusReader::new(ReaderConfig::default());
    let game = GameState::default();
    let mut weave = WeaveEngine::new(WeaveConfig::default());
    let mut fishing = FishingController::new(FishingConfig::default());
    let mut potion = AutoPotionController::new(AutoPotionConfig::default());
    let mut sink = MockFishingSink::new();
    let cast = BlockSamples {
        world: Some(Rgb::new(0xE0, 0xCC, 0x1F)),
        roll_dodge: Some(Rgb::new(0x80, 0xF9, 0x7F)),
        travel: Some(Rgb::new(0x80, 0x13, 0x7F)),
        ..waiting()
    };
    let idle = BlockSamples {
        fishing: None,
        ..cast
    };
    let dead = BlockSamples {
        life: Some(Rgb::new(0x80, 0x89, 0x7F)),
        ..idle
    };
    let mut capture = |blocks, now| {
        let report = reader.observe_report(blocks, now);
        for &event in &report.events {
            route_reader_safety_gate(event, &input);
        }
        pipeline.route_report(
            report,
            &game,
            &mut weave,
            &mut fishing,
            &mut potion,
            &input,
            now,
            &mut sink,
        );
    };
    capture(idle, 1);
    capture(cast, 102);
    capture(cast, 103);
    assert_eq!(rx.try_iter().collect::<Vec<_>>(), [102]);
    capture(dead, 104);
    capture(cast, 105); // Alive is deliberately last in the recovery frame.
    assert!(rx.try_recv().is_err());
    capture(cast, 106);
    assert_eq!(rx.try_iter().collect::<Vec<_>>(), [106]);
}
