# S139 implementation plan

2027-01-01. [Spec](spec.md), [Plan064](../../docs/archive/build-plans/plan-064.md).
Deliver #349 before documenting its behavior in #350. Keep #351 separate.

## Technical context

Rust desktop, existing Windows and Linux workers, no additional dependencies,
threads, persisted session data or feed formats. Extend the registry with a
synchronous, cancellation-only decision scoped to a requested fishing session.
The ordinary pending-operation protocol cannot see immediate casts, retry or
focus recovery. Adding another scheduler would change standalone timing.

## Constitution check

1. Pass. Issues #349 and #350 trace to the Fishing manual and ADR 0003.
   Complete checklist, tasks and analysis before implementation.
2. Pass. Keep hook recursion, focus, menu, safety gates, signal loss and
   package ownership intact. The feature cannot submit a key.
3. Pass. Add failing controller, observation and synthetic reader traces first.
4. Pass by design. Run format, strict Clippy and locked tests before every
   commit. Check the shared manual and evidence separately.
5. Pass. Only the existing optional local decoded source supplies position.
   No capture, game memory, producer changes or account control.

## Project structure and sequence

1. Test persistence and casting transitions in the existing Fishing tests.
   Extend configuration, the editor and stop feedback.
2. Derive comparable position observations in the shared fact model. Pass
   every accepted reading from the bounded queue to a built-in rule, including
   before report routing and focus recovery. Use the worker's current clock.
3. Identify actual cast confirmations in the controller. Reset the observer
   across requests. End the requested session synchronously on departure.
4. Replay synthetic v2 records through the reader with mock output. Update
   shared player and developer guides, record checks and remaining limits.

No exceptions to the constitution. Review the evidence in [quickstart](quickstart.md).
