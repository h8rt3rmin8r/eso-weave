# Plan064 - Position-aware fishing

Owner-selected S139, 2027-01-01. [Epic #343](https://github.com/h8rt3rmin8r/eso-weave/issues/343)
continues from S138. [Specification](../../../specs/139-position-aware-fishing/spec.md).

1. [#349](https://github.com/h8rt3rmin8r/eso-weave/issues/349) uses optional
   self position to end automatic recasts after sustained departure. Preserve
   standalone timing and recovery when evidence is missing.
2. [#350](https://github.com/h8rt3rmin8r/eso-weave/issues/350) documents
   connection, operation and extension. Compare standalone desktop checks
   with explicitly synthetic connected traces.

One branch and one PR. The owner performs final review and merge.
[Installed qualification](https://github.com/h8rt3rmin8r/eso-weave/issues/351)
remains separate. No release or producer modification.

## Review and owner merge (2027-01-01)

The owner merged [PR #359](https://github.com/h8rt3rmin8r/eso-weave/pull/359)
at 21:20:54 UTC. The squash commit `b858a8c` has the same tree as the
reviewed head `0017e3c`. Issues #349 and #350 closed and moved to Done.
The local main branch was synchronized and the merged branch retired.

The [verification record](../../../specs/139-position-aware-fishing/verification.md)
distinguishes Windows and Ubuntu builds from synthetic connected tests.
Seven of eight children of #343 are complete. The remaining child, #351,
covers installed and live qualification, including movement calibration.
