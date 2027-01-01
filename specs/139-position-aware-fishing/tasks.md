# S139 tasks

## Setup

- [x] T001 Record scope in [Plan064](../../docs/archive/build-plans/plan-064.md) and the ledgers.
- [x] T002 Verify the requirements and contracts in specs/139-position-aware-fishing/.

## US1 - Departure

- [x] T003 [P] [US1] Test configuration, stop and restart in tests/fishing.rs.
- [x] T004 [P] [US1] Specify synthetic confirmation and interruption traces in src/fragcap/tests.rs.
- [x] T005 [US1] Add the opt-in, cast confirmation and stop in src/fishing/mod.rs.
- [x] T006 [P] [US1] Add settings and stop feedback in src/app/ui.rs, src/app/mod.rs and src/player_state.rs.
- [x] T007 [US1] Fold distinct comparable positions in src/automation.rs and src/game/observations/position.rs.
- [x] T008 [US1] Route samples before automatic output via src/fragcap/mod.rs, src/app/routing.rs and src/main.rs.

## US2 - Fallback

- [x] T009 [US2] Compare standalone and unavailable position schedules including menu, focus, retry and recovery in src/fragcap/tests.rs.
- [x] T010 [US2] Check settings and timing regressions in tests/app_view_model.rs and tests/fishing.rs.

## US3 - Guidance

- [x] T011 [US3] Update docs/src/features/fishing.md, settings, setup, platform and developer guides.
- [x] T012 [US3] Check documentation, shared offline source, links and evidence matrix.

## Verification

- [x] T013 Record results and remaining installed checks in specs/139-position-aware-fishing/verification.md and update CHANGELOG.md.
- [x] T014 Run format, Clippy, locked tests, text and documentation checks for the candidate.

T003 and T004 can run together. Establish the controller contract before
integration. Compare fallback on the same traces before finalizing guidance.
Finish T013 and T014 before publication. Hosted evidence follows on the PR.
