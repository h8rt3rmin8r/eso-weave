# S140 tasks

[Plan](plan.md) and [specification](spec.md). Execute in order. The two
consumer checks are independent once the lockfile comparison passes.

## Scope and prerequisites

- [x] T001 Trace #363 from Plan065 to the consumer documentation and review the constitution.
- [x] T002 Check requirements, coverage and ordering before changing `Cargo.lock`.

## US1 - Isolate the dependency change

- [x] T003 [US1] Verify the baseline `ureq` path and observe the [target comparison](quickstart.md) fail against `053f396` (FR1).
- [x] T004 [US1] Update `Cargo.lock` precisely. Repeat the comparison and inspect both target graphs (FR1, SC1).

## US2 - Preserve client behavior

- [x] T005 [P] [US2] Verify `src/beacon/version_source.rs` and run the API check tests (FR2, SC2).
- [x] T006 [P] [US2] Verify `src/catalog_pipeline/acquire.rs` and run `tests/catalog_pipeline.rs` (FR3, SC2).

## Verification and delivery

- [x] T007 Update `CHANGELOG.md`, run local gates and record results in [verification.md](verification.md) (SC1, SC2).

On the PR for #363, verify both platform builds, dependency review and
review threads on GitHub (SC1, SC2).
After the owner merges, check the four default-branch alerts and the
remaining scope of #329 and #356. Record remote results on #363.
