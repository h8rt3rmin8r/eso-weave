//! Opt-in read-only Fragcap client.
mod discovery;
mod evidence;
#[cfg(test)]
mod tests;
mod transport;
mod wire;
use crate::game::observations::{local::LocalObservations, Kind, PositionSample};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
pub use transport::Runtime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    pid: u32,
    creation_time_100ns: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Off,
    Waiting,
    CatchingUp,
    Live,
    Unavailable(&'static str),
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Waiting => "Waiting",
            Self::CatchingUp => "Catching up",
            Self::Live => "Live",
            Self::Unavailable(reason) => reason,
        }
    }
}

struct Inbox {
    revision: u64,
    status: Status,
    closed: bool,
    failed: bool,
    run: u64,
    valid: Option<Arc<AtomicBool>>,
    queue: VecDeque<PositionSample>,
}

impl Inbox {
    fn retire(&mut self, status: Status) {
        if let Some(valid) = self.valid.take() {
            valid.store(false, Ordering::Release);
        }
        self.queue.clear();
        self.status = status;
    }
}

#[derive(Clone)]
pub struct Control {
    inbox: Arc<Mutex<Inbox>>,
    wake: watch::Sender<()>,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            inbox: Arc::new(Mutex::new(Inbox {
                revision: 0,
                status: Status::Off,
                closed: false,
                failed: false,
                run: 0,
                valid: None,
                queue: VecDeque::new(),
            })),
            wake: watch::channel(()).0,
        }
    }
}

impl Control {
    pub fn set_enabled(&self, enabled: bool) {
        let mut state = self.inbox.lock().unwrap();
        if !state.closed && (state.status != Status::Off) != enabled {
            state.revision += 1;
            let status = if !enabled {
                Status::Off
            } else if state.failed {
                Status::Unavailable("Feed worker unavailable")
            } else {
                Status::Waiting
            };
            state.retire(status);
            self.wake.send_replace(());
        }
    }

    pub fn status(&self) -> Status {
        self.inbox.lock().unwrap().status
    }

    fn revision(&self) -> u64 {
        self.inbox.lock().unwrap().revision
    }

    fn report(&self, revision: u64, status: Status) {
        let mut state = self.inbox.lock().unwrap();
        if state.revision == revision && state.status != Status::Off {
            state.retire(status);
        }
    }

    fn shutdown(&self) {
        let mut state = self.inbox.lock().unwrap();
        state.closed = true;
        state.revision += 1;
        state.retire(Status::Off);
        self.wake.send_replace(());
    }

    fn failed(&self) {
        let mut state = self.inbox.lock().unwrap();
        state.failed = true;
        if state.status != Status::Off {
            state.retire(Status::Unavailable("Feed worker unavailable"));
        }
    }

    fn offer(&self, revision: u64, build: impl FnOnce(u64, Arc<AtomicBool>) -> PositionSample) {
        let mut state = self.inbox.lock().unwrap();
        if state.revision != revision || state.status == Status::Off {
            return;
        }
        if state.queue.len() == 32 {
            state.retire(Status::Unavailable("Position queue overflow"));
            return;
        }
        if state.valid.is_none() {
            state.run += 1;
        }
        let valid = state
            .valid
            .get_or_insert_with(|| Arc::new(AtomicBool::new(true)))
            .clone();
        let sample = build(state.run, valid);
        state.queue.push_back(sample);
    }

    /// Called only by the reader. No file, process or socket work here.
    pub fn drain(&self, local: &mut LocalObservations, now_ms: u64) {
        self.drain_with(local, now_ms, now_ms, |_| {});
    }

    pub(crate) fn drain_with(
        &self,
        local: &mut LocalObservations,
        now_ms: u64,
        through: u64,
        mut observe: impl FnMut(&crate::game::observations::Observations),
    ) {
        let (queue, run) = {
            let mut state = self.inbox.lock().unwrap();
            if state.valid.is_none() {
                return;
            }
            // The worker can be preempted between reading its clock and
            // taking this lock. Keep later arrivals for the next drain.
            let ready = state
                .queue
                .partition_point(|p| p.evidence.received_ms <= through);
            let later = state.queue.split_off(ready);
            (std::mem::replace(&mut state.queue, later), state.run)
        };
        for sample in queue {
            local.position(sample, now_ms);
            // An intermediate return to the spot can break a departure streak.
            // Never run controller decisions while holding the inbox lock.
            observe(local.view());
        }
        let current = local
            .view()
            .get(Kind::Position, now_ms)
            .is_some_and(|r| r.stamp.run == run);
        let mut state = self.inbox.lock().unwrap();
        if state.run == run && state.valid.is_some() {
            state.status = if current {
                Status::Live
            } else {
                Status::Unavailable("Waiting for current player position")
            };
        }
    }
}

fn source_age_ms(receipt_ns: u64, observed_ns: u64, uncertainty: u64) -> Option<u64> {
    let upper = i128::from(receipt_ns) - i128::from(observed_ns) + i128::from(uncertainty);
    Some(u64::try_from(upper).ok()?.div_ceil(1_000_000))
}
