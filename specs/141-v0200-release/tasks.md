# S141 tasks

[Plan](plan.md) and [specification](spec.md). Complete the preparation
before the local version update. Verify the resulting tree before submission.

## Scope and analysis

- [x] T001 Reconcile the changes since v0.19.2 and the #367, #368 and #351 boundaries (FR1, FR4).
- [x] T002 Review coverage, release contract and constitution before editing the changelog.

## US1 - Release summary

- [x] T003 [US1] Observe the failing Unreleased preview in `scripts/release-notes.sh` (FR1).
- [x] T004 [US1] Write the highlights and contributor history in `CHANGELOG.md`, then verify the preview and release script tests (FR1, SC1).

## US2 - Consistent candidate

- [x] T005 [US2] Run local gates, commit preparation and check the dry run against `release.toml` (FR2).
- [x] T006 [US2] Run the configured local rollover and compare all six identity files, both previews and prior history (FR1, FR2, SC1).
- [x] T007 [US2] Check standalone, simulated connection, credential handling, input cancellation and client tests. Run local parity and release documentation checks (FR3, SC2).
- [x] T008 [US2] Record the verified identity and hold publication for separate approval (FR4, SC3).

After push, track the exact PR head, platform builds and reviews on #368
(SC2, SC3). The owner performs the final review and merge.
