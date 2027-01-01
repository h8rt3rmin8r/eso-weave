//! Worker-owned game evidence. Rendering and hook callbacks never drive this clock.
pub mod local;
mod position;
pub use position::{PositionEvidence, SelfPosition};
pub(crate) use position::{PositionSample, POSITION_AGE_MS};

use std::collections::BTreeMap;

use super::{FocusObservation, GameRuntime};
use crate::pixelbus::{
    CombatSignal, CooldownSet, FishingSignal, LifeState, MenuSurface, MovementSignal,
    QuickslotState, ResourceSet, RollDodgeState, TravelState, UltimateTelemetry, WeaponBarSignal,
    WorldState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub game: u64,
    /// Unknown is sufficient for standalone use only.
    pub player: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Local,
    Beacon,
    Adapter(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub session: Session,
    pub source: Source,
    /// Local generation, increased for every replacement of this source.
    pub run: u64,
    pub order: u64,
    /// Source observation time translated to the worker's monotonic clock.
    pub observed_ms: u64,
    pub confidence: u8,
}

// Keep the key and its payload in one declaration. A source cannot label a
// numeric speed as evidence of sprinting, for example.
macro_rules! facts {
    ($($name:ident($ty:ty)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Kind { $($name),+ }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Fact { $($name($ty)),+ }

        impl Fact {
            pub fn kind(self) -> Kind {
                match self { $(Self::$name(_) => Kind::$name),+ }
            }
        }
    };
}

facts! {
    Runtime(GameRuntime), Focus(FocusObservation), Life(LifeState),
    World(WorldState), Travel(TravelState), Dodge(RollDodgeState),
    Menu(MenuSurface), Fishing(FishingSignal), Latency(u16),
    Weapon(WeaponBarSignal), Combat(CombatSignal), Movement(MovementSignal),
    Cooldowns(CooldownSet), Quickslot(QuickslotState), Resources(ResourceSet),
    Ultimate(UltimateTelemetry), Speed(u32), Position(SelfPosition),
}

impl Fact {
    // Unknown is a withdrawal, while an observed unsafe value (such as Dead)
    // remains authoritative. Composite values keep their per-field unknowns.
    fn unavailable(self) -> bool {
        match self {
            Self::Runtime(GameRuntime::Unknown)
            | Self::Focus(FocusObservation::Unknown)
            | Self::Life(LifeState::Unknown)
            | Self::World(WorldState::Unknown)
            | Self::Travel(TravelState::Unknown)
            | Self::Dodge(RollDodgeState::Unknown)
            | Self::Movement(MovementSignal::Unknown)
            | Self::Combat(CombatSignal::Unknown) => true,
            Self::Weapon(v) => v == WeaponBarSignal::new_unknown(),
            Self::Resources(v) => v == ResourceSet::new_unknown(),
            Self::Ultimate(v) => v == UltimateTelemetry::new_unknown(),
            Self::Cooldowns(v) => v == CooldownSet::new_unknown(),
            Self::Quickslot(v) => v == QuickslotState::new_unknown(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pulse {
    FishingStarted,
    BiteDetected,
    FishingStopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub pulse: Pulse,
    pub stamp: Stamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    Fact(Fact),
    Invalidate(Kind),
    Event(Pulse),
    History,
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub sources: &'static [Source],
    pub max_age_ms: u64,
    pub min_confidence: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub value: Fact,
    pub stamp: Stamp,
    /// Unchanged, continuously valid refreshes keep the same first order.
    pub since: u64,
}

#[derive(Default)]
struct Stream {
    run: u64,
    cursor: Option<u64>,
    last_observed_ms: u64,
    current: BTreeMap<Kind, Reading>,
    position: Option<PositionSample>,
}

/// Keeps at most one reading per configured source and meaning. Events are
/// handed straight to the caller, never saved as a queue for a future frame.
pub struct Observations {
    session: Session,
    beacon_age_ms: u64,
    streams: BTreeMap<Source, Stream>,
    rules: BTreeMap<Kind, Rule>,
}

impl Observations {
    /// A copied event loses authority as soon as the source advances or exits.
    pub(crate) fn is_current(&self, event: Occurrence, now_ms: u64) -> bool {
        let s = event.stamp;
        s.session == self.session
            && self.streams.get(&s.source).is_some_and(|stream| {
                stream.run == s.run && stream.cursor == Some(s.order) && !stream.current.is_empty()
            })
            && now_ms
                .checked_sub(s.observed_ms)
                .is_some_and(|age| age <= self.beacon_age_ms)
    }

    pub fn new(session: Session, beacon_age_ms: u64) -> Self {
        Self {
            session,
            beacon_age_ms,
            streams: BTreeMap::new(),
            rules: BTreeMap::new(),
        }
    }

    pub fn session(&self) -> Session {
        self.session
    }

    pub fn reset(&mut self, session: Session) {
        self.session = session;
        self.streams.clear();
    }

    pub fn set_rule(&mut self, kind: Kind, rule: Rule) {
        self.rules.insert(kind, rule);
        for stream in self.streams.values_mut() {
            stream.current.remove(&kind);
        }
    }

    fn rule(&self, kind: Kind) -> Rule {
        self.rules.get(&kind).copied().unwrap_or(match kind {
            Kind::Runtime | Kind::Focus => Rule {
                sources: &[Source::Local],
                max_age_ms: 2000,
                min_confidence: 100,
            },
            Kind::Position => Rule {
                sources: &[Source::Adapter("fragcap")],
                max_age_ms: POSITION_AGE_MS,
                min_confidence: 100,
            },
            Kind::Speed => Rule {
                sources: &[],
                max_age_ms: 0,
                min_confidence: 100,
            },
            _ => Rule {
                sources: &[Source::Beacon],
                max_age_ms: self.beacon_age_ms,
                min_confidence: 100,
            },
        })
    }

    /// A trusted lifecycle notification, never inferred from a data record.
    pub fn start(&mut self, source: Source, run: u64) {
        if self.streams.get(&source).is_some_and(|s| s.run >= run) {
            return;
        }
        self.streams.insert(
            source,
            Stream {
                run,
                ..Stream::default()
            },
        );
    }

    pub fn invalidate(&mut self, source: Source) {
        if let Some(s) = self.streams.get_mut(&source) {
            s.current.clear();
        }
    }

    pub fn get(&self, kind: Kind, now_ms: u64) -> Option<Reading> {
        let rule = self.rule(kind);
        rule.sources.iter().find_map(|src| {
            let stream = self.streams.get(src)?;
            let reading = stream.current.get(&kind)?;
            if kind == Kind::Position && !self.current_position(stream, reading, now_ms) {
                return None;
            }
            let age = now_ms.checked_sub(reading.stamp.observed_ms)?;
            (age <= rule.max_age_ms).then_some(*reading)
        })
    }

    /// An adapter supplies contiguous live order, excluding retained history.
    /// A cursor gap drops the old evidence before accepting a new baseline.
    pub fn publish(&mut self, stamp: Stamp, update: Update, now_ms: u64) -> Option<Occurrence> {
        if stamp.session != self.session
            || update == Update::History
            || (matches!(stamp.source, Source::Adapter(_)) && self.session.player.is_none())
            || stamp.observed_ms > now_ms
            || stamp.confidence > 100
        {
            return None;
        }
        self.apply(stamp, update, now_ms)
    }

    fn apply(&mut self, stamp: Stamp, update: Update, now_ms: u64) -> Option<Occurrence> {
        let stream = self.streams.get_mut(&stamp.source)?;
        if stream.run != stamp.run || stream.cursor.is_some_and(|last| stamp.order <= last) {
            return None;
        }
        if stream
            .cursor
            .is_some_and(|last| last.checked_add(1) != Some(stamp.order))
        {
            stream.current.clear();
        }
        stream.cursor = Some(stamp.order);
        if stamp.observed_ms < stream.last_observed_ms {
            return None;
        }
        stream.last_observed_ms = stamp.observed_ms;
        match update {
            Update::Fact(value) => {
                let kind = value.kind();
                let rule = self.rule(kind);
                if !rule.sources.contains(&stamp.source) {
                    return None;
                }
                let stream = self.streams.get_mut(&stamp.source)?;
                if value.unavailable()
                    || stamp.confidence < rule.min_confidence
                    || now_ms - stamp.observed_ms > rule.max_age_ms
                {
                    stream.current.remove(&kind);
                    return None;
                }
                let since = stream
                    .current
                    .get(&kind)
                    .filter(|r| r.value == value && now_ms - r.stamp.observed_ms <= rule.max_age_ms)
                    .map_or(stamp.order, |r| r.since);
                stream.current.insert(
                    kind,
                    Reading {
                        value,
                        stamp,
                        since,
                    },
                );
            }
            Update::Invalidate(kind) => {
                stream.current.remove(&kind);
            }
            // Only the decoder currently establishes these three occurrences.
            Update::Event(pulse)
                if stamp.source == Source::Beacon
                    && stamp.confidence == 100
                    && now_ms - stamp.observed_ms <= self.beacon_age_ms =>
            {
                if stream
                    .current
                    .values()
                    .any(|r| now_ms - r.stamp.observed_ms <= self.beacon_age_ms)
                {
                    return Some(Occurrence { pulse, stamp });
                }
            }
            Update::Event(_) | Update::History => {}
        }
        None
    }
}
