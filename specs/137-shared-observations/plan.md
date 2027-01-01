# S137 implementation plan

## Constitution Check

Pass against protected main 5.1.1 before implementation. I requires the numbered artifacts
and analysis. II retains all focus, recursion, addon, signal-loss and hook tests. III
requires failing deterministic tests at each new seam. IV requires all foreground
Cargo gates. V permits the approved decision as a distinct first change before
runtime work. Expand guidance via the sync report and dated minor amendment.
Retain local input ownership, no capture, no new configuration or logging.
Recheck these constraints at delivery.

## Design

Use the existing Windows and Linux Rust crate, reader worker and controller locks.
No new service, dependency, database, queue on the input hook or persisted schema.
Use [research](research.md), [data model](data-model.md) and the
[internal contract](contracts/observations.md).

1. Document the decision under docs/project/architecture-decisions, principle V, context and canonical guidance.
2. Add a current sample report to src/pixelbus. In src/game expose an in-process view with ordered delivery and bounded retained source state. Feed it from src/main.rs and src/app/routing.rs after the pre-lock safety pass. Keep presentation data independent.
3. Provide an internal Rust feature interface in src/automation. A test-only feature exercises existing Fishing recast work using fake output. The controller owns due time and one execution. Recheck timed Weave output before pressing each chord member. Preserve Auto Potion retries.
4. Compare traces under a controlled clock and run [verification](quickstart.md).
