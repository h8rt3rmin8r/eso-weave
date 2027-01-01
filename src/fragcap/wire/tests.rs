use super::*;
use serde_json::{json, Value};

fn parser(cursor: Option<u64>) -> Wire {
    Wire::new(
        &Descriptor {
            plugin_id: "sample".into(),
            host_session_id: "host".into(),
            run_id: "run".into(),
            generation: "0".repeat(32),
            port: 32100,
        },
        cursor,
    )
}

pub(in crate::fragcap) fn envelope(kind: &str, fields: Value) -> Value {
    let mut row = json!({
        "version":2, "host_session_id":"host", "run_id":"run",
        "plugin_id":"sample", "type":kind
    });
    row.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    row
}

fn accept(wire: &mut Wire, value: &Value) -> Result<Row, WireError> {
    wire.accept(value.to_string().as_bytes())
}

pub(in crate::fragcap) fn declaration() -> Value {
    json!({
        "version":1, "origin":"live", "session_mode":"Play", "health":"healthy",
        "target":{"pid":7,"creation_time_100ns":134000000000000001_u64},
        "clock":{"basis":"capture_clock","uncertainty_ns":123},
        "catalog_sha256":"a3".repeat(32), "catalog_revision":8
    })
}

pub(in crate::fragcap) fn snapshot() -> Value {
    envelope(
        "context",
        json!({
            "context_version":1, "earliest_available_seq":4,
            "accepted_from_seq":4, "next_seq":6,
            "context_age_ns":22, "context_seq":2, "stream_context":declaration()
        }),
    )
}

pub(in crate::fragcap) fn event(seq: u64, fields: Value) -> Value {
    let mut item = json!({
        "version":2, "seq":seq, "kind":"health", "scope":"run", "source":"fixture",
        "observed_at_ns":1800000000000000001_u64,"time_basis":"capture_clock",
        "verification":"observed", "coverage":"observed"
    });
    item.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    envelope(
        "event",
        json!({"seq":seq, "next_cursor":seq + 1, "event":item}),
    )
}

pub(in crate::fragcap) fn position(seq: u64, observed_at_ns: u64) -> Value {
    let fact = |axis: &str, raw: i64| {
        json!({
            "code":format!("SELF_WORLD_{axis}"), "type":"fixed",
            "definition_id":"11111111-1111-4111-8111-111111111111",
            "raw_value":raw, "denominator":100, "value":(raw as f64) / 100.0
        })
    };
    event(
        seq,
        json!({
            "kind":"game_event", "scope":"connection", "connection_id":"sample-1",
            "observed_at_ns":observed_at_ns, "time_basis":"capture_clock",
            "direction":"outbound", "feed":"sample-feed", "semantic_code":"SELF_WORLD_POSITION_OBSERVED",
            "verification":"catalog_rule", "semantic_confidence":"corroborated",
            "coverage":"inferred_from_qualified_rule", "catalog_sha256":"a3".repeat(32),
            "catalog_evidence":"synthetic observations", "definition_code":"SAMPLE_SELF",
            "catalog_revision":8, "definition_revision":1,
            "definition_id":"22222222-2222-4222-8222-222222222222",
            "frame_ref_basis":"stream_seq",
            "frame_refs":[{"seq":seq - 1,"connection_id":"sample-1","direction":"outbound"}],
            "position":{"coordinate_system":"world","x":12.34,"y":3.0,"z":-0.25,
                        "segment":1,"continuity":"continuous","speed_units_per_s":1.5},
            "facts":{"x":fact("X",1234),"world_y":fact("Y",300),"z":fact("Z",-25)}
        }),
    )
}

#[test]
fn subscription_binds_the_run_without_requesting_frames() {
    let request = parser(None).subscribe("fixture");
    let value: Value = serde_json::from_str(&request).unwrap();
    assert_eq!(
        value,
        json!({
            "version":2, "type":"subscribe", "context_version":1,
            "host_session_id":"host", "run_id":"run", "token":"fixture",
            "filters":{"kind":["health","gap","game_event","game_transaction"]}
        })
    );
    let resume: Value = serde_json::from_str(&parser(Some(42)).subscribe("new")).unwrap();
    assert_eq!(resume["from_seq"], 42);
}

#[test]
fn snapshot_and_filtered_progress_do_not_manufacture_measurements() {
    let mut wire = parser(None);
    let Row::Context {
        boundary,
        declaration: Some(context),
    } = accept(&mut wire, &snapshot()).unwrap()
    else {
        panic!("missing snapshot")
    };
    assert_eq!((boundary, context.seq, context.age_ns), (6, 2, 22));
    assert_eq!(
        context.target.unwrap().creation_time_100ns,
        134000000000000001
    );
    assert_eq!(wire.cursor(), Some(4));
    let gap = event(4, json!({"event_type":"gap"}));
    assert!(matches!(
        accept(&mut wire, &gap),
        Ok(Row::Event {
            seq: 4,
            historical: true,
            kind: Kind::Gap
        })
    ));
    assert!(matches!(
        accept(&mut wire, &envelope("progress", json!({"next_cursor":6}))),
        Ok(Row::Progress)
    ));
    let updated = event(6, json!({"stream_context":declaration()}));
    assert!(matches!(
        accept(&mut wire, &updated),
        Ok(Row::Event {
            seq: 6,
            historical: false,
            kind: Kind::Health(Some(_))
        })
    ));
    assert_eq!(wire.cursor(), Some(7));
}

fn joined() -> Wire {
    let mut wire = parser(None);
    accept(&mut wire, &snapshot()).unwrap();
    wire
}

#[test]
fn joining_requires_exact_identity_and_a_coherent_snapshot() {
    let mut wire = parser(Some(5));
    for (key, value) in [
        ("plugin_id", json!("other")),
        ("run_id", json!("other")),
        ("host_session_id", json!("other")),
        ("version", json!(2.0)),
        ("context_version", json!(true)),
        ("context_seq", json!(6)),
        ("context_age_ns", json!(-1)),
        ("stream_context", Value::Null),
        ("next_cursor", json!(6)),
        ("earliest_available_seq", json!(6)),
        ("next_seq", json!(4)),
        ("accepted_from_seq", json!(4)),
    ] {
        let mut reply = snapshot();
        reply["accepted_from_seq"] = json!(5);
        reply[key] = value;
        assert!(accept(&mut wire, &reply).is_err(), "{key}");
        assert_eq!(wire.cursor(), Some(5));
    }
    assert!(accept(&mut wire, &event(5, json!({}))).is_err());
    let mut reply = snapshot();
    reply["accepted_from_seq"] = json!(5);
    for field in ["context_seq", "context_age_ns", "stream_context"] {
        reply.as_object_mut().unwrap().remove(field);
        let outcome = accept(&mut wire, &reply);
        if field == "stream_context" {
            assert!(matches!(
                outcome,
                Ok(Row::Context {
                    declaration: None,
                    ..
                })
            ));
        } else {
            assert!(outcome.is_err());
        }
    }
    assert!(accept(&mut wire, &reply).is_err());
}

#[test]
fn declarations_are_exact_replacements_and_never_infer_missing_evidence() {
    for (field, value) in [
        ("unknown", json!("extra")),
        ("target", Value::Null),
        ("target", json!({"pid":1,"creation_time_100ns":0})),
        (
            "target",
            json!({"pid":4294967296_u64,"creation_time_100ns":1}),
        ),
        ("clock", json!({"basis":"bad basis","uncertainty_ns":0})),
        ("clock", json!({"basis":"ok","uncertainty_ns":1.0})),
        ("catalog_sha256", json!("a".repeat(63))),
        ("catalog_revision", json!(-1)),
        ("session_mode", json!("a".repeat(65))),
        ("origin", json!("unsupported")),
        ("health", json!("green")),
        ("version", json!(2)),
    ] {
        let mut reply = snapshot();
        reply["stream_context"][field] = value.clone();
        assert!(accept(&mut parser(None), &reply).is_err(), "{field}");
        let mut update = event(4, json!({"stream_context":declaration()}));
        update["event"]["stream_context"][field] = value;
        assert!(accept(&mut joined(), &update).is_err(), "{field}");
    }
    let mut wire = joined();
    accept(&mut wire, &envelope("progress", json!({"next_cursor":6}))).unwrap();
    let update = event(
        6,
        json!({"stream_context":{
            "version":1, "origin":"replay", "session_mode":"Play","health":"degraded"
        }}),
    );
    let Row::Event {
        kind: Kind::Health(Some(value)),
        ..
    } = accept(&mut wire, &update).unwrap()
    else {
        panic!("missing update")
    };
    assert_eq!((value.seq, value.age_ns), (6, 0));
    assert!(value.target.is_none() && value.clock.is_none() && value.catalog_sha256.is_none());
    assert_eq!(value.origin, "replay");
    assert!(matches!(
        accept(&mut wire, &event(7, json!({}))),
        Ok(Row::Event {
            kind: Kind::Health(None),
            ..
        })
    ));
}

#[test]
fn reject_duplicate_names_raw_data_and_inconsistent_cursors_without_advancing() {
    let mut wire = joined();
    for bad in [
        vec![255],
        vec![b' '; 4 * 1024 * 1024 + 1],
        event(4, json!({}))
            .to_string()
            .replacen('{', "{\"version\":1,", 1)
            .into_bytes(),
        event(4, json!({}))
            .to_string()
            .replace("\"scope\":", "\"scope\":\"run\",\"scope\":")
            .into_bytes(),
    ] {
        assert!(wire.accept(&bad).is_err());
    }
    for row in [
        envelope("progress", json!({"next_cursor":4})),
        envelope("state", json!({"next_cursor":5,"status":"complete"})),
        event(4, json!({"kind":"frame"})),
        event(4, json!({"body":{}})),
        event(5, json!({})),
        event(4, json!({"version":1})),
        event(4, json!({"seq":5})),
    ] {
        assert!(accept(&mut wire, &row).is_err());
    }
    for (field, value) in [
        ("body_base64", json!("AA==")),
        ("run_id", json!("wrong")),
        ("next_cursor", json!(6)),
        ("seq", json!(4.0)),
    ] {
        let mut bad = event(4, json!({}));
        bad[field] = value;
        assert!(accept(&mut wire, &bad).is_err());
    }
    assert_eq!(wire.cursor(), Some(4));
    accept(&mut wire, &event(4, json!({}))).unwrap();
    assert!(accept(&mut wire, &event(4, json!({}))).is_err());
    accept(&mut wire, &envelope("progress", json!({"next_cursor":6}))).unwrap();
    assert!(matches!(
        accept(
            &mut wire,
            &envelope("state", json!({"next_cursor":6,"status":"partial"}))
        ),
        Ok(Row::State)
    ));
    assert!(accept(&mut wire, &event(6, json!({}))).is_err());
}

#[test]
fn errors_are_classified_without_disclosing_messages() {
    let error = envelope(
        "error",
        json!({"code":"cursor_expired","requested_from_seq":4,
        "earliest_available_seq":10,"next_seq":12}),
    );
    assert!(matches!(
        accept(&mut parser(Some(4)), &error),
        Err(WireError::Expired)
    ));
    assert!(matches!(
        accept(&mut joined(), &error),
        Err(WireError::Expired)
    ));
    assert!(matches!(
        accept(&mut parser(Some(11)), &error),
        Err(WireError::Invalid)
    ));
    for (code, expected) in [
        ("consumer_limit_reached", WireError::Busy),
        ("consumer_unauthorized", WireError::Unauthorized),
        ("consumer_version_unsupported", WireError::Incompatible),
        ("secret detail", WireError::Invalid),
    ] {
        let error = envelope("error", json!({"code":code}));
        assert!(matches!(accept(&mut parser(None),&error),Err(e) if e == expected));
        assert!(!expected.reason().contains(code));
    }
}

#[test]
fn transactions_and_gaps_preserve_the_global_sequence_without_exposing_payloads() {
    let mut wire = joined();
    let transaction = event(
        4,
        json!({
            "kind":"game_transaction","semantic_code":"FUTURE_TRANSACTION",
            "frame_refs":[
                {"seq":0,"connection_id":"sample-a","direction":"inbound"},
                {"seq":3,"connection_id":"sample-b","direction":"outbound"}
            ]
        }),
    );
    let mut unordered = transaction.clone();
    unordered["event"]["frame_refs"][1]["seq"] = json!(0);
    assert!(accept(&mut wire, &unordered).is_err());
    assert!(matches!(
        accept(&mut wire, &transaction),
        Ok(Row::Event {
            kind: Kind::Other,
            historical: true,
            seq: 4
        })
    ));
    let gap = event(
        5,
        json!({
            "kind":"gap","scope":"connection","connection_id":"sample-a","direction":"inbound"
        }),
    );
    assert!(matches!(
        accept(&mut wire, &gap),
        Ok(Row::Event {
            kind: Kind::Gap,
            historical: true,
            seq: 5
        })
    ));
    let mut wrong = position(6, 10);
    wrong["event"]["stream_context"] = declaration();
    assert!(accept(&mut wire, &wrong).is_err());
    assert!(matches!(
        accept(&mut wire, &position(6, 10)),
        Ok(Row::Event {
            kind: Kind::Position(_),
            historical: false,
            seq: 6
        })
    ));
    let mut resumed = parser(wire.cursor());
    let mut reply = snapshot();
    reply["accepted_from_seq"] = json!(7);
    reply["next_seq"] = json!(9);
    accept(&mut resumed, &reply).unwrap();
    assert!(matches!(
        accept(&mut resumed, &position(7, 11)),
        Ok(Row::Event {
            kind: Kind::Position(_),
            historical: true,
            seq: 7
        })
    ));
}

#[test]
fn interpret_only_self_and_validate_independent_fixed_point_facts() {
    let mut wire = joined();
    let mut row = position(4, 1800000000000000001);
    row["event"]["future_metadata"] = json!({"extra":1});
    row["event"]["facts"]["x"]["future_unit_label"] = json!("world");
    let Row::Event {
        historical: true,
        kind: Kind::Position(value),
        ..
    } = accept(&mut wire, &row).unwrap()
    else {
        panic!("missing self position")
    };
    assert_eq!(value.observed_at_ns, 1800000000000000001);
    assert_eq!((value.x, value.y, value.z), (12.34, 3.0, -0.25));
    assert_eq!(value.speed_units_per_s, Some(1.5));
    assert_eq!(value.catalog_sha256, "A3".repeat(32));
    assert_eq!(value.feed, "sample-feed");
    assert_eq!(value.definition_code, "SAMPLE_SELF");
    assert_eq!(value.catalog_evidence, "synthetic observations");
    let mut unknown = position(5, 10);
    unknown["event"]["semantic_code"] = json!("FUTURE_MEANING");
    unknown["event"].as_object_mut().unwrap().remove("position");
    assert!(matches!(
        accept(&mut wire, &unknown),
        Ok(Row::Event {
            kind: Kind::Other,
            ..
        })
    ));
    let mut legacy = position(6, 12);
    legacy["event"]
        .as_object_mut()
        .unwrap()
        .remove("semantic_confidence");
    legacy["event"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("speed_units_per_s");
    let Row::Event {
        kind: Kind::Position(value),
        ..
    } = accept(&mut wire, &legacy).unwrap()
    else {
        panic!("missing position")
    };
    assert_eq!(value.speed_units_per_s, None);
    assert_eq!(value.confidence, None);
}

#[test]
fn self_position_requires_bounded_provenance_before_advancing() {
    let mut wire = joined();
    for key in [
        "feed",
        "catalog_evidence",
        "definition_code",
        "frame_ref_basis",
    ] {
        let mut row = position(4, 10);
        row["event"].as_object_mut().unwrap().remove(key);
        assert!(accept(&mut wire, &row).is_err(), "missing {key}");
    }
    for (path, bad) in [
        ("/feed", json!("")),
        ("/catalog_evidence", json!("e".repeat(257))),
        ("/definition_code", json!("d".repeat(257))),
        ("/frame_ref_basis", json!("database")),
        ("/catalog_revision", json!(0)),
        ("/definition_revision", json!(0)),
        (
            "/definition_id",
            json!("22222222-2222-4222-8222-22222222222A"),
        ),
        (
            "/facts/x/definition_id",
            json!("11111111111141118111111111111111"),
        ),
    ] {
        let mut row = position(4, 10);
        *row["event"].pointer_mut(path).unwrap() = bad;
        assert!(accept(&mut wire, &row).is_err(), "{path}");
    }
    let mut row = position(4, 10);
    row["event"]["position"]["unexpected"] = json!(42);
    assert!(accept(&mut wire, &row).is_err());
    assert_eq!(wire.cursor(), Some(4));
}

#[test]
fn malformed_position_or_ref_is_never_a_measurement() {
    for (path, bad) in [
        ("/position/segment", json!(0)),
        ("/position/x", json!(12.35)),
        ("/position/coordinate_system", json!("map")),
        ("/position/continuity", json!("jump")),
        ("/position/speed_units_per_s", json!(-1.0)),
        ("/facts/x/value", json!(12.35)),
        ("/facts/z/raw_value", json!(-24)),
        ("/facts/z/denominator", json!(0)),
        ("/facts/z/code", json!("SELF_WORLD_Y")),
        ("/semantic_confidence", json!("unsupported")),
        ("/catalog_sha256", json!("a")),
        ("/frame_refs/0/seq", json!(4)),
        ("/frame_refs/0/direction", json!("inbound")),
        ("/scope", json!("run")),
    ] {
        let mut row = position(4, 10);
        *row["event"].pointer_mut(path).unwrap() = bad;
        assert!(accept(&mut joined(), &row).is_err(), "{path}");
    }
}
