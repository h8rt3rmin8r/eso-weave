//! A self reading is bound to one uninterrupted local world activation.
//! This association must never restart unrelated controller deadlines.
use super::{Fact, Kind, Observations, Reading, Session, Source, Stamp, Stream, Update};
use crate::game::GameRuntime;
use crate::pixelbus::WorldState;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub(crate) const POSITION_AGE_MS: u64 = 1000;

#[derive(Clone, Copy, PartialEq)]
pub struct SelfPosition {
    xyz: [f64; 3],
    speed: Option<f64>,
    // First local order with this uninterrupted position identity. Unlike
    // Reading::since this survives changes to coordinates and speed.
    pub(crate) chain: u64,
    pub segment: u64,
    pub continuity: &'static str,
}

// The private coordinates and speed are finite by construction.
impl Eq for SelfPosition {}

impl std::fmt::Debug for SelfPosition {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.write_str("SelfPosition")
    }
}

impl SelfPosition {
    pub(crate) fn new(
        xyz: [f64; 3],
        speed: Option<f64>,
        segment: u64,
        continuity: &'static str,
    ) -> Option<Self> {
        (xyz.iter().all(|v| v.is_finite()) && speed.is_none_or(|v| v.is_finite() && v >= 0.0))
            .then_some(Self {
                xyz,
                speed,
                chain: 0,
                segment,
                continuity,
            })
    }

    pub fn xyz(self) -> [f64; 3] {
        self.xyz
    }

    pub fn speed_units_per_s(self) -> Option<f64> {
        self.speed
    }
}

/// Only available alongside the corresponding current reading. Never logged.
pub struct PositionEvidence {
    pub seq: u64,
    /// Worker clock on delivery, distinct from the estimated capture time.
    pub(crate) received_ms: u64,
    pub observed_at_ns: u64,
    pub time_basis: String,
    pub uncertainty_ns: u64,
    pub catalog_sha256: String,
    pub catalog_revision: u64,
    pub definition_id: String,
    pub definition_code: String,
    pub catalog_evidence: String,
    pub feed: String,
    pub definition_revision: u64,
    pub confidence: String,
    pub coverage: String,
    pub(crate) connection: String,
}

pub(crate) struct PositionSample {
    pub value: SelfPosition,
    pub evidence: PositionEvidence,
    pub observed_ms: u64,
    pub declaration_until_ms: u64,
    pub run: u64,
    pub valid: Arc<AtomicBool>,
}

impl PositionSample {
    fn current(&self, now_ms: u64) -> bool {
        self.valid.load(Ordering::Acquire)
            && now_ms <= self.declaration_until_ms
            && now_ms
                .checked_sub(self.observed_ms)
                .is_some_and(|age| age <= POSITION_AGE_MS)
    }
}

impl Observations {
    pub fn position_evidence(&self, now_ms: u64) -> Option<&PositionEvidence> {
        let reading = self.get(Kind::Position, now_ms)?;
        Some(
            &self
                .streams
                .get(&reading.stamp.source)?
                .position
                .as_ref()?
                .evidence,
        )
    }

    pub(super) fn active_world(&self, now_ms: u64) -> Option<u64> {
        let world = self.get(Kind::World, now_ms)?;
        (world.stamp.source == Source::Beacon && world.value == Fact::World(WorldState::Active))
            .then_some(world.since)
    }

    fn player(&self, now_ms: u64) -> Option<u64> {
        (self.get(Kind::Runtime, now_ms)?.value == Fact::Runtime(GameRuntime::Active))
            .then(|| self.active_world(now_ms))?
    }

    pub(super) fn current_position(&self, stream: &Stream, reading: &Reading, now_ms: u64) -> bool {
        stream.position.as_ref().is_some_and(|p| p.current(now_ms))
            && self
                .player(now_ms)
                .is_some_and(|id| Some(id) == reading.stamp.session.player)
    }

    pub(super) fn bind_position(&mut self, mut sample: PositionSample, now_ms: u64) {
        let Some(player) = self.player(now_ms) else {
            return;
        };
        if !sample.current(now_ms) {
            return;
        }
        let source = Source::Adapter("fragcap");
        self.start(source, sample.run);
        let Some(stream) = self.streams.get_mut(&source) else {
            return;
        };
        if stream.run != sample.run || sample.observed_ms < stream.last_observed_ms {
            return;
        }
        // A speed estimate spans two observations. Only expose it after
        // both ends of the interval belonged to this same continuous source.
        let prior = stream.position.as_ref().filter(|p| {
            p.current(now_ms)
                && p.value.segment == sample.value.segment
                && p.evidence.connection == sample.evidence.connection
                && p.evidence.feed == sample.evidence.feed
                && p.evidence.catalog_sha256 == sample.evidence.catalog_sha256
                && p.evidence.catalog_revision == sample.evidence.catalog_revision
                && p.evidence.definition_code == sample.evidence.definition_code
                && p.evidence.definition_id == sample.evidence.definition_id
                && p.evidence.definition_revision == sample.evidence.definition_revision
                && p.evidence.observed_at_ns < sample.evidence.observed_at_ns
                && stream
                    .current
                    .get(&Kind::Position)
                    .is_some_and(|r| r.stamp.session.player == Some(player))
        });
        let order = stream.cursor.unwrap_or_default() + 1;
        if let Some(p) = prior.filter(|_| sample.value.continuity == "continuous") {
            sample.value.chain = p.value.chain;
        } else {
            sample.value.chain = order;
            sample.value.speed = None;
            stream.current.remove(&Kind::Position);
        }
        let stamp = Stamp {
            source,
            session: Session {
                game: self.session.game,
                player: Some(player),
            },
            run: sample.run,
            order,
            observed_ms: sample.observed_ms,
            confidence: 100,
        };
        self.apply(stamp, Update::Fact(Fact::Position(sample.value)), now_ms);
        if let Some(stream) = self.streams.get_mut(&source) {
            stream.position = Some(sample);
        }
    }
}
