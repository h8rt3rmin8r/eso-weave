use eso_weave::game::observations::*;
use eso_weave::pixelbus::MovementSignal;

const FIRST: Source = Source::Adapter("first");
const SECOND: Source = Source::Adapter("second");
const SESSION: Session = Session {
    game: 7,
    player: Some(5),
};

fn frame() -> Observations {
    let mut obs = Observations::new(SESSION, 100);
    obs.set_rule(
        Kind::Speed,
        Rule {
            sources: &[FIRST, SECOND],
            max_age_ms: 10,
            min_confidence: 90,
        },
    );
    obs.start(FIRST, 1);
    obs.start(SECOND, 1);
    obs
}

fn stamp(source: Source, order: u64, time: u64) -> Stamp {
    Stamp {
        session: SESSION,
        source,
        run: 1,
        order,
        observed_ms: time,
        confidence: 100,
    }
}

fn speed(n: u32) -> Update {
    Update::Fact(Fact::Speed(n))
}

#[test]
fn priority_is_per_meaning_and_refresh_is_independent_of_change() {
    let mut obs = frame();
    assert_eq!(obs.publish(stamp(FIRST, 1, 0), speed(7), 0), None);
    obs.publish(stamp(SECOND, 1, 1), speed(8), 1);
    obs.publish(stamp(SECOND, 2, 4), speed(8), 4);
    assert_eq!(obs.get(Kind::Speed, 10).unwrap().value, Fact::Speed(7));
    let fallback = obs.get(Kind::Speed, 11).unwrap();
    assert_eq!(fallback.value, Fact::Speed(8));
    assert_eq!(fallback.stamp, stamp(SECOND, 2, 4));
    assert!(obs.get(Kind::Movement, 11).is_none());
    assert_eq!(obs.publish(stamp(FIRST, 2, 12), speed(9), 12), None);
    assert_eq!(obs.get(Kind::Speed, 12).unwrap().stamp.source, FIRST);
    obs.publish(stamp(FIRST, 3, 13), Update::Invalidate(Kind::Speed), 13);
    assert_eq!(obs.get(Kind::Speed, 14).unwrap().stamp.source, SECOND);
    assert!(obs.get(Kind::Speed, 15).is_none());
}

#[test]
fn mismatched_identity_history_and_an_old_run_cannot_replace_a_live_value() {
    let mut obs = frame();
    obs.publish(stamp(FIRST, 1, 10), speed(10), 10);
    for session in [
        Session {
            player: None,
            ..SESSION
        },
        Session {
            player: Some(6),
            ..SESSION
        },
        Session { game: 8, ..SESSION },
    ] {
        obs.publish(
            Stamp {
                session,
                ..stamp(FIRST, 2, 11)
            },
            speed(11),
            11,
        );
    }
    obs.publish(stamp(FIRST, 2, 11), Update::History, 11);
    obs.publish(stamp(FIRST, 1, 11), speed(11), 11);
    assert_eq!(obs.get(Kind::Speed, 11).unwrap().value, Fact::Speed(10));
    obs.start(FIRST, 2);
    obs.publish(stamp(FIRST, 3, 12), speed(12), 12);
    assert!(obs.get(Kind::Speed, 12).is_none());
    obs.publish(
        Stamp {
            run: 2,
            ..stamp(FIRST, 1, 12)
        },
        speed(5),
        12,
    );
    assert_eq!(obs.get(Kind::Speed, 12).unwrap().value, Fact::Speed(5));
    obs.reset(Session { game: 8, ..SESSION });
    assert!(obs.get(Kind::Speed, 12).is_none());
}

#[test]
fn bad_evidence_cannot_turn_into_a_future_trigger() {
    let mut obs = frame();
    obs.publish(stamp(FIRST, 1, 0), speed(1), 12);
    assert!(obs.get(Kind::Speed, 12).is_none());
    obs.publish(
        Stamp {
            confidence: 70,
            ..stamp(FIRST, 2, 13)
        },
        speed(1),
        13,
    );
    obs.publish(stamp(FIRST, 3, 99), speed(1), 14);
    assert!(obs.get(Kind::Speed, 15).is_none());
    obs.publish(stamp(FIRST, 4, 15), speed(5), 15);
    obs.publish(stamp(FIRST, 6, 16), Update::History, 16);
    assert_eq!(obs.get(Kind::Speed, 16).unwrap().value, Fact::Speed(5));
    obs.publish(stamp(FIRST, 7, 17), Update::Invalidate(Kind::Movement), 17);
    assert!(obs.get(Kind::Speed, 17).is_none());
}

#[test]
fn only_new_live_events_are_delivered_and_a_gap_requires_a_baseline() {
    let mut obs = frame();
    obs.start(Source::Beacon, 1);
    let b = |seq| stamp(Source::Beacon, seq, seq);
    let pulse = Update::Event(Pulse::BiteDetected);
    obs.publish(
        b(1),
        Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
        1,
    );
    assert_eq!(obs.publish(b(2), pulse, 2).unwrap().stamp, b(2));
    assert!(obs.publish(b(2), pulse, 2).is_none());
    assert!(obs.publish(b(4), pulse, 4).is_none());
    assert!(obs.get(Kind::Movement, 4).is_none());
    assert!(obs.publish(b(5), pulse, 5).is_none());
    obs.publish(
        b(6),
        Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
        6,
    );
    assert_eq!(
        obs.publish(b(7), pulse, 7).unwrap().pulse,
        Pulse::BiteDetected
    );
}

#[test]
fn invalidation_is_a_time_boundary_and_unknown_cannot_mask_fallback() {
    let mut obs = frame();
    obs.set_rule(
        Kind::Movement,
        Rule {
            sources: &[FIRST, SECOND],
            max_age_ms: 20,
            min_confidence: 90,
        },
    );
    let movement = |m| Update::Fact(Fact::Movement(m));
    obs.publish(
        stamp(FIRST, 1, 100),
        movement(MovementSignal::Sprinting),
        100,
    );
    obs.publish(stamp(SECOND, 1, 100), movement(MovementSignal::OnFoot), 100);
    obs.publish(stamp(FIRST, 2, 103), movement(MovementSignal::Unknown), 103);
    assert_eq!(obs.get(Kind::Movement, 103).unwrap().stamp.source, SECOND);
    obs.publish(
        stamp(FIRST, 3, 105),
        Update::Invalidate(Kind::Movement),
        105,
    );
    obs.publish(
        stamp(FIRST, 4, 102),
        movement(MovementSignal::Sprinting),
        106,
    );
    assert_eq!(obs.get(Kind::Movement, 106).unwrap().stamp.source, SECOND);
}

#[test]
fn stale_baselines_and_regressing_event_times_cannot_authorize_a_bite() {
    let mut obs = frame();
    obs.start(Source::Beacon, 1);
    let b = |seq, time| stamp(Source::Beacon, seq, time);
    let bite = Update::Event(Pulse::BiteDetected);
    obs.publish(
        b(1, 10),
        Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
        10,
    );
    assert!(obs.publish(b(2, 9), bite, 10).is_none());
    assert!(obs.publish(b(3, 111), bite, 111).is_none());
    obs.publish(
        b(4, 112),
        Update::Fact(Fact::Movement(MovementSignal::OnFoot)),
        112,
    );
    obs.publish(b(5, 112), Update::Invalidate(Kind::Movement), 112);
    assert!(obs.publish(b(6, 113), bite, 113).is_none());
}
