# S141 - ESO Weave v0.20.0 candidate

Selected on 2027-01-01 under [Plan066](../../docs/project/build-plans/plan-066.md)
and [#368](https://github.com/h8rt3rmin8r/eso-weave/issues/368).

## User scenarios and testing

### US1 - Understand what changes (P1)

A player reading the release summary can tell whether they need Fragcap.
Someone with no feed can still fish with PixelBeacon on either platform.
Someone on Windows can opt into a compatible feed and enable the separate
departure setting. The summary explains what happens when position expires.

### US2 - Review a consistent candidate (P1)

A maintainer compares the proposed version, release notes, badge, offline
manual and collector request. Each identifies the same build. The maintainer
can verify that the release process has preserved the reviewed application,
dependency versions, addon contracts and older changelog entries.

## Requirements

- FR1. Include the changes since v0.19.2 in the full changelog. Summarize
  the [optional Windows connection](../../docs/src/reference/settings.md#fragcap),
  [departure and fallback](../../docs/src/features/fishing.md#stop-recasts-on-departure),
  input cancellation fix and HTTPS update in one to six bullets of at most
  120 words total. Keep contributor updates in the full history.
- FR2. All six [release identity files](../../docs/project/releasing.md#prepare-the-release-pull-request)
  must identify 0.20.0 where applicable. Release dates must agree. Reject
  unexpected lockfile changes or changes to previously released entries.
- FR3. Preserve default standalone behavior, opt-in and fallback. Never
  count a simulated feed as an installed session or as evidence of live
  movement thresholds.
- FR4. Deliver an official PR closing only #368. Leave publication under
  #367 and installed verification under #351. Create no tag or release.

## Success criteria

- SC1. Unreleased and versioned previews agree. The historical changelog
  and addon contents match the approved base.
- SC2. Six identity checks pass, the dependency diff contains only the
  application version and both supported targets build with the lockfile.
- SC3. Required checks pass, review threads are resolved and the candidate
  is ready for owner review. No publication has occurred.

## Assumptions and edge cases

A missing producer declaration or stale reading cannot supply a current
position. Compatibility with a deployed producer remains unverified.
A missing summary, inconsistent version or unexplained dependency change
blocks candidate submission.

## Clarifications (2027-01-01)

- The candidate contains S137 through S140. Keep grouped dependency
  proposals outside this release.
- The version is 0.20.0. Use the date produced by the release tooling for
  both dated surfaces. Record owner decisions using their local dates.
- Installation, live observation and publication require later evidence.
