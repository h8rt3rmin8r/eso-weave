//! Consumer side of a run-bound v2 subscription with context v1.

use super::{discovery::Descriptor, Target};
use serde_json::{json, Value};

mod decode;
mod strict;
#[cfg(test)]
pub(super) mod tests;

// No Debug on identities, positions or source metadata. Only fixed error
// categories may cross the worker boundary into status or diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WireError {
    Busy,
    Expired,
    Unauthorized,
    Incompatible,
    Invalid,
}

impl WireError {
    pub(super) fn from_code(code: &str) -> Self {
        match code {
            "consumer_limit_reached" | "consumer_slow" => Self::Busy,
            "cursor_expired" => Self::Expired,
            "consumer_unauthorized" | "consumer_origin_denied" => Self::Unauthorized,
            "consumer_version_unsupported"
            | "unsupported_contract_version"
            | "consumer_filter_invalid"
            | "consumer_subscription_invalid" => Self::Incompatible,
            _ => Self::Invalid,
        }
    }

    pub(super) fn reason(self) -> &'static str {
        match self {
            Self::Busy => "Feed busy",
            Self::Expired => "Feed history expired",
            Self::Unauthorized => "Feed access denied",
            Self::Incompatible => "Incompatible feed",
            Self::Invalid => "Invalid feed response",
        }
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Clock {
    pub(super) basis: String,
    pub(super) uncertainty_ns: u64,
}

pub(super) struct Declaration {
    pub(super) seq: u64,
    pub(super) age_ns: u64,
    pub(super) reported_at_ns: Option<u64>,
    pub(super) origin: String,
    pub(super) session_mode: String,
    pub(super) health: String,
    pub(super) target: Option<Target>,
    pub(super) clock: Option<Clock>,
    pub(super) catalog_sha256: Option<String>,
    pub(super) catalog_revision: Option<u64>,
}

pub(super) struct Position {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) z: f64,
    pub(super) continuity: &'static str,
    pub(super) connection: String,
    pub(super) feed: String,
    pub(super) segment: u64,
    pub(super) speed_units_per_s: Option<f64>,
    pub(super) observed_at_ns: u64,
    pub(super) time_basis: String,
    pub(super) catalog_sha256: String,
    pub(super) catalog_revision: u64,
    pub(super) catalog_evidence: String,
    pub(super) definition_id: String,
    pub(super) definition_code: String,
    pub(super) definition_revision: u64,
    pub(super) confidence: Option<String>,
    pub(super) coverage: String,
}

pub(super) enum Kind {
    Health(Option<Declaration>),
    Gap,
    MissingPosition,
    Position(Position),
    Other,
}

pub(super) enum Row {
    Context {
        boundary: u64,
        declaration: Option<Declaration>,
    },
    Progress,
    Event {
        seq: u64,
        historical: bool,
        kind: Kind,
    },
    State,
}

/// One exchange. Every reconnect must validate a fresh snapshot, even
/// when it requests the last accepted delivery cursor for the same run.
pub(super) struct Wire {
    identity: Descriptor,
    cursor: Option<u64>,
    boundary: Option<u64>,
    ended: bool,
}

use WireError::Invalid;

fn require(condition: bool) -> Result<(), WireError> {
    condition.then_some(()).ok_or(Invalid)
}

fn number(v: &Value) -> Result<u64, WireError> {
    v.as_u64().ok_or(Invalid)
}

fn text(v: &Value) -> Result<&str, WireError> {
    v.as_str().filter(|s| !s.is_empty()).ok_or(Invalid)
}

impl Wire {
    pub(super) fn new(identity: &Descriptor, from_seq: Option<u64>) -> Self {
        Self {
            identity: identity.clone(),
            cursor: from_seq,
            boundary: None,
            ended: false,
        }
    }

    pub(super) fn subscribe(&self, token: &str) -> String {
        let mut request = json!({
            "version":2, "type":"subscribe", "context_version":1,
            "host_session_id":self.identity.host_session_id, "run_id":self.identity.run_id,
            "token":token, "filters":{"kind":["health","gap","game_event","game_transaction"]}
        });
        if let Some(cursor) = self.cursor {
            request["from_seq"] = json!(cursor);
        }
        request.to_string()
    }

    pub(super) fn cursor(&self) -> Option<u64> {
        self.cursor
    }

    pub(super) fn accept(&mut self, utf8: &[u8]) -> Result<Row, WireError> {
        require(!self.ended)?;
        let row = strict::parse(utf8)?;
        if number(&row["version"])? != 2 {
            return Err(WireError::Incompatible);
        }
        require(
            text(&row["plugin_id"])? == self.identity.plugin_id
                && text(&row["host_session_id"])? == self.identity.host_session_id
                && text(&row["run_id"])? == self.identity.run_id
                && row.get("body_base64").is_none()
                && row.get("body").is_none(),
        )?;
        let kind = text(&row["type"])?;
        if kind == "error" {
            let error = WireError::from_code(text(&row["code"])?);
            if error == WireError::Expired {
                let requested = number(&row["requested_from_seq"])?;
                let earliest = number(&row["earliest_available_seq"])?;
                require(
                    self.cursor == Some(requested)
                        && requested < earliest
                        && earliest <= number(&row["next_seq"])?,
                )?;
            }
            return Err(error);
        }
        let Some(boundary) = self.boundary else {
            if kind != "context" || number(&row["context_version"])? != 1 {
                return Err(WireError::Incompatible);
            }
            return self.join(&row);
        };
        let cursor = self.cursor.ok_or(Invalid)?;
        let next = number(&row["next_cursor"])?;
        let result = match kind {
            "event" => {
                require(number(&row["seq"])? == cursor && cursor.checked_add(1) == Some(next))?;
                Row::Event {
                    seq: cursor,
                    historical: cursor < boundary,
                    kind: decode::event(&row["event"], cursor)?,
                }
            }
            "progress" if next > cursor => Row::Progress,
            "state" if next == cursor && next >= boundary => {
                require(matches!(
                    text(&row["status"])?,
                    "complete" | "partial" | "failed"
                ))?;
                self.ended = true;
                Row::State
            }
            _ => return Err(Invalid),
        };
        self.cursor = Some(next);
        Ok(result)
    }

    fn join(&mut self, row: &Value) -> Result<Row, WireError> {
        let earliest = number(&row["earliest_available_seq"])?;
        let start = number(&row["accepted_from_seq"])?;
        let boundary = number(&row["next_seq"])?;
        require(
            earliest <= start && start <= boundary && self.cursor.unwrap_or(earliest) == start,
        )?;
        let declaration = row
            .get("stream_context")
            .map(|data| {
                let seq = number(&row["context_seq"])?;
                require(seq < boundary)?;
                decode::declaration(data, seq, number(&row["context_age_ns"])?)
            })
            .transpose()?;
        // Exactly nine mandatory keys and either all three optional ones or none.
        let fields = row.as_object().ok_or(Invalid)?.len();
        require(fields == if declaration.is_some() { 12 } else { 9 })?;
        self.cursor = Some(start);
        self.boundary = Some(boundary);
        Ok(Row::Context {
            boundary,
            declaration,
        })
    }
}
