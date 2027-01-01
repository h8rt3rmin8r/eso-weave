//! Only this layer translates verified delivery into a candidate fact.
//! A cursor is not a clock and a declaration cannot renew a measurement.
use super::{
    discovery::Descriptor,
    source_age_ms,
    wire::{Declaration, Kind, Position, Row, Wire, WireError},
    Control, Status, Target,
};
use crate::game::observations::{PositionEvidence, PositionSample, SelfPosition, POSITION_AGE_MS};

const DECLARATION_AGE_MS: u64 = 5000;
const STALE: Status = Status::Unavailable("Position expired");
const CLOCK: Status = Status::Unavailable("Position clock unavailable");
const GAP: Status = Status::Unavailable("Waiting for health after a gap");

#[derive(Clone, Copy)]
pub(super) struct Receipt {
    pub ms: u64,
    pub wall_ns: u64,
}

struct Health {
    declaration: Declaration,
    until_ms: Option<u64>,
}

impl Health {
    fn check(&self, ms: u64, target: Option<Target>) -> Result<u64, Status> {
        let d = &self.declaration;
        if d.origin != "live" || d.session_mode != "Play" {
            return Err(Status::Unavailable("Feed is not live Play"));
        }
        if d.health != "healthy" || self.until_ms.is_none_or(|until| ms > until) {
            return Err(Status::Unavailable("Producer health unavailable"));
        }
        if target.is_none() || target != d.target {
            return Err(Status::Unavailable("No unique matching ESO process"));
        }
        if d.catalog_sha256.is_none() || d.catalog_revision.is_none() {
            return Err(Status::Unavailable("Missing catalog identity"));
        }
        d.clock
            .as_ref()
            .filter(|c| {
                c.basis == "capture_clock" && c.uncertainty_ns <= POSITION_AGE_MS * 1_000_000
            })
            .map(|c| c.uncertainty_ns)
            .ok_or(CLOCK)
    }
}

pub(super) struct Feed {
    pub descriptor: Descriptor,
    control: Control,
    revision: u64,
    wire: Wire,
    boundary: Option<u64>,
    high_water: u64,
    qualified: bool,
    health: Option<Health>,
    join_ms: u64,
    last_gap: Option<u64>,
    last_measurement: Option<u64>,
    last_receipt: Option<u64>,
    last_valid_ms: Option<u64>,
    pub ended: bool,
}

impl Feed {
    pub fn new(descriptor: Descriptor, control: Control, revision: u64) -> Self {
        Self {
            wire: Wire::new(&descriptor, None),
            descriptor,
            control,
            revision,
            boundary: None,
            high_water: 0,
            qualified: false,
            health: None,
            join_ms: 0,
            last_gap: None,
            last_measurement: None,
            last_receipt: None,
            last_valid_ms: None,
            ended: false,
        }
    }

    pub fn rejoin(&mut self, ms: u64) {
        self.wire = Wire::new(&self.descriptor, self.wire.cursor());
        self.health = None;
        self.qualified = false;
        self.boundary = None;
        self.join_ms = ms;
        self.last_valid_ms = None;
    }

    pub fn subscribe(&self, token: &str) -> String {
        self.wire.subscribe(token)
    }
    pub fn joined(&self) -> bool {
        self.boundary.is_some()
    }

    fn withdraw(&mut self, status: Status) {
        self.last_valid_ms = None;
        self.control.report(self.revision, status);
    }

    fn replace(&mut self, d: Option<Declaration>, receipt: Receipt) {
        if self.health.as_ref().is_some_and(|old| {
            d.as_ref().is_none_or(|next| {
                old.declaration.target != next.target
                    || old.declaration.catalog_sha256 != next.catalog_sha256
                    || old.declaration.catalog_revision != next.catalog_revision
                    || old.declaration.clock != next.clock
            })
        }) {
            self.withdraw(Status::Waiting);
        }
        self.health = d.map(|declaration| {
            let age = match declaration.reported_at_ns {
                Some(observed) => declaration
                    .clock
                    .as_ref()
                    .and_then(|c| source_age_ms(receipt.wall_ns, observed, c.uncertainty_ns))
                    .unwrap_or(u64::MAX),
                None => declaration.age_ns.div_ceil(1_000_000),
            };
            let until_ms = DECLARATION_AGE_MS
                .checked_sub(age)
                .map(|left| receipt.ms.saturating_add(left));
            Health {
                declaration,
                until_ms,
            }
        });
    }

    fn eligible(&self, ms: u64, target: Option<Target>) -> Result<(&Health, u64), Status> {
        if self.wire.cursor() < self.boundary {
            return Err(Status::CatchingUp);
        }
        if self.last_gap.is_some_and(|gap| {
            self.health
                .as_ref()
                .is_none_or(|h| h.declaration.seq <= gap)
        }) {
            return Err(GAP);
        }
        let health = self
            .health
            .as_ref()
            .ok_or(Status::Unavailable("Waiting for live declaration"))?;
        Ok((health, health.check(ms, target)?))
    }

    pub fn tick(&mut self, ms: u64, target: Option<Target>) {
        if let Err(status) = self.eligible(ms, target) {
            self.qualified = false;
            self.withdraw(status);
        } else if !self.qualified {
            self.qualified = true;
            self.withdraw(Status::Waiting);
        } else if self
            .last_valid_ms
            .is_some_and(|last| ms > last.saturating_add(POSITION_AGE_MS))
        {
            self.withdraw(STALE);
        }
    }

    pub fn accept(
        &mut self,
        data: &[u8],
        receipt: Receipt,
        target: Option<Target>,
    ) -> Result<(), WireError> {
        let previous = self.wire.cursor();
        let row = match self.wire.accept(data) {
            // Only an identity-checked error with consistent cursor bounds
            // permits us to abandon progress within the same generation.
            Err(WireError::Expired) => {
                self.wire = Wire::new(&self.descriptor, None);
                return Err(WireError::Expired);
            }
            result => result?,
        };
        let mut sample = None;
        match row {
            Row::Context {
                boundary,
                mut declaration,
            } => {
                if boundary < self.high_water {
                    self.wire = Wire::new(&self.descriptor, previous);
                    return Err(WireError::Invalid);
                }
                self.high_water = boundary;
                self.boundary = Some(boundary);
                if let Some(d) = &mut declaration {
                    // Snapshot age excludes transit. Charge the entire exchange.
                    d.age_ns = d.age_ns.saturating_add(
                        receipt
                            .ms
                            .saturating_sub(self.join_ms)
                            .saturating_mul(1_000_000),
                    );
                }
                self.replace(declaration, receipt);
                self.withdraw(Status::Waiting);
            }
            Row::Event {
                seq,
                kind: Kind::Gap,
                ..
            } => {
                self.last_gap = Some(self.last_gap.map_or(seq, |old| old.max(seq)));
            }
            Row::Event {
                historical: false,
                kind: Kind::Health(Some(d)),
                ..
            } => {
                self.tick(receipt.ms, target);
                self.replace(Some(d), receipt);
                if self.last_valid_ms.is_none() {
                    self.withdraw(Status::Waiting)
                }
            }
            Row::Event {
                historical: false,
                kind: Kind::MissingPosition,
                ..
            } => self.withdraw(Status::Unavailable("Position unavailable")),
            Row::Event {
                historical: false,
                kind: Kind::Position(p),
                seq,
            } => sample = Some((seq, p)),
            Row::Event {
                historical: true,
                kind: Kind::Position(p),
                ..
            } if p.time_basis == "capture_clock" => {
                // Keep only an ordering watermark. Repeating the last buffered
                // measurement under a new delivery number cannot make it live.
                self.last_measurement = self.last_measurement.max(Some(p.observed_at_ns));
            }
            Row::State => {
                self.ended = true;
                self.withdraw(Status::Unavailable("Feed ended"));
                return Ok(());
            }
            Row::Event { .. } | Row::Progress => {}
        }
        self.high_water = self.high_water.max(self.wire.cursor().unwrap_or_default());
        self.tick(receipt.ms, target);
        if let Some((seq, p)) = sample {
            if let Err(reason) = self.publish(seq, p, receipt, target) {
                self.withdraw(reason);
            }
        }
        Ok(())
    }

    fn publish(
        &mut self,
        seq: u64,
        p: Position,
        t: Receipt,
        target: Option<Target>,
    ) -> Result<(), Status> {
        let (health, uncertainty_ns) = self.eligible(t.ms, target)?;
        let d = &health.declaration;
        if d.catalog_sha256.as_ref() != Some(&p.catalog_sha256)
            || d.catalog_revision != Some(p.catalog_revision)
            || p.confidence.as_deref() != Some("corroborated")
            || p.coverage != "inferred_from_qualified_rule"
        {
            return Err(Status::Unavailable("Position evidence unconfirmed"));
        }
        if p.time_basis != "capture_clock"
            || self
                .last_measurement
                .is_some_and(|prev| p.observed_at_ns <= prev)
            || self.last_receipt.is_some_and(|prev| t.wall_ns < prev)
        {
            return Err(CLOCK);
        }
        let age = source_age_ms(t.wall_ns, p.observed_at_ns, uncertainty_ns).ok_or(CLOCK)?;
        let observed_ms =
            t.ms.checked_sub(age)
                .filter(|_| age <= POSITION_AGE_MS)
                .ok_or(STALE)?;
        // A wall clock adjustment can make increasing capture timestamps
        // regress on the worker clock. Never silently skip an intervening fix.
        if self.last_valid_ms.is_some_and(|last| observed_ms < last) {
            return Err(CLOCK);
        }
        let declaration_until_ms = health.until_ms.ok_or(STALE)?;
        let value = SelfPosition::new(
            [p.x, p.y, p.z],
            p.speed_units_per_s,
            p.segment,
            p.continuity,
        )
        .ok_or(STALE)?;
        let evidence = PositionEvidence {
            seq,
            received_ms: t.ms,
            observed_at_ns: p.observed_at_ns,
            uncertainty_ns,
            time_basis: p.time_basis,
            connection: p.connection,
            feed: p.feed,
            definition_code: p.definition_code,
            catalog_evidence: p.catalog_evidence,
            catalog_sha256: p.catalog_sha256,
            catalog_revision: p.catalog_revision,
            definition_id: p.definition_id,
            definition_revision: p.definition_revision,
            confidence: p
                .confidence
                .ok_or(Status::Unavailable("Missing position confidence"))?,
            coverage: p.coverage,
        };
        self.last_measurement = Some(p.observed_at_ns);
        self.last_receipt = Some(t.wall_ns);
        self.last_valid_ms = Some(observed_ms);
        self.control
            .offer(self.revision, |run, valid| PositionSample {
                value,
                evidence,
                observed_ms,
                declaration_until_ms,
                run,
                valid,
            });
        Ok(())
    }
}
