# Position-aware fishing

S139, [Plan064](../../docs/archive/build-plans/plan-064.md), 2027-01-01.
Completed in [PR #359](https://github.com/h8rt3rmin8r/eso-weave/pull/359)
at `b858a8c`. See [verification](verification.md) for delivery evidence.
[Departure](https://github.com/h8rt3rmin8r/eso-weave/issues/349) and
[guidance](https://github.com/h8rt3rmin8r/eso-weave/issues/350) under
[epic 343](https://github.com/h8rt3rmin8r/eso-weave/issues/343).
See [Fishing](../../docs/src/features/fishing.md) and
[action authorization](../../docs/src/concepts/action-authorization.md).

## User scenarios and testing

### US1 - Leave a fishing spot (P1)

A player enables departure detection and starts Fishing. An ordinary cast
confirmed by PixelBeacon with fresh self position marks the original spot.
Turning, waiting again after a bite and casting again nearby leave that spot
fixed. Moving away gradually stops Fishing and explains why. The next cast
requires the player to start again. Test each automatic path independently.

### US2 - Fish with or without a feed (P1)

A player who declines either option gets ordinary Fishing. A feed that goes
quiet during a catch must leave the reel and next cast on schedule. Compare
every Interact and its time with the standalone run. Restoring the feed issues
no action. Losing PixelBeacon itself still stops Fishing.

### US3 - Set up and extend the integration (P2)

Players can follow the same instructions online and offline, identify an
unavailable source and resume after departure. A developer can add a built-in
rule using existing facts and named actions, or extend the supported set.

## Requirements

- FR01. Persist an independent Fishing opt-in, default off for new and old
  settings. Save no coordinates. Explain its dependency on the optional feed.
- FR02. Anchor only on an actual confirmed cast. Compare with the original
  spot until the fishing request ends or continuity breaks. No anchor from a
  timeout, a repeated waiting indication or a late position.
- FR03. Require more than 8 map units of displacement in three dimensions
  on at least three distinct consecutive readings spanning at least 500 ms
  after clock uncertainty. A return inside or exactly on the boundary breaks
  the streak. Ignore turning, speed, duplicate measurements and repeated polls.
- FR04. On confirmed departure end the request with a visible reason before
  immediate, scheduled, unconfirmed retry, menu or focus recovery can cast.
  A feed change alone cannot restart Fishing.
- FR05. Missing, stale or interrupted position before confirmation preserves
  PixelBeacon timing, gates and signal loss behavior. Clear partial evidence.
  Compare again only across proven continuity, otherwise await a new confirmed
  cast with fresh position. Never compare across players, runs or segments.
- FR06. Document both startup orders, status, recovery, manual restart,
  developer extension and evidence limits. Use one manual for both formats.
- FR07. Compare standalone platform checks and a labeled synthetic connected
  replay using a controlled clock and recorded output. Reserve installed
  versions, actual range and latency for #351.

## Key entities and assumptions

A fishing request can span automatic casts and focus changes. A spot is a
session-only self position. A streak is ordered evidence of displacement.
Position alone does not establish a bite, a catch or a cast. The initial
rule is provisional and has no measured fishing range.

## Clarifications

### Session 2027-01-01

- A sent cast awaiting confirmation and a fresh recovery cast can establish
  a spot. A transition back to waiting before a scheduled recast cannot.
- A complete departure ends Fishing immediately. Losing position during an
  incomplete streak preserves the normal automatic recast, including retries.
- A break in comparable evidence needs a new confirmed cast. One current
  sample on reconnect cannot move an existing spot or supply a missing cast.

## Success criteria

No automatic casts after confirmed departure until manual restart. No extra,
missing or shifted Interacts in the fallback comparisons. No false departure
in the stationary, return, turning or discontinuity traces. One reproducible
setup and evidence checklist available in both manuals.
