# Plan062 - Shared observations and built-in automations

Selected 2026-12-31 under [epic #343](https://github.com/h8rt3rmin8r/eso-weave/issues/343).
Completed and archived on 2027-01-01.

## S137

1. Run [Spec Kit](../../../specs/137-shared-observations/spec.md) through blocking analysis.
2. Record [the ownership decision](https://github.com/h8rt3rmin8r/eso-weave/issues/344) before runtime changes.
3. Exercise [shared facts and events](https://github.com/h8rt3rmin8r/eso-weave/issues/345) with a controlled clock and simulated sources. Preserve standalone PixelBeacon behavior.
4. Use [developer registration](https://github.com/h8rt3rmin8r/eso-weave/issues/348) to exercise an existing controller with fake output.
5. Check the candidate and review the three outcomes together. The owner merges the official PR.

No dependency on a running producer. Discovery, live delivery, position-aware behavior,
integration guidance and released-build evidence remain with #346, #347, #349, #350 and #351.
No release is assigned.

## Review and owner merge (2027-01-01)

The [review finding](https://github.com/h8rt3rmin8r/eso-weave/pull/352#discussion_r5115011746)
on `237e06e` identified a dropped cast after earlier facts expired. The fix in
`e69ec48` refreshes those facts before the event and preserves deferred recovery.
The [verification record](../../../specs/137-shared-observations/verification.md)
includes the regression and the final platform results.

The owner merged [PR #352](https://github.com/h8rt3rmin8r/eso-weave/pull/352)
at 10:35:02 UTC. The squash commit `ef48116` has the same tree as the final
PR head. Issues #344, #345 and #348 are closed and Done. Local main was
synchronized and the merged branch was removed. The epic remains open.
