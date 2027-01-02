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

The PR and [issue #363](https://github.com/h8rt3rmin8r/eso-weave/issues/363)
track hosted checks and review. Verify alert disposition after owner merge.
No installed application or live game session was used.
