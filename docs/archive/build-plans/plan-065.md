# Plan065 - Desktop HTTPS dependency update

The owner selected S140 on 2027-01-01 after merging PR #362.
[Task #363](https://github.com/h8rt3rmin8r/eso-weave/issues/363)
and its [specification](../../../specs/140-update-rustls/spec.md) cover one
update to the locked version of `rustls`.

1. Establish the dependency path and prove that the current lock fails the
   requested version check.
2. Change only the affected package record. Check both HTTPS consumers,
   the full suite and the release builds on Windows and Linux.
3. Submit one PR for owner review. After merge, verify the default branch
   alert states and assess the remaining overlap with #329 and #356.

Release preparation and Fragcap qualification stay separate.

## Owner merge and follow-up

The owner merged [PR #364](https://github.com/h8rt3rmin8r/eso-weave/pull/364)
at 2027-01-01T19:37:59-05:00. The tree at `7b31677` matches the reviewed
head `85c88c0`. Issue #363 closed and moved to Done. Local main was
synchronized and the merged branch retired.

GitHub reported all four outstanding alerts fixed. The
[verification record](../../../specs/140-update-rustls/verification.md)
documents the platform results and the remaining scope of #329 and #356.
