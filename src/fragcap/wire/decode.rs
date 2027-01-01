//! Interpret only documented declarations and self position. Additional
//! semantic codes consume their cursor without becoming observations.

use super::{
    number, require, text, Clock, Declaration, Invalid, Kind, Position, Target, Value, WireError,
};

fn label(value: &Value) -> Result<String, WireError> {
    let s = text(value)?;
    require(
        s.len() <= 64
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c)),
    )?;
    Ok(s.to_owned())
}

fn digest(value: &Value) -> Result<String, WireError> {
    let s = text(value)?;
    require(s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))?;
    Ok(s.to_ascii_uppercase())
}

fn target(value: &Value) -> Result<Target, WireError> {
    let pid = u32::try_from(number(&value["pid"])?).map_err(|_| Invalid)?;
    let creation_time_100ns = number(&value["creation_time_100ns"])?;
    require(pid != 0 && creation_time_100ns != 0 && value.as_object().ok_or(Invalid)?.len() == 2)?;
    Ok(Target {
        pid,
        creation_time_100ns,
    })
}

fn clock(value: &Value) -> Result<Clock, WireError> {
    require(value.as_object().ok_or(Invalid)?.len() == 2)?;
    Ok(Clock {
        basis: label(&value["basis"])?,
        uncertainty_ns: number(&value["uncertainty_ns"])?,
    })
}

pub(super) fn declaration(value: &Value, seq: u64, age_ns: u64) -> Result<Declaration, WireError> {
    require(value.as_object().ok_or(Invalid)?.keys().all(|key| {
        matches!(
            key.as_str(),
            "version"
                | "origin"
                | "session_mode"
                | "health"
                | "target"
                | "clock"
                | "catalog_sha256"
                | "catalog_revision"
        )
    }))?;
    let origin = text(&value["origin"])?;
    let health = text(&value["health"])?;
    require(
        number(&value["version"])? == 1
            && matches!(origin, "live" | "replay" | "synthetic" | "unknown")
            && matches!(
                health,
                "starting" | "healthy" | "degraded" | "stopped" | "unknown"
            ),
    )?;
    Ok(Declaration {
        seq,
        age_ns,
        reported_at_ns: None,
        origin: origin.to_owned(),
        health: health.to_owned(),
        session_mode: label(&value["session_mode"])?,
        target: value.get("target").map(target).transpose()?,
        clock: value.get("clock").map(clock).transpose()?,
        catalog_sha256: value.get("catalog_sha256").map(digest).transpose()?,
        catalog_revision: value.get("catalog_revision").map(number).transpose()?,
    })
}

pub(super) fn event(v: &Value, seq: u64) -> Result<Kind, WireError> {
    require(
        number(&v["version"])? == 2
            && number(&v["seq"])? == seq
            && v.get("body").is_none()
            && v.get("body_base64").is_none(),
    )?;
    for name in ["source", "time_basis", "verification", "coverage"] {
        text(&v[name])?;
    }
    let observed_at_ns = number(&v["observed_at_ns"])?;
    let kind = text(&v["kind"])?;
    let run = match text(&v["scope"])? {
        "run" => {
            require(v.get("direction").is_none() && v.get("connection_id").is_none())?;
            true
        }
        "connection" => {
            text(&v["connection_id"])?;
            require(matches!(text(&v["direction"])?, "inbound" | "outbound"))?;
            false
        }
        _ => return Err(Invalid),
    };
    let context = v.get("stream_context");
    require(context.is_none() || (kind == "health" && run))?;
    match kind {
        "gap" if !run => Ok(Kind::Gap),
        "health" if v["event_type"] == "gap" => Ok(Kind::Gap),
        "health" => {
            let mut health = context.map(|d| declaration(d, seq, 0)).transpose()?;
            if let Some(d) = &mut health {
                if matches!(
                    v["time_basis"].as_str(),
                    Some("capture_clock" | "wall_clock")
                ) {
                    d.reported_at_ns = Some(observed_at_ns);
                } else {
                    // An unknown clock cannot renew the declaration.
                    d.age_ns = u64::MAX;
                }
            }
            Ok(Kind::Health(health))
        }
        "game_transaction" if run && v.get("feed").is_none() => {
            references(v, seq)?;
            Ok(Kind::Other)
        }
        "game_event" if !run => {
            references(v, seq)?;
            if v["semantic_code"] != "SELF_WORLD_POSITION_OBSERVED" {
                return Ok(Kind::Other);
            }
            if v.get("position").is_none() {
                return Ok(Kind::MissingPosition);
            }
            position(v).map(Kind::Position)
        }
        _ => Err(Invalid),
    }
}

fn references(v: &Value, seq: u64) -> Result<(), WireError> {
    let items = v["frame_refs"].as_array().ok_or(Invalid)?;
    require((1..=1024).contains(&items.len()))?;
    let mut lower = 0;
    for item in items {
        let n = number(&item["seq"])?;
        require(
            (lower..seq).contains(&n)
                && item.as_object().ok_or(Invalid)?.len() == 3
                && matches!(text(&item["direction"])?, "inbound" | "outbound"),
        )?;
        text(&item["connection_id"])?;
        lower = n + 1;
    }
    Ok(())
}

fn real(v: &Value) -> Result<f64, WireError> {
    v.as_f64().filter(|n| n.is_finite()).ok_or(Invalid)
}

fn bounded_text(v: &Value) -> Result<String, WireError> {
    let s = text(v)?;
    require(s.len() <= 256)?;
    Ok(s.to_owned())
}

// The catalog publishes canonical lowercase UUIDs for rules and facts.
fn definition_id(v: &Value) -> Result<&str, WireError> {
    let id = text(v)?;
    require(
        id.len() == 36
            && id.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
            }),
    )?;
    Ok(id)
}

fn revision(v: &Value) -> Result<u64, WireError> {
    let value = number(v)?;
    require(value > 0)?;
    Ok(value)
}

fn coordinates(facts: &Value, position: &Value) -> Result<[f64; 3], WireError> {
    let xyz = [
        real(&position["x"])?,
        real(&position["y"])?,
        real(&position["z"])?,
    ];
    // Fact container keys can differ across catalog definitions. The
    // semantic code inside each fixed-point fact identifies its axis.
    let mut seen = [false; 3];
    for fact in facts.as_object().ok_or(Invalid)?.values() {
        let i = match text(&fact["code"])? {
            "SELF_WORLD_X" => 0,
            "SELF_WORLD_Y" => 1,
            "SELF_WORLD_Z" => 2,
            _ => continue,
        };
        definition_id(&fact["definition_id"])?;
        let raw = fact["raw_value"].as_i64().ok_or(Invalid)?;
        let divisor = number(&fact["denominator"])?;
        require(
            !seen[i] && divisor > 0 && fact["type"] == "fixed" && real(&fact["value"])? == xyz[i],
        )?;
        // JSON decimal conversion can differ by a final rounding bit.
        let scaled = raw as f64 / divisor as f64;
        require((scaled - xyz[i]).abs() <= f64::EPSILON * scaled.abs())?;
        seen[i] = true;
    }
    require(seen == [true; 3])?;
    Ok(xyz)
}

fn position(event: &Value) -> Result<Position, WireError> {
    let refs = event["frame_refs"].as_array().ok_or(Invalid)?;
    require(
        refs.len() == 1
            && refs[0]["connection_id"] == event["connection_id"]
            && refs[0]["direction"] == event["direction"]
            && event["frame_ref_basis"] == "stream_seq"
            && event["verification"] == "catalog_rule",
    )?;
    let data = &event["position"];
    let continuity = [
        "initial",
        "continuous",
        "gap",
        "jump",
        "scene_sync",
        "time_gap",
        "timestamp_tie",
        "clock_regression",
    ]
    .into_iter()
    .find(|c| Some(*c) == data["continuity"].as_str())
    .ok_or(Invalid)?;
    let segment = number(&data["segment"])?;
    require(data["coordinate_system"] == "world" && segment > 0)?;
    let speed_units_per_s = data.get("speed_units_per_s").map(real).transpose()?;
    // The position object contains six required fields and optional speed.
    require(
        data.as_object().ok_or(Invalid)?.len() == 6 + usize::from(speed_units_per_s.is_some()),
    )?;
    if let Some(speed) = speed_units_per_s {
        require(continuity == "continuous" && speed >= 0.0)?;
    }
    let confidence = event.get("semantic_confidence").map(text).transpose()?;
    require(matches!(
        confidence,
        None | Some("corroborated" | "provisional")
    ))?;
    let [x, y, z] = coordinates(&event["facts"], data)?;
    Ok(Position {
        x,
        y,
        z,
        segment,
        continuity,
        connection: bounded_text(&event["connection_id"])?,
        feed: bounded_text(&event["feed"])?,
        speed_units_per_s,
        observed_at_ns: number(&event["observed_at_ns"])?,
        time_basis: label(&event["time_basis"])?,
        catalog_sha256: digest(&event["catalog_sha256"])?,
        catalog_revision: revision(&event["catalog_revision"])?,
        catalog_evidence: bounded_text(&event["catalog_evidence"])?,
        definition_id: definition_id(&event["definition_id"])?.to_owned(),
        definition_code: bounded_text(&event["definition_code"])?,
        definition_revision: revision(&event["definition_revision"])?,
        confidence: confidence.map(str::to_owned),
        coverage: label(&event["coverage"])?,
    })
}
