# S140 - Desktop HTTPS dependency update

Selected 2027-01-01 under [Plan065](../../docs/archive/build-plans/plan-065.md)
and [#363](https://github.com/h8rt3rmin8r/eso-weave/issues/363). The owner
merged [PR #364](https://github.com/h8rt3rmin8r/eso-weave/pull/364) that day.

## User scenarios and testing

### US1 - Apply the security update independently (P1)

A maintainer needs to address four dependency alerts without taking unrelated
updates. Compare the package inventory before and after the change. A second
package change, even within another package's dependency list, fails review.

### US2 - Preserve remote source behavior (P1)

A player starts Weave while version information is unavailable. Startup can
continue and the check cannot infer a new supported API. A maintainer prepares
a catalog offline. A cached source must still pass verification, and a failed
refresh may use a verified stale source only with explicit permission.

## Requirements

- FR1. Move the one locked `rustls` package from 0.23.45 to 0.23.49. Keep
  every other package, dependency edge, feature selection and manifest intact.
- FR2. Preserve [startup version evidence](../../docs/src/features/pixelbeacon.md#api-version-upkeep),
  including bounded reads and unknown results for bad or unavailable evidence.
- FR3. Preserve [catalog source rules](../../docs/src/development/catalog-candidate-pipeline.md),
  including offline operation, opt-in retrieval, revision and digest checks,
  redirect rejection and explicit stale fallback.

## Success criteria

- SC1. Exactly one package changes version. Only its version and registry
  checksum differ. Both target platforms build the locked desktop binary.
- SC2. Both consumer test groups and the full regression suite pass without
  skips introduced by this slice. The PR passes dependency review.

## Assumptions and boundaries

The repository task ends at owner merge. Confirm alert disposition against
the updated default branch afterward. No change to local connections, game
input, release versions or installed behavior is requested.

## Clarifications (2027-01-01)

- Use the approved 0.23.49 patch on the merged base. Leave the broader
  dependency proposals open until their remaining changes can be assessed.
- Verify the lock against the registry and the merged file. A permanent
  test tied to one patch number would obstruct later maintenance.
