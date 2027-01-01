# Plan063 - Optional Fragcap subscription

Selected 2027-01-01 under [epic #343](https://github.com/h8rt3rmin8r/eso-weave/issues/343).
Completed and archived on 2027-01-01.

## S138

1. Specify the [connection and reader](../../../specs/138-fragcap-ingestion/spec.md)
   under ADR 0003. Complete the blocking analysis before implementation.
2. Implement [opt-in discovery and reconnect](https://github.com/h8rt3rmin8r/eso-weave/issues/346)
   and [translation and history isolation](https://github.com/h8rt3rmin8r/eso-weave/issues/347)
   together. A single subscription owns both identity and progress.
3. Exercise both startup orders, replacement, expiry and loss with synthetic
   producers. Verify unchanged standalone behavior, documentation and CI parity.
4. Stop before push for the owner's review. Owner merge completes the slice.

Fishing policy, integration qualification and installed tests remain #349,
#350 and #351. No release is assigned.

## Review and owner merge (2027-01-01)

The owner merged [PR #355](https://github.com/h8rt3rmin8r/eso-weave/pull/355)
at 18:12:09 UTC. The squash commit `5ca133f` has the same tree as the
reviewed head `0991842`. Both #346 and #347 are closed and Done. The
local main branch was synchronized and the merged branch was removed.

The [verification record](../../../specs/138-fragcap-ingestion/verification.md)
covers Linux and Windows CI and the synthetic subscription. Installed live
qualification remains separate. The subscription adds no new fishing action.
