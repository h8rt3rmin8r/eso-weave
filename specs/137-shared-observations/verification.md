# S137 candidate verification

Local Windows x64, Rust 1.96.0. The run began on 2026-12-31 against
`623843e`. This records local repository evidence before publication.

## Decision and documentation (#344)

Reviewed ADR 0003 against the explicit Principle V decision and the three
position examples. The canonical guides distinguish current and planned work.
The first generated-site check caught Plan062 missing from the migration
ledger. After reconciling the active plan index and ledgers, these checks passed.

- Typos 1.50.1, 171 documentation, rendering and brand tests, brand policy.
- mdBook 0.5.4 test and build with linkcheck2 0.13.0, generated-site policy
  and all five browser smoke checks. Checked the new heading target manually
  because the link checker does not verify fragments.
- Thirteen trust tests and repository trust policy.

## Shared observations (#345)

The new tests initially failed to compile against the absent reader report,
model and local adapter. Further tests reproduced stale evidence returning
after loss, an unknown preferred value masking a valid fallback and a pulse
older than its baseline. Fixed these before the final run.

[Reader tests](../../tests/pixelbus.rs) exercise changed and unchanged samples.
[Local adapter tests](../../tests/local_observations.rs) preserve recovery
order and invalidate synthetic resets without firing events.
[Source tests](../../tests/observations.rs) cover identity, expiry, confidence,
history, cursor gaps and replacement.

## Controller dispatch (#348)

The new controller methods and registry first failed the consuming tests.
A timed chord reproduced the primary key following a gate closure on modifier
down. A copied event also crossed a closed gate in a regression test.
Rechecking each press and consuming the occurrence at first delivery fixed
these failures. [Automation tests](../../tests/automation.rs) cover competing
proposals, settings, manual confirmation, authorized delivery and withdrawal.

The [controlled trace](../../tests/provider_handover.rs) compared 31 timer
ticks. Both runs pressed Interact at 0, 12 and 22 ms and Quickslot at 0 and
30 ms. Speed disappeared at 21 ms. Resource priority changed at 23 and 24 ms
before confirmation at 27 ms. There were no extra presses or shortened retries.

## Final local gates

- `cargo fmt --all -- --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed after
  simplifying an unnecessary lazy default.
- `cargo test --all --locked` passed 1,249 tests across 58 result groups.
  Zero failed, ignored or filtered.
- `cargo build --release --locked --bin eso-weave` built the Windows binary
  with bundled documentation.

The constitution check still passes. No new input thread, producer connection,
persistent state or release changes. Hosted CI, Linux execution, installed
qualification and live gameplay were outside this local run. #346, #347,
#349, #350 and #351 remain separate.
