# Contract review

[Fragcap discovery v1](https://github.com/h8rt3rmin8r/fragcap/blob/8a1f0473bb26aeeae42cdb099bd4588bcb776cd2/specs/218-active-plugin-discovery/contracts/discovery.md)
supersedes a startup-only consumer handoff. Directory changes can be missed,
so install notification before scanning and reconcile on timeout. Match the
active lock, generation and identity again around authentication.

The optional v2 context extension can supply an atomic first message on join.
A legacy connection cannot establish a backlog boundary. The host reports
producer declarations and does not independently prove their accuracy.
Accept neither a clockless row nor a recently received replay. Filter out
raw frames. A full host must never cause eviction of a different subscriber.

S137 gives independent sources local ordering and freshness. Do not use a
network sequence directly for that order. Optional position is not a fishing
signal. Time limits in this reader are engineering ceilings for current
evidence. They do not measure player movement or interaction range.

## Decision log for 2027-01-01

Use the existing Tokio stack and tokio-tungstenite over a preconnected
numeric loopback socket. This avoids a custom WebSocket implementation and
keeps discovery independent of Weave's HTTP listener. No TLS, client URL
configuration, CLI launch or raw-frame request is needed.

Watch the publication directory before scanning. Reconcile every second
while waiting or connected and bound retry delays from 250 ms to 8 s.
Limit individual messages to 4 MiB and the local queue to 32 samples.
An overflow retires the entire interval so no prior speed can carry over.
Keep observation time on the reader clock. Limit upper-bound sample age
to 1 s to keep position shorter lived than local process evidence. Give a
declaration 5 s to allow less frequent health reports, with no implied
producer cadence. Revisit those choices during integration qualification.

The required producer handoff is a complete v1 declaration on v2 run
health. It must identify live Play, healthy state, process ID and Windows
creation time, the catalog digest and revision, and the capture clock with
bounded uncertainty against Unix nanoseconds. Refresh before expiry and
republish after gaps or target changes. The first snapshot also needs the
accepted cursor, retained boundary and declaration age. Missing declarations
leave the subscription unable to qualify position. No compatible live
producer or installed pairing is assumed by this slice.
