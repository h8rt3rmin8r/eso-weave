# S138 verification

## Local Windows candidate on 2027-01-01

Started from the owner merge of PR #354 at `f1b3c55`. Both issues use
repository evidence. The checks below ran before the first push.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --all-targets --all-features -- -D warnings` | Passed |
| `cargo test --all --locked` | 1,292 passed in 58 groups, no failures or ignored tests |
| `cargo build --release --locked --bin eso-weave` | Windows optimized build passed |
| Settings, configuration, view model, UI sizing and strings | 190 focused tests passed |
| `cargo test --lib --locked fragcap` | 36 focused tests passed |
| Documentation, render, trust and brand policy tests | 184 passed |
| Spelling, mdBook test and build, trust and brand policies, site policy and rendered site checks | Passed |

## Evidence by issue

- [#346](https://github.com/h8rt3rmin8r/eso-weave/issues/346) uses
  [Windows filesystem fixtures](../../src/fragcap/discovery/windows/tests.rs)
  for ownership, witness, temporary records and publication changes.
  [Loopback tests](../../src/fragcap/transport/tests.rs) use real WebSockets
  with synthetic credentials, process identity, messages and discovery.
  Both startup orders, a concurrent viewer, a busy close, authentication
  cancellation, missed notifications, same-port replacement and shutdown pass.
  The initial late-install test exposed a missing parent-directory watch.
- [#347](https://github.com/h8rt3rmin8r/eso-weave/issues/347) uses
  [wire fixtures](../../src/fragcap/wire/tests.rs) and a
  [controlled clock](../../src/fragcap/tests.rs). Two retained receipts
  publish nothing. Current self position reaches the reader with its source
  identity, measurement time and uncertainty. Stale declarations, missing
  readings, clock ties, gaps, queue overflow and reactivation break continuity.
  Regression cases caught cursor loss on a bare close, a shrinking history
  boundary and obsolete status after process recovery. All now pass.
- The [controller comparison](../../tests/provider_handover.rs) checks the
  standalone and simulated dual-provider input traces. The Fragcap adapter
  publishes no action or fishing pulse. A loopback disconnect withdraws only
  position and preserves the active PixelBeacon world.

## Remaining evidence

No live ESO or installed producer was used. A host without a complete
current declaration cannot qualify self position. See the
[producer handoff](research.md#decision-log-for-2027-01-01).
Linux, hosted CI and review remain unverified on this local candidate.
Fishing policy, integration qualification and released-component testing
remain separate in #349, #350 and #351.
