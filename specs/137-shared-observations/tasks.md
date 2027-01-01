# S137 ordered work

## Foundation

- [x] T001 Check prerequisites, [plan](plan.md), spec and blocking analysis. FR-008
- [x] T002 [US1] Record ADR 0003, governing guidance, canonical docs and dated decision before runtime changes. FR-001 SC-001

## Shared observations

- [x] T003 [P] [US2] Write failing tests for unchanged and invalid samples in tests/pixelbus.rs, then add src/pixelbus report. FR-004
- [x] T004 [P] [US2] Write controlled-clock tests in tests/observations.rs for overlap, expiry, recovery, identity, ordering and loss. FR-002 FR-003 SC-002
- [x] T005 [US2] Implement typed state in src/game, integrate ordered worker routing in src/app/routing.rs and src/main.rs. Preserve early closures and trace parity. FR-002 FR-003 FR-004 SC-002

## Controller requests

- [x] T006 [US3] Cover operation identity, timing, retries and held output in fishing, potion, weave and input tests. FR-006 FR-007
- [x] T007 [US3] Add narrow controller operations in src/fishing and recheck timed output in src/weave. FR-006 FR-007
- [x] T008 [US3] Drive a test feature with fake output through tests/automation.rs before adding src/automation registration and dispatch. Exercise settings, conflict and evidence loss. FR-005 FR-006 FR-007 SC-003
- [x] T009 [US2] Check controller parity across recast, confirmation and provider changes in integration tests. FR-004 SC-002

## Delivery

- [x] T010 Check documentation, text, repository policy, format, lint and full locked tests. Record evidence and update CHANGELOG.md. FR-008 SC-001 SC-004
- [x] T011 Commit locally and prepare the owner review breakdown before push. FR-008

T001 and T002 precede runtime work. T003 and T004 precede T005. T006 precedes T007. The registration tests use the shared model and owner interface. T009 precedes delivery.
