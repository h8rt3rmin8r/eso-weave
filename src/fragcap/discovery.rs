//! Read-only discovery of the local Fragcap ESO supervisor.

use super::{Status, Target};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(super) use windows::{current_target, Discovery};

// A subscription compares all five fields. A reused port cannot revive an
// earlier generation. Neither descriptors nor tokens are diagnostic values.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Descriptor {
    pub(super) plugin_id: String,
    pub(super) host_session_id: String,
    pub(super) run_id: String,
    pub(super) generation: String,
    pub(super) port: u16,
}

#[cfg(not(windows))]
pub(super) struct Discovery;

#[cfg(not(windows))]
impl Discovery {
    pub(super) fn new() -> Self {
        Self
    }

    pub(super) fn changed(&mut self) -> bool {
        false
    }

    pub(super) fn scan(&mut self) -> Result<Descriptor, Status> {
        Err(Status::Unavailable("Fragcap discovery requires Windows"))
    }

    pub(super) fn token_for(&mut self, _: &Descriptor) -> Result<String, Status> {
        Err(Status::Unavailable("Fragcap discovery requires Windows"))
    }
}

#[cfg(not(windows))]
pub(super) fn current_target() -> Option<Target> {
    None
}

#[cfg(any(windows, test))]
const INVALID: Status = Status::Unavailable("Invalid Fragcap discovery record");

#[cfg(any(windows, test))]
fn parse(bytes: &[u8], generation: &str) -> Result<Descriptor, Status> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Record {
        version: u64,
        stream_version: u64,
        plugin_id: String,
        host_session_id: String,
        run_id: String,
        consumer_url: String,
        token_file: String,
        generation: String,
    }

    // Serde also accepts a positional array for a derived struct. The published
    // contract allows only a JSON object with unique, named fields.
    if bytes.len() > 4096 || !bytes.trim_ascii_start().starts_with(b"{") {
        return Err(INVALID);
    }
    let row: Record = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    if row.version != 1 || row.stream_version != 2 {
        return Err(Status::Unavailable("Incompatible Fragcap protocol"));
    }
    if row.plugin_id != "eso.private"
        || row.host_session_id.is_empty()
        || row.run_id.is_empty()
        || row.token_file != "runs/access.token"
        || row.generation != generation
        || !valid_generation(generation)
    {
        return Err(INVALID);
    }
    let port = row
        .consumer_url
        .strip_prefix("ws://127.0.0.1:")
        .filter(|s| s.len() <= 5 && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|p| *p != 0)
        .ok_or(INVALID)?;
    Ok(Descriptor {
        plugin_id: row.plugin_id,
        host_session_id: row.host_session_id,
        run_id: row.run_id,
        generation: row.generation,
        port,
    })
}

#[cfg(any(windows, test))]
fn valid_generation(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(any(windows, test))]
fn credential(bytes: &[u8]) -> Option<String> {
    if bytes.len() > 256 {
        return None;
    }
    let token = std::str::from_utf8(bytes.trim_ascii()).ok()?;
    ((32..=128).contains(&token.len())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')))
    .then(|| token.to_owned())
}

#[cfg(any(windows, test))]
fn observe_process(found: &mut Option<u32>, name: &[u16], pid: u32) -> Option<()> {
    let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
    let name = String::from_utf16_lossy(&name[..end]);
    if name.eq_ignore_ascii_case("eso64.exe") || name.eq_ignore_ascii_case("eso.exe") {
        if found.is_some() || pid == 0 {
            return None;
        }
        *found = Some(pid);
    }
    Some(())
}

#[cfg(test)]
mod tests;
