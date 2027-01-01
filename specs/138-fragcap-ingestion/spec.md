# S138 - Optional Fragcap subscription

Selected 2027-01-01 under [Plan063](../../docs/archive/build-plans/plan-063.md).
Completed in [PR #355](https://github.com/h8rt3rmin8r/eso-weave/pull/355) on
2027-01-01 at `5ca133f`. See [verification](verification.md) for delivery evidence.
See [ADR 0003](../../docs/project/architecture-decisions/0003-fragcap-observations.md)
and [action authorization](../../docs/src/concepts/action-authorization.md).

## US1 (P1, #346) Join an independent feed

A player enables one saved preference and sees connection state. With the
default off, there is no search or connection. After opt-in either app can
start first. A compatible run can be replaced or restarted. A second viewer
stays connected. Busy, unsupported, ambiguous and unavailable cases explain
why ordinary standalone operation continues.

- FR1. Keep discovery and transport independent of the keyboard hook, pixel
  capture and API service. Watch then reconcile. Bound retry and shutdown work.
- FR2. Check local ownership, generation, fixed credential reference, endpoint,
  protocol, authenticated plugin, host, run and target process. Retain only the
  preference on disk. No secrets or identifiers in diagnostics.
- FR3. On disable, shutdown or replacement, retire the old subscription and
  any queued results. Never launch, stop or reconfigure the producer.

## US2 (P1, #347) Use only current observations

A developer sees only attributable, fresh, ordered self position in the
shared model. A late subscriber cannot mistake retained data for a new event.

- FR4. Parse the negotiated v2 stream, preserve observation provenance and
  uncertainty, handle progress and health separately and ignore unknown meaning.
- FR5. Resume only a validated cursor on the same generation. Handle expiry,
  filtered rows, duplicates, gaps, slow consumers and termination explicitly.
- FR6. Require live origin, healthy matching session, comparable time, a local
  player association and current samples. Retain segment and continuity.
  Optional speed can be unknown. Age evidence during silence. Invalidate only
  affected facts and dependent work. Never generate keyboard or beacon events.

## Clarifications (2027-01-01)

The discovery witness identifies a host. Matching a process alone cannot name
a character. Associate a self reading with a local activation interval, using a
fresh PixelBeacon world baseline and a matching process generation. Never infer
that a different activation inherited the prior player. Without sufficient
evidence remain standalone. Connected transport and usable data are distinct.

## Success measures

Reproduce a two-receipt reconnect with zero live positions, accept exactly
one current reading from a controlled live-shaped fixture, expire it without
traffic, and verify no extra Interact or Quickslot presses. No player-facing
fishing policy or operational qualification is included.
