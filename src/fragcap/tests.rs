use super::*;
use crate::game::observations::{local::LocalObservations, Fact, Kind, Source};
use crate::game::{FocusObservation, Presence, ProcessObservation};
use crate::pixelbus::{PixelBusEvent, WorldState};
use evidence::{Feed, Receipt};
use serde_json::{json, Value};
use wire::tests::{declaration, envelope, event, position, snapshot};

mod fishing;

pub(super) fn local() -> LocalObservations {
    let mut local = LocalObservations::new(1800);
    local.processes(
        ProcessObservation {
            game: Presence::Present,
            launcher: Presence::Absent,
            focus: FocusObservation::Focused,
        },
        0,
    );
    local.event(PixelBusEvent::World(WorldState::Active), 1);
    local
}

const TARGET: Target = Target {
    pid: 7,
    creation_time_100ns: 134000000000000001,
};
const WALL: u64 = 1800000000000000000;

struct Fixture {
    c: Control,
    feed: Feed,
    local: LocalObservations,
}

impl Fixture {
    fn new() -> Self {
        let c = Control::default();
        c.set_enabled(true);
        let feed = Feed::new(
            discovery::Descriptor {
                plugin_id: "sample".into(),
                host_session_id: "host".into(),
                run_id: "run".into(),
                generation: "0".repeat(32),
                port: 12345,
            },
            c.clone(),
            c.revision(),
        );
        Self {
            c,
            feed,
            local: local(),
        }
    }

    fn send(&mut self, row: Value, ms: u64) {
        self.feed
            .accept(
                row.to_string().as_bytes(),
                Receipt {
                    ms,
                    wall_ns: WALL + ms * 1000000,
                },
                Some(TARGET),
            )
            .unwrap();
        self.c.drain(&mut self.local, ms);
    }

    fn join(&mut self, context: Value) {
        self.send(context, 10);
        self.send(envelope("progress", json!({"next_cursor":6})), 15);
    }

    fn sample(&mut self, seq: u64, ms: u64) {
        self.send(position(seq, WALL + ms * 1000000), ms);
    }

    fn speed(&self, at: u64) -> Option<f64> {
        let Fact::Position(p) = self.local.view().get(Kind::Position, at).unwrap().value else {
            panic!()
        };
        p.speed_units_per_s()
    }
}

#[test]
fn unknown_replayed_stale_or_mismatched_evidence_never_qualifies() {
    for (key, value) in [
        (
            "target",
            json!({"pid":7,"creation_time_100ns":134000000000000002_u64}),
        ),
        ("origin", json!("replay")),
        ("origin", json!("synthetic")),
        ("session_mode", json!("record")),
        ("clock", json!({"basis":"fixture","uncertainty_ns":0})),
        (
            "clock",
            json!({"basis":"capture_clock","uncertainty_ns":2000000000}),
        ),
        ("catalog_revision", json!(12)),
        ("health", json!("degraded")),
        ("clock", Value::Null),
        ("target", Value::Null),
    ] {
        let mut reply = snapshot();
        let fields = reply["stream_context"].as_object_mut().unwrap();
        if value.is_null() {
            fields.remove(key);
        } else {
            fields.insert(key.to_owned(), value);
        }
        let mut f = Fixture::new();
        f.join(reply);
        f.sample(6, 20);
        assert!(f.local.view().get(Kind::Position, 20).is_none(), "{key}");
        assert!(matches!(f.c.status(), Status::Unavailable(_)));
    }
    let mut f = Fixture::new();
    let mut context = snapshot();
    context["context_age_ns"] = json!(4900000000_u64);
    f.join(context);
    f.sample(6, 95);
    assert_eq!(f.c.status(), Status::Live);
    assert!(f.local.view().get(Kind::Position, 101).is_none());
    f.sample(7, 105);
    assert!(matches!(f.c.status(), Status::Unavailable(_)));
}

#[test]
fn no_renewal_by_progress_or_health_and_no_bridge_across_a_discontinuity() {
    let mut f = Fixture::new();
    f.join(snapshot());
    f.sample(6, 30);
    f.sample(7, 35);
    assert_eq!(f.speed(35), Some(1.5));
    let mut next = position(8, WALL + 40_000_000);
    next["event"]["position"]["segment"] = json!(2);
    f.send(next, 40);
    assert_eq!(f.speed(40), None);
    f.send(event(9, json!({"stream_context":declaration()})), 50);
    assert_eq!(f.local.view().position_evidence(50).unwrap().seq, 8);
    assert!(f.local.view().get(Kind::Position, 1040).is_none());
    f.send(position(10, WALL + 70_000_000), 1100);
    assert_eq!(f.c.status(), Status::Unavailable("Position expired"));
    f.sample(11, 1120);
    assert_eq!(f.speed(1120), None);
    f.send(position(12, WALL + 1_120_000_000), 1140);
    assert!(f.local.view().get(Kind::Position, 1140).is_none());
    f.sample(13, 1160);
    let mut missing = declaration();
    missing.as_object_mut().unwrap().remove("clock");
    f.send(event(14, json!({"stream_context":missing})), 1170);
    assert!(f.local.view().get(Kind::Position, 1170).is_none());
}

#[test]
fn gap_survives_reconnect_until_a_new_declaration_and_new_measurement() {
    let mut f = Fixture::new();
    f.join(snapshot());
    f.sample(6, 20);
    f.send(event(7, json!({"event_type":"gap"})), 25);
    assert_eq!(
        f.c.status(),
        Status::Unavailable("Waiting for health after a gap")
    );
    f.feed.rejoin(27);
    let mut reply = snapshot();
    reply["accepted_from_seq"] = json!(8);
    reply["next_seq"] = json!(9);
    f.send(reply, 30);
    f.send(event(8, json!({"stream_context":declaration()})), 35);
    f.sample(9, 40);
    assert!(f.local.view().position_evidence(40).is_none());
    f.send(event(10, json!({"stream_context":declaration()})), 45);
    assert!(f.local.view().position_evidence(45).is_none());
    f.sample(11, 50);
    assert_eq!(f.speed(50), None);
    f.send(
        envelope("state", json!({"next_cursor":12,"status":"complete"})),
        55,
    );
    assert!(f.local.view().get(Kind::Position, 55).is_none());
    assert!(f.feed.ended);
}

#[test]
fn an_older_backlog_gap_does_not_override_the_snapshot() {
    let mut f = Fixture::new();
    let mut reply = snapshot();
    reply["context_seq"] = json!(5);
    f.send(reply, 10);
    f.send(event(4, json!({"event_type":"gap"})), 12);
    f.send(event(5, json!({"stream_context":declaration()})), 15);
    f.sample(6, 20);
    assert_eq!(f.c.status(), Status::Live);
}

#[test]
fn loss_of_target_beacon_or_consent_retires_only_the_associated_evidence() {
    let mut f = Fixture::new();
    f.join(snapshot());
    let session = f.local.view().session();
    let pulse = f.local.event(PixelBusEvent::FishingStarted, 18).unwrap();
    f.sample(6, 20);
    f.feed.tick(25, None);
    assert!(f.local.view().get(Kind::Position, 25).is_none());
    f.feed.tick(26, Some(TARGET));
    assert_eq!(f.c.status(), Status::Waiting);
    f.sample(7, 30);
    let first = f.local.view().get(Kind::Position, 30).unwrap();
    assert!(f.local.view().is_current(pulse, 30));
    f.local.invalidate_beacon();
    f.local.event(PixelBusEvent::World(WorldState::Active), 45);
    f.send(position(8, WALL + 40_000_000), 48);
    assert!(f.local.view().get(Kind::Position, 48).is_none());
    f.sample(9, 50);
    assert_eq!(f.speed(50), None);
    let second = f.local.view().get(Kind::Position, 50).unwrap();
    assert_ne!(first.stamp.session.player, second.stamp.session.player);
    assert_ne!(first.since, second.since);
    f.c.set_enabled(false);
    f.c.set_enabled(true);
    f.sample(10, 55);
    assert_eq!(f.local.view().session(), session);
    assert!(f.local.view().get(Kind::Position, 55).is_none());
    assert!(f.local.view().get(Kind::World, 55).is_some());
}

#[test]
fn a_slow_reader_loses_queued_samples_and_restarts_without_speed() {
    let mut f = Fixture::new();
    f.join(snapshot());
    f.sample(6, 20);
    for seq in 7..40 {
        let ms = seq + 20;
        let wall_ns = WALL + ms * 1_000_000;
        f.feed
            .accept(
                position(seq, wall_ns).to_string().as_bytes(),
                Receipt { ms, wall_ns },
                Some(TARGET),
            )
            .unwrap();
    }
    assert_eq!(f.c.status(), Status::Unavailable("Position queue overflow"));
    f.c.drain(&mut f.local, 62);
    assert!(f.local.view().get(Kind::Position, 62).is_none());
    f.sample(40, 70);
    assert_eq!(f.speed(70), None);
}

#[test]
fn retained_history_never_publishes_and_eligibility_expires_in_silence() {
    let mut f = Fixture::new();
    f.send(snapshot(), 10);
    assert_eq!(f.c.status(), Status::CatchingUp);
    f.sample(4, 20);
    f.sample(5, 30);
    assert_eq!(f.c.status(), Status::Waiting);
    assert!(f.local.view().get(Kind::Position, 30).is_none());
    f.sample(6, 40);
    assert_eq!(f.c.status(), Status::Live);
    let r = f.local.view().get(Kind::Position, 40).unwrap();
    assert_eq!(r.stamp.source, Source::Adapter("fragcap"));
    assert_eq!(r.stamp.observed_ms, 39);
    assert!(r.stamp.session.player.is_some());
    let Fact::Position(p) = r.value else { panic!() };
    assert_eq!(p.xyz(), [12.34, 3.0, -0.25]);
    assert_eq!(p.speed_units_per_s(), None);
    let meta = f.local.view().position_evidence(40).unwrap();
    assert_eq!(
        (meta.seq, meta.uncertainty_ns, meta.definition_revision),
        (6, 123, 1)
    );
    f.sample(7, 50);
    let Fact::Position(p) = f.local.view().get(Kind::Position, 50).unwrap().value else {
        panic!()
    };
    assert_eq!(p.speed_units_per_s(), Some(1.5));
    f.send(envelope("progress", json!({"next_cursor":100})), 90);
    assert!(f.local.view().get(Kind::Position, 1050).is_none());
    f.feed.tick(1050, Some(TARGET));
    assert!(matches!(f.c.status(), Status::Unavailable(_)));
    assert!(f.local.view().get(Kind::World, 1050).is_some());
}

#[test]
fn opt_out_disarms_old_callback_even_after_reenable() {
    let c = Control::default();
    assert_eq!(c.status(), Status::Off);
    c.set_enabled(true);
    let old = c.revision();
    assert_eq!(c.status(), Status::Waiting);
    c.set_enabled(false);
    assert_eq!(c.status(), Status::Off);
    c.set_enabled(true);
    c.report(old, Status::Live);
    assert_eq!(c.status(), Status::Waiting);
}

#[test]
fn source_age_includes_uncertainty_and_refuses_impossible_times() {
    assert_eq!(source_age_ms(10000000, 9000000, 5), Some(2));
    assert_eq!(source_age_ms(10000000, 11000000, 5), None);
    assert_eq!(source_age_ms(10000000, 1, u64::MAX), None);
}

#[test]
fn missing_or_repeated_measurements_cannot_refresh_position() {
    let mut f = Fixture::new();
    f.send(snapshot(), 10);
    f.sample(4, 12);
    f.sample(5, 20);
    f.send(position(6, WALL + 20_000_000), 25);
    assert!(f.local.view().position_evidence(25).is_none());
    f.sample(7, 35);
    assert_eq!(f.c.status(), Status::Live);
    let mut missing = position(8, WALL + 40_000_000);
    missing["event"].as_object_mut().unwrap().remove("position");
    f.send(missing, 40);
    assert!(f.local.view().position_evidence(40).is_none());
    f.sample(9, 48);
    assert_eq!(f.speed(48), None);
    let mut switched = position(10, WALL + 60_000_000);
    switched["event"]["feed"] = json!("another-feed");
    f.send(switched, 60);
    assert_eq!(f.speed(60), None);
}

#[test]
fn a_delayed_health_update_cannot_restore_eligibility() {
    let mut f = Fixture::new();
    f.join(snapshot());
    f.send(event(6, json!({"event_type":"gap"})), 25);
    f.send(
        event(
            7,
            json!({"stream_context":declaration(),"observed_at_ns":WALL-8_000_000_000}),
        ),
        35,
    );
    f.sample(8, 40);
    assert!(f.local.view().position_evidence(40).is_none());
}

#[test]
fn rejoin_cannot_reclassify_known_history_as_live() {
    let mut f = Fixture::new();
    f.send(snapshot(), 10);
    f.sample(4, 15);
    f.feed.rejoin(16);
    let mut rollback = snapshot();
    rollback["accepted_from_seq"] = json!(5);
    rollback["next_seq"] = json!(5);
    let reply = f.feed.accept(
        rollback.to_string().as_bytes(),
        Receipt {
            ms: 18,
            wall_ns: WALL + 18_000_000,
        },
        Some(TARGET),
    );
    assert_eq!(reply, Err(wire::WireError::Invalid));
}
