//! Built-in Rust features run on the observation worker, never on the input hook.
//! A feature may advise the controller about an existing operation. It gets no
//! input backend, raw keys, transport, controller lock or independent scheduler.
use crate::fishing::{FishingController, FishingSink};
use crate::game::observations::{
    Kind, Observations, Occurrence, Pulse, Reading, Session, Source, Stamp,
};
use crate::input::{FishingAuthorizationEpoch, FishingGates, NativeAction, NativeBindingState};

#[derive(Clone, Copy)]
pub struct Descriptor {
    pub id: &'static str,
    pub required: &'static [Kind],
    pub optional: &'static [Kind],
    pub events: &'static [Pulse],
    pub timer: bool,
}

#[derive(Clone, Copy)]
pub enum Trigger {
    Event(Occurrence),
    Timer,
}

#[derive(Clone, Copy)]
pub enum Request {
    Recast { until_ms: u64 },
    CancelRecast { until_ms: u64 },
}

impl Request {
    fn deadline(self) -> u64 {
        match self {
            Self::Recast { until_ms } | Self::CancelRecast { until_ms } => until_ms,
        }
    }
}

/// A feature owns its typed settings and transient state. The registry owns its
/// enabled flag and discards outstanding work when the feature is reset.
pub trait Automation: Send {
    fn descriptor(&self) -> Descriptor;
    fn decide(&mut self, view: View<'_>, trigger: Trigger) -> Option<Request>;
    fn reset(&mut self);
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    facts: &'a Observations,
    descriptor: Descriptor,
    pub now_ms: u64,
    pub pending_recast: Option<u64>,
}

impl View<'_> {
    pub fn get(&self, kind: Kind) -> Option<Reading> {
        if self.descriptor.required.contains(&kind) || self.descriptor.optional.contains(&kind) {
            self.facts.get(kind, self.now_ms)
        } else {
            None
        }
    }
}

struct Pending {
    operation: u64,
    request: Request,
    // A withdrawal followed by an identical value is still a discontinuity.
    required: Vec<(Source, u64, u64)>,
}

struct Entry {
    descriptor: Descriptor,
    enabled: bool,
    feature: Box<dyn Automation>,
    pending: Option<Pending>,
    active: Option<(Session, FishingAuthorizationEpoch, u64)>,
}

impl Entry {
    fn reset(&mut self) {
        self.pending = None;
        if self.active.take().is_some() {
            self.feature.reset();
        }
    }

    fn evaluate(
        &mut self,
        view: View<'_>,
        trigger: Trigger,
        epoch: FishingAuthorizationEpoch,
        config: u64,
    ) {
        let context = (view.facts.session(), epoch, config);
        let required = self.descriptor.required;
        if self.active != Some(context) {
            self.reset();
        }
        if required.iter().any(|&k| view.get(k).is_none()) {
            self.reset();
            return;
        }
        self.active = Some(context);
        let evidence = |k| view.get(k).map(|r| (r.stamp.source, r.stamp.run, r.since));
        if let Some(p) = &self.pending {
            if view.pending_recast != Some(p.operation)
                || p.request.deadline() < view.now_ms
                || required
                    .iter()
                    .zip(&p.required)
                    .any(|(&k, &stamp)| evidence(k) != Some(stamp))
            {
                self.pending = None;
            }
        }
        let interested = match trigger {
            Trigger::Timer => self.descriptor.timer,
            Trigger::Event(e) => self.descriptor.events.contains(&e.pulse),
        };
        if !interested {
            return;
        }
        let Some(request) = self.feature.decide(view, trigger) else {
            return;
        };
        let Some(operation) = view.pending_recast else {
            return;
        };
        if request.deadline() < view.now_ms {
            return;
        }
        // An ordinary request cannot undo an accepted cancellation this tick.
        if self
            .pending
            .as_ref()
            .is_some_and(|p| matches!(p.request, Request::CancelRecast { .. }))
        {
            return;
        }
        self.pending = Some(Pending {
            operation,
            request,
            required: required.iter().copied().filter_map(evidence).collect(),
        });
    }
}

/// Bounded to one proposal per registered feature and one owner tick per frame.
pub struct Registry {
    gates: FishingGates,
    entries: Vec<Entry>,
    last_event: Option<Stamp>,
}

impl Registry {
    pub fn new(gates: FishingGates) -> Self {
        Self {
            gates,
            entries: Vec::new(),
            last_event: None,
        }
    }

    pub fn register(&mut self, feature: impl Automation + 'static, enabled: bool) -> bool {
        let descriptor = feature.descriptor();
        if descriptor.id.is_empty()
            || self
                .entries
                .iter()
                .any(|e| e.descriptor.id == descriptor.id)
        {
            return false;
        }
        self.entries.push(Entry {
            descriptor,
            enabled,
            feature: Box::new(feature),
            pending: None,
            active: None,
        });
        true
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.descriptor.id == id) {
            if e.enabled != enabled {
                e.reset();
                e.enabled = enabled;
            }
        }
    }

    fn evaluate(
        &mut self,
        trigger: Trigger,
        facts: &Observations,
        fishing: &FishingController,
        now_ms: u64,
    ) -> Option<FishingAuthorizationEpoch> {
        if self.entries.is_empty() {
            return None;
        }
        let epoch = self.gates.current_epoch();
        if self.gates.is_gated() {
            self.entries.iter_mut().for_each(Entry::reset);
            return None;
        }
        for entry in self.entries.iter_mut().filter(|e| e.enabled) {
            let view = View {
                facts,
                descriptor: entry.descriptor,
                now_ms,
                pending_recast: fishing.pending_recast_id(),
            };
            entry.evaluate(view, trigger, epoch, fishing.config_generation());
        }
        Some(epoch)
    }

    /// Fold the event immediately at its place in the decoded sequence.
    pub fn event(
        &mut self,
        occurrence: Occurrence,
        facts: &Observations,
        fishing: &FishingController,
        now_ms: u64,
    ) {
        if self.last_event == Some(occurrence.stamp) || !facts.is_current(occurrence, now_ms) {
            return;
        }
        // Mark it consumed even if authorization is closed or the feature is off.
        self.last_event = Some(occurrence.stamp);
        self.evaluate(Trigger::Event(occurrence), facts, fishing, now_ms);
    }

    /// Reuse the controller's existing deadline and armed sink. A normal tick
    /// must never run a second time after a request, even with zero timeouts.
    pub fn tick(
        &mut self,
        facts: &Observations,
        fishing: &mut FishingController,
        now_ms: u64,
        sink: &mut dyn FishingSink,
    ) {
        if let Some(epoch) = self.evaluate(Trigger::Timer, facts, fishing, now_ms) {
            let decision = self
                .entries
                .iter()
                .filter_map(|e| e.pending.as_ref())
                .map(|p| p.request)
                .max_by_key(|r| matches!(r, Request::CancelRecast { .. }));
            if let Some(request) = decision.filter(|_| {
                matches!(
                    self.gates.binding_state(NativeAction::Interact),
                    NativeBindingState::Valid(_)
                ) && self.gates.admits(epoch)
            }) {
                match request {
                    Request::CancelRecast { .. } => {
                        fishing.cancel_pending_recast();
                    }
                    Request::Recast { .. } => {
                        fishing.request_recast_if_due(now_ms, sink);
                    }
                }
                return;
            }
        }
        fishing.tick(now_ms, sink);
    }
}
