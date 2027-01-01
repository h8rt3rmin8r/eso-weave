//! A cancellation-only rule, scoped to a fishing request across casts.
use super::{Automation, Descriptor, Request, Scope, Trigger, View};
use crate::game::observations::{Fact, Kind, Stamp};

// Provisional policy for #349. These are map units and capture-clock time.
const RADIUS: f64 = 8.0;
const DWELL_NS: u64 = 500_000_000;
const MIN_SAMPLES: u8 = 3;

#[derive(Clone, Copy)]
struct Fix {
    stamp: Stamp,
    chain: u64,
    xyz: [f64; 3],
    captured: u64,
    uncertainty: u64,
}

impl Fix {
    fn current(view: View<'_>) -> Option<Self> {
        let reading = view.get(Kind::Position)?;
        let Fact::Position(value) = reading.value else {
            return None;
        };
        let evidence = view.facts.position_evidence(view.now_ms)?;
        Some(Self {
            stamp: reading.stamp,
            chain: value.chain,
            xyz: value.xyz(),
            captured: evidence.observed_at_ns,
            uncertainty: evidence.uncertainty_ns,
        })
    }
}

struct Spot {
    last: Stamp,
    chain: u64,
    origin: [f64; 3],
    outside: Option<(u64, u8)>,
}

#[derive(Default)]
pub(super) struct Departure {
    spot: Option<Spot>,
}

impl Automation for Departure {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "fishing.departure",
            required: &[Kind::Position],
            optional: &[],
            events: &[],
            timer: false,
        }
    }

    fn scope(&self) -> Scope {
        Scope::Fishing(|config| config.stop_on_departure)
    }

    fn decide(&mut self, view: View<'_>, trigger: Trigger) -> Option<Request> {
        let Trigger::Fishing { confirmed_cast } = trigger else {
            return None;
        };
        self.update(Fix::current(view)?, confirmed_cast)
            .then_some(Request::StopOnDeparture)
    }

    fn reset(&mut self) {
        self.spot = None;
    }
}

impl Departure {
    fn update(&mut self, fix: Fix, confirmed: bool) -> bool {
        let stamp = fix.stamp;
        if let Some(spot) = &self.spot {
            if spot.last == stamp {
                return false;
            }
            if spot.last.session != stamp.session
                || spot.last.source != stamp.source
                || spot.last.run != stamp.run
                || spot.chain != fix.chain
                || spot.last.order.checked_add(1) != Some(stamp.order)
            {
                self.spot = None;
            }
        }
        let Some(spot) = &mut self.spot else {
            if confirmed {
                self.spot = Some(Spot {
                    last: stamp,
                    chain: fix.chain,
                    origin: fix.xyz,
                    outside: None,
                });
            }
            return false;
        };
        spot.last = stamp;
        let squared: f64 = fix
            .xyz
            .into_iter()
            .zip(spot.origin)
            .map(|(v, origin)| {
                // Fixed-point decimals need not be exactly representable.
                // Only count distances clearly beyond the inclusive radius.
                let rounding = (v.abs() + origin.abs()) * f64::EPSILON * 4.;
                ((v - origin).abs() - rounding).max(0.).powi(2)
            })
            .sum();
        if squared <= RADIUS * RADIUS {
            spot.outside = None;
            return false;
        }
        // Compare the earliest possible end against the latest possible start.
        let (start, count) = spot
            .outside
            .get_or_insert((fix.captured.saturating_add(fix.uncertainty), 0));
        *count = count.saturating_add(1);
        *count >= MIN_SAMPLES
            && fix
                .captured
                .saturating_sub(fix.uncertainty)
                .saturating_sub(*start)
                >= DWELL_NS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::observations::{Session, Source, Stamp};

    fn sample(order: u64, ms: u64, z: f64) -> Fix {
        Fix {
            stamp: Stamp {
                session: Session {
                    game: 1,
                    player: Some(3),
                },
                source: Source::Adapter("test"),
                run: 1,
                order,
                observed_ms: ms,
                confidence: 100,
            },
            chain: 1,
            xyz: [0., 0., z],
            captured: ms * 1_000_000,
            uncertainty: 0,
        }
    }

    #[test]
    fn departure_excludes_decimal_coordinates_exactly_on_the_radius() {
        let mut d = Departure::default();
        assert!(!d.update(sample(1, 0, 4088.02), true));
        for (order, ms) in [(2, 50), (3, 300), (4, 550)] {
            assert!(!d.update(sample(order, ms, 4096.02), false));
        }
        assert!(!d.update(sample(5, 600, 4096.03), false));
        assert!(!d.update(sample(6, 850, 4096.03), false));
        assert!(d.update(sample(7, 1100, 4096.03), false));
    }

    #[test]
    fn departure_needs_three_distinct_outside_fixes_and_guaranteed_elapsed_time() {
        let mut d = Departure::default();
        assert!(!d.update(sample(1, 0, 0.), true));
        assert!(!d.update(sample(2, 10, 9.), false));
        assert!(!d.update(sample(3, 300, 8.), false));
        let mut first = sample(4, 600, -9.);
        first.uncertainty = 10_000_000;
        assert!(!d.update(first, false));
        assert!(!d.update(first, false));
        let mut next = sample(5, 1110, -10.);
        assert!(!d.update(next, false));
        next.stamp.order += 1;
        next.captured += 1;
        next.uncertainty = 2;
        assert!(!d.update(next, false));
        next.stamp.order += 1;
        next.captured += 1;
        assert!(d.update(next, false));
    }

    #[test]
    fn departure_never_bridges_a_new_chain_or_an_unobserved_reading() {
        for change in 0..5 {
            let mut d = Departure::default();
            assert!(!d.update(sample(1, 0, 0.), true));
            assert!(!d.update(sample(2, 10, 10.), false));
            assert!(!d.update(sample(3, 200, 10.), false));
            let mut last = sample(4, 550, 10.);
            match change {
                0 => last.chain += 1,
                1 => last.stamp.session.player = Some(4),
                2 => last.stamp.run += 1,
                3 => last.stamp.order += 1,
                _ => last.stamp.session.game += 1,
            }
            assert!(!d.update(last, false));
            assert!(d.spot.is_none());
            assert!(!d.update(last, true));
            assert!(d.spot.is_some());
        }
    }
}
