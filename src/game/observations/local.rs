//! Local process and PixelBeacon evidence on the reader worker's clock.
use super::{Fact, Kind, Observations, Occurrence, Pulse, Session, Source, Stamp, Update};
use crate::game::{FocusObservation, GameRuntime, ProcessObservation};
use crate::pixelbus::{FishingSignal, PixelBusEvent, PixelReadings, WorldState};

/// The two publishers have separate cursors. Neither can renew the other's facts.
pub struct LocalObservations {
    view: Observations,
    active: bool,
    beacon_since_ms: u64,
    local_order: u64,
    beacon_order: u64,
    world_since_ms: Option<u64>,
}

impl LocalObservations {
    pub fn new(heartbeat_timeout_ms: u64) -> Self {
        let session = Session {
            game: 0,
            player: None,
        };
        let mut view = Observations::new(session, heartbeat_timeout_ms);
        view.start(Source::Local, session.game);
        Self {
            view,
            active: false,
            beacon_since_ms: 0,
            local_order: 0,
            beacon_order: 0,
            world_since_ms: None,
        }
    }

    pub fn view(&self) -> &Observations {
        &self.view
    }

    pub fn set_timeout(&mut self, value: u64) {
        self.view.beacon_age_ms = value;
    }

    /// Configuration resets revoke cast evidence without reporting a game event.
    pub fn invalidate_fishing(&mut self, now_ms: u64) {
        if self.active && now_ms >= self.beacon_since_ms {
            self.publish(Source::Beacon, Update::Invalidate(Kind::Fishing), now_ms);
        }
    }

    /// Drop all decoder evidence without changing local runtime or focus.
    pub fn invalidate_beacon(&mut self) {
        self.view.invalidate(Source::Beacon);
        self.world_since_ms = None;
    }

    /// Match the reader reset boundary. Losing focus alone preserves the session.
    pub fn processes(&mut self, process: ProcessObservation, now_ms: u64) {
        let runtime = process.runtime();
        let active = runtime == GameRuntime::Active;
        if self.active != active {
            self.active = active;
            self.beacon_since_ms = now_ms;
            self.world_since_ms = None;
            let game = self.view.session().game + 1;
            self.view.reset(Session { game, player: None });
            self.view.start(Source::Local, game);
            if active {
                self.view.start(Source::Beacon, game);
            }
            self.local_order = 0;
            self.beacon_order = 0;
        }
        let focus = if active {
            process.focus
        } else {
            FocusObservation::Unknown
        };
        for value in [Fact::Runtime(runtime), Fact::Focus(focus)] {
            self.publish(Source::Local, Update::Fact(value), now_ms);
        }
    }

    fn publish(&mut self, source: Source, update: Update, now_ms: u64) -> Option<Occurrence> {
        if let Update::Fact(Fact::World(world)) = update {
            if world != WorldState::Active {
                self.world_since_ms = None;
            } else if self.view.active_world(now_ms).is_none() {
                self.world_since_ms = Some(now_ms);
            }
        }
        let order = match source {
            Source::Local => &mut self.local_order,
            Source::Beacon => &mut self.beacon_order,
            Source::Adapter(_) => return None,
        };
        *order += 1;
        let session = self.view.session();
        let stamp = Stamp {
            source,
            session,
            run: session.game,
            order: *order,
            observed_ms: now_ms,
            confidence: 100,
        };
        self.view.publish(stamp, update, now_ms)
    }

    pub(crate) fn position(&mut self, sample: super::PositionSample, now_ms: u64) {
        // No position from before this activation can identify its player.
        if self
            .world_since_ms
            .is_some_and(|start| sample.observed_ms > start)
        {
            self.view.bind_position(sample, now_ms);
        }
    }

    /// Apply a single ordered change before the controller sees it. A pulse
    /// observes its B1 reading and all preceding changes, never a later Alive.
    pub fn event(&mut self, event: PixelBusEvent, now_ms: u64) -> Option<Occurrence> {
        use PixelBusEvent as E;
        if !self.active || now_ms < self.beacon_since_ms {
            return None;
        }
        self.beacon_since_ms = now_ms;
        let value = match event {
            E::Heartbeat | E::Layout(_) | E::Bindings(_) => return None,
            E::SignalLost => {
                self.invalidate_beacon();
                return None;
            }
            E::FishingStarted => {
                return self.fishing(FishingSignal::Waiting, Pulse::FishingStarted, now_ms)
            }
            E::BiteDetected => {
                return self.fishing(FishingSignal::Bite, Pulse::BiteDetected, now_ms)
            }
            E::FishingStopped => {
                return self.fishing(FishingSignal::None, Pulse::FishingStopped, now_ms)
            }
            E::MenuGate(None) => {
                return self.publish(Source::Beacon, Update::Invalidate(Kind::Menu), now_ms)
            }
            E::MenuGate(Some(menu)) => Fact::Menu(menu),
            E::Life(v) => Fact::Life(v),
            E::World(v) => Fact::World(v),
            E::RollDodge(v) => Fact::Dodge(v),
            E::Travel(v) => Fact::Travel(v),
            E::Latency(v) => Fact::Latency(v),
            E::WeaponBar(v) => Fact::Weapon(v),
            E::Combat(v) => Fact::Combat(v),
            E::Movement(v) => Fact::Movement(v),
            E::Cooldowns(v) => Fact::Cooldowns(v),
            E::Quickslot(v) => Fact::Quickslot(v),
            E::Resources(v) => Fact::Resources(v),
            E::Ultimate(v) => Fact::Ultimate(v),
        };
        self.publish(Source::Beacon, Update::Fact(value), now_ms)
    }

    fn fishing(&mut self, signal: FishingSignal, pulse: Pulse, now_ms: u64) -> Option<Occurrence> {
        self.publish(Source::Beacon, Update::Fact(Fact::Fishing(signal)), now_ms);
        self.publish(Source::Beacon, Update::Event(pulse), now_ms)
    }

    /// Refresh the facts decoded before B1. A delayed recovery must remain
    /// invisible until the reader's explicit Life event at the end of the sample.
    pub(crate) fn refresh_gates(&mut self, readings: &PixelReadings, defer_life: bool) {
        let now = readings.observed_at_ms;
        if !self.active || now < self.beacon_since_ms {
            return;
        }
        self.beacon_since_ms = now;
        if !defer_life {
            self.publish(Source::Beacon, Update::Fact(Fact::Life(readings.life)), now);
        }
        for update in [
            Update::Fact(Fact::World(readings.world)),
            Update::Fact(Fact::Dodge(readings.roll_dodge)),
            Update::Fact(Fact::Travel(readings.travel)),
            readings.menu.map_or(Update::Invalidate(Kind::Menu), |v| {
                Update::Fact(Fact::Menu(v))
            }),
        ] {
            self.publish(Source::Beacon, update, now);
        }
    }

    /// Refresh a complete sample when no event consumer needs intermediate views.
    pub fn refresh(&mut self, readings: PixelReadings) {
        self.refresh_gates(&readings, false);
        self.refresh_payload(readings);
    }

    /// Remaining blocks follow the fishing edge. A missing value withdraws
    /// evidence even if the change detector retained its previous reading.
    pub(crate) fn refresh_payload(&mut self, readings: PixelReadings) {
        let now = readings.observed_at_ms;
        if !self.active || now < self.beacon_since_ms {
            return;
        }
        self.beacon_since_ms = now;
        let optional =
            |kind, value: Option<Fact>| value.map_or(Update::Invalidate(kind), Update::Fact);
        for update in [
            Update::Fact(Fact::Fishing(readings.fishing)),
            optional(Kind::Latency, readings.latency.map(Fact::Latency)),
            optional(Kind::Weapon, readings.weapon.map(Fact::Weapon)),
            Update::Fact(Fact::Combat(readings.combat)),
            Update::Fact(Fact::Movement(readings.movement)),
            Update::Fact(Fact::Cooldowns(readings.cooldowns)),
            Update::Fact(Fact::Quickslot(readings.quickslot)),
            Update::Fact(Fact::Resources(readings.resources)),
            Update::Fact(Fact::Ultimate(readings.ultimate)),
        ] {
            self.publish(Source::Beacon, update, now);
        }
    }
}
