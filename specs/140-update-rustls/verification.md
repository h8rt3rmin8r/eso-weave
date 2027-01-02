# S140 verification

2027-01-01, Windows x64, base `053f396`. See the [reproduction steps](quickstart.md).

## Before implementation

The Spec Kit analysis covered FR1 with T003 and T004, FR2 with T005 and
FR3 with T006. T007 and the hosted checks cover SC1 and SC2. All ten
checklist items passed. No ambiguity, uncovered requirement, conflicting
task order or constitution violation remained.

## Package comparison

Both target graphs initially used `rustls` 0.23.45. The expected-file check
failed on the base and again after Cargo changed an unrelated dependency
reference in `tempfile`. Restoring that line made the check pass. The lock
diff contains only the version and matching crates.io checksum. Both locked
graphs resolve `eso-weave` through `ureq` 3.4.2 to `rustls` 0.23.49.

## Consumer checks

- All 12 API checks and 14 catalog pipeline tests passed, including source
  failure, stale evidence, explicit network permissions and cache integrity.
- A disposable Windows probe linked against the updated library called
  `GithubLiveSource::fetch_observation`. HTTPS succeeded. The source history
  was rejected. The [Live head](https://github.com/esoui/esoui/commit/f819c808d57e237707c76e7b52518e2589c9e191)
  was dated 2026-11-09, outside the 30-day limit. No current game API was established.
- A separate probe compiled the catalog HTTPS fetcher and URI check from
  `acquire.rs` against the updated client. It read 1,098,881 bytes from
  `ESOUIDocumentation.txt` at that revision with a 2 MiB limit. This exercised
  transport only. Candidate assembly and cache checks used fixtures.

## Local gates

Formatting and strict Clippy passed. The full locked suite passed 1,315
tests across 58 batches with zero ignored or filtered. The lock comparison
still passed afterward. The ledger check initially required an explicit
issue reference. After correcting the record, all 195 policy tests passed,
as did spelling, branding, book examples, site build, site policy and five
browser checks.

No installed application or live game session was used.

## Hosted checks and owner merge

[PR #364](https://github.com/h8rt3rmin8r/eso-weave/pull/364) passed all
seven required checks at `85c88c0`. [Automatic review](https://github.com/h8rt3rmin8r/eso-weave/pull/364#issuecomment-8294373437)
had no findings. [Ubuntu](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53221148288/job/164811829844)
passed 1,321 tests. The [first Windows run](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53221148288/job/164811829865)
timed out waiting for a catalog maintenance condition. The
[unchanged rerun](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53221148288/job/164814398833)
passed 1,315 tests. The cause remains unknown. Both platforms built release binaries.

The owner merged at 2027-01-01T19:37:59-05:00. The merge `7b31677`
and reviewed head share tree `248a48e3ab95ba5d25d6599493b4614e0b02cd4e`.
[Issue #363](https://github.com/h8rt3rmin8r/eso-weave/issues/363) closed
and moved to Done. Local main was synchronized and the merged branch retired.

## Dependency follow-up

GitHub recorded Dependabot alerts 2 through 5 as fixed at
2027-01-01T19:38:08-05:00. The open-alert query returned zero.

- [PR #329](https://github.com/h8rt3rmin8r/eso-weave/pull/329/files) at
  `5cf212e` targets 0.23.46, superseded by the merged 0.23.49. It also
  changes the `tempfile` reference to `getrandom` from 0.4.3 to 0.3.4.
- [PR #356](https://github.com/h8rt3rmin8r/eso-weave/pull/356/files) at
  `967b436` resolves the same `rustls` version. Its 14 grouped updates
  remain separate. They include exact `rmcp` and `tokio` pins and a
  `ureq` update. The `rustls` dependency list changes from `ring` to
  `aws-lc-rs`. These changes need their own compatibility review.
