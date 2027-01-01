# S137 - Shared observations and built-in automations

Selected 2026-12-31 on `137-shared-observations` under [Plan062](../../docs/archive/build-plans/plan-062.md).
Completed in [PR #352](https://github.com/h8rt3rmin8r/eso-weave/pull/352) on
2027-01-01 at `ef48116`. See [verification](verification.md) for the delivery evidence.
Scope follows [architecture](../../docs/src/development/architecture.md) and
[action authorization](../../docs/src/concepts/action-authorization.md).

## Independently testable stories

1. **US1 (P1, #344).** A contributor can tell which observations a feature may use
   and who owns input. Walk through live, missing and replaced position sources.
2. **US2 (P1, #345).** A player can keep using PixelBeacon alone. Replay a complete
   cast, switch equivalent simulated providers during confirmation, and compare
   the press sequence and timestamps to standalone behavior.
3. **US3 (P2, #348).** A developer registers a test feature and requests a named
   operation without adding transport, reader or key generation logic. Use fake
   output to check conflicts and loss of evidence.

## Requirements

- FR-001 Record the Principle V decision and align governing and reader guidance. Define opt-in, startup order, reconnect, opt-out, shutdown and independent ownership.
- FR-002 Expose typed facts, provenance, player/session identity, source run, order, time, confidence, invalidation and separate ordered one-time events.
- FR-003 Apply developer priority per fact among eligible equivalent readings. Expire independently, allow recovery, reject mismatches, duplicates, stale runs and history. Return unknown without a valid source.
- FR-004 Preserve standalone controller ordering and early input gates. Refresh only successfully decoded fields even if unchanged. Recovery cannot revive a blocked event.
- FR-005 Register built-ins by stable ID, settings, interests, required and optional observations, reset rules and state. Supply a consistent view at event or timer time.
- FR-006 Resolve competing requests deterministically at the owning controller. Identify each operation independently of key or state. Preserve retries, deadlines and manual input.
- FR-007 Revalidate pending output including evidence, identity, settings, authorization, focus, bindings and timing. Release owned holds on cancellation. Keep the hook nonblocking and discrete actions separate from timed sequences.
- FR-008 Preserve standalone support, private local state, other gates and all existing verification. No new player option, network client, game capture or live action in this slice.

## Clarifications and edge cases

- Use the current local session for standalone readings. Unknown identity cannot join independent producers. A process being foreground does not identify a character.
- Compare only the same fact. Speed never substitutes for sprint. A source change is a new baseline, never a new trigger. A gap invalidates pending evidence, including across a rapid recovery.
- Losing optional position leaves base fishing intact. Losing the beacon retains the existing distinct Fishing and Auto Potion behavior.
- Use test providers for overlap. Real position cadence, discovery and live delivery are later work.

## Success criteria

- SC-001 Review three examples and link the decision to the applicable governance and reader docs.
- SC-002 Demonstrate independent refresh and fallback with two providers and zero added Interact presses or shortened potion retry windows.
- SC-003 Demonstrate one test-only registration with unchanged decoders and dispatcher, deterministic conflict resolution and no obsolete output after required evidence loss.
- SC-004 Pass format, strict Clippy, locked tests, docs and applicable policy checks. Preserve existing input and addon tests. No live or installed claim.
