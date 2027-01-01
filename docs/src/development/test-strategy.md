# Test Strategy

ESO Weave keeps correctness-bearing logic behind deterministic seams, then adds
smaller platform and workflow contracts around it. This page explains what each
layer proves and what it does not prove.

## Test layers

| Layer | Primary evidence | What it proves |
| --- | --- | --- |
| Pure engines and controllers | `tests/input_engine.rs`, `tests/weave_engine.rs`, `tests/fishing.rs`, `tests/potion.rs` | Decisions, state transitions, ordering, deadlines, cancellation, and no replay without live ESO or device input |
| Protocol codec and reader | `tests/pixelbus.rs`, `tests/pixelbus_display.rs` | Exact colors, markers, checksums, versions, geometry, freshness, aggregate events, corruption, and display reconciliation |
| [Fragcap subscription](architecture.md#fragcap-subscription) | Synthetic messages in `src/fragcap/wire/tests.rs` | Identity checks, retained history, resume cursors, gaps and position validation without a game or producer |
| Embedded addon contract | `tests/beacon.rs` parses `addon/PixelBeacon/PixelBeacon.lua` and its manifest | Rust and Lua constants agree, required ESO APIs and events remain present, lifecycle invalidation is represented, embedded files stay managed and versioned |
| Application routing and view | `tests/app_view_model.rs`, `tests/app_settings.rs`, `tests/app_session_state.rs` | One event reaches the correct consumers, intents converge, one combined-package lifecycle, independent data preferences and canonical evidence remain coherent, settings and state persist, retained HUD presentation expires and recovers deterministically, and visible states remain truthful |
| Headless interface geometry | `tests/app_ui_sizing.rs` through `egui_kittest` | Responsive cards, uniquely named addon actions, row ordering, confirmations, meter geometry, disclosure, text allocation, scaling, and layout boundaries without a GPU |
| Logging and startup | `tests/logging.rs`, `tests/app_log_view.rs`, unit tests in `src/startup/mod.rs` | Runtime filtering, ring eviction, file format, input suppression, log presentation, and pre-GUI notification gating |
| Packaging and release scripts | `scripts/release-notes.test.sh`, `scripts/validate-debian-package.test.sh`, and release workflow verification | Release-note grammar, bounds, extraction, tag-version agreement, changelog presence, required Debian control fields, and asset gating |
| Documentation policy | `.github/scripts/docs-policy.test.mjs` | Navigation, links, offline assets, lifecycle boundaries, preservation, coverage, aliases, and prose constraints |
| Local extension contract | `tests/local_extension_contract.rs`, `tests/local_service.rs`, `tests/player_state.rs`, `tests/database_query.rs` | Published field inventory completeness, safe examples, authenticated HTTP and official RMCP parity, bounded queries, lifecycle recovery, disconnects, and shutdown |
| Bundled documentation | `tests/documentation.rs`, `build.rs`, and release-profile CI builds | Immutable lookup, content types, strict routing, HTTP bounds, reuse, concurrent reads, shutdown, browser seams, and production embedding |
| Catalog compiler and runtime | `tests/catalog_compiler.rs`, `tests/catalog_runtime.rs` | Strict data-only input, provenance, constraints, deterministic hashes and bytes, atomic rollback, typed read-only queries, and graceful degradation |
| Catalog packaging | `tests/catalog_packaging.rs` | MSI, Debian, AppImage, and tarball catalog paths plus baseline rights boundaries |
| Shared data addon and discovery collector | `tests/data_addon.rs`, `tests/collector_addon.rs`, `tests/collector_import.rs` | Combined package identity, isolated catalog and encounter modules, automatic bounded collection, hostile non-executing parsing, truthful coverage, atomic package lifecycle, and marker-gated ownership |
| Historical encounter recorder compatibility | `tests/encounter_addon.rs` with vendored Lua 5.1 | Retained historical Lua transitions for single and continuous modes, in-game consent, mid-combat activation, session and encounter ordering, selected callback and API values in exact tagged order, aggregate bounds, interruption and failure recovery, legacy preservation, teardown, and source confinement |
| Encounter normalization replay | `tests/encounter_addon.rs`, `tests/encounter_import.rs` | Historical Lua differential replay, normalization profile validation, strict API correlation, projection mutation rejection, loss and legacy outcomes, value-free diagnostics, and store-schema migration |
| Encounter import and raw store | `tests/encounter_import.rs` plus shared parser unit tests | Non-executing bounded legacy and session-spool parsing, whole-batch preflight and transactionality, terminal and raw-loss invariants, exact tagged scalar round trips, authoritative ordinals, growing-snapshot idempotency, byte-preserving store migration, collision preservation, explicit deletion, consistent backup, corruption handling, and production ceilings |
| Encounter metrics | `tests/encounter_metrics.rs`, `tests/encounter_cli.rs` | Deterministic DPS, effective HPS, damage share, clipped effect uptime, cast order, explicit loss quality, player attribution, zero-duration behavior, catalog compatibility, later ID resolution, atomic no-clobber output, and CLI publication |
| Local icon cache | `tests/icon_cache.rs` | Synthetic PNG/DDS decode, hostile paths and links, source preservation, deterministic objects, explicit fallback mappings, immutable publication, tamper rejection, and manifest privacy |
| Catalog candidate pipeline | `tests/catalog_pipeline.rs`, `tests/catalog_pipeline_workflow.rs` | Exact channel and version identity, dual network gates, source-cache integrity, deterministic allowlisted reports, failed-publication preservation, and read-only automation authority |
| Automatic Catalog maintenance and retained contributor tools | `tests/catalog_update.rs`, `tests/app_ui_sizing.rs` | Redacted inspection, Live/PTS availability, trusted-origin acknowledgement, immutable catalog install, cancellation, restart resolution, file locking, collector save boundary, receipts, recovery, rollback, and accessible modal controls without duplicate addon lifecycle mutation |
| Documentation capture sandbox | `tests/documentation_capture.rs` | Exact scene catalog, deterministic model truth, dark and light themes, narrow and wide viewports, production isolation, repository-contained output, and zero emitted input without live ESO or a native window |

## Deterministic seams

Platform operations implement traits such as input backends and surface samplers.
Tests substitute recording sinks, mock clocks, mock pixel samples, temporary
directories, and injected observations. A controller test advances `now_ms`
explicitly instead of sleeping. The headless UI harness renders frames at
specified sizes and scale factors.

These seams make negative properties reviewable:

- no physical suppression outside the focused active game;
- no self-interception of synthesized input;
- no blocking handoff from the input callback;
- no generated Down operation after a tested shared gate closes;
- no replay when life, world, travel, or roll state recovers;
- no Fishing output after SignalLost;
- no Auto Potion output from Unknown resources, unknown or zero-maximum
  Ultimate, quickslot, cooldown, life, world, or travel;
- no PixelBeacon removal without the managed marker;
- no ESO Weave Data mutation without its exact managed inventory and marker;
- no enabled, loaded, or collecting claim inferred from installed files or ESO
  process state;
- no desktop command, binding, generated input, clipboard, Pixel Bus, or live
  SavedVariables path that can change encounter capture authority;
- no continuous-session limit that evicts retained encounters, omits terminal
  failure evidence, or retries a failed request automatically;
- no last-saved encounter controller fact presented as current in-game state; and
- no partial or corrupt Pixel Bus layout accepted as current; and
- no retained HUD presentation routed back into automation or input authority.

## Safety evidence map

| Contract | Source symbol | Representative test |
| --- | --- | --- |
| Focus-scoped suppression | `InputEngine::classify` | `focus_scoping_is_unconditional_regardless_of_the_gate` |
| Recursion rejection | `Origin::SelfOriginated` | `self_originated_event_is_never_intercepted` |
| Non-blocking overload | `InputEngine::hand_off` | `full_channel_drops_without_blocking` |
| Mid-sequence cancellation | `RealSink::emit`, `RealSink::wait` | `real_sink_observes_roll_gate_closure_during_a_wait` |
| Runtime authorization epoch | `InputEngine::authorization_epoch`, `WeaveGates::admits`, focus, suspension, and menu setters | [S060](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/060-safety-boundaries/spec.md) tests prove epoch invalidation, admitted-sequence cancellation, and held-output release across the [input](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/input_engine.rs) and [weave](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/weave_engine.rs) boundaries |
| Recovery ordering | `route_reader_safety_gate`, `route_reader_event` | `safety_preroute_defers_recovery_until_worker_state_is_synchronized` |
| Death episode ordering | `PixelBusReader::observe`, `InputEngine::death_epoch` | Recovered Alive is published after an actionable baseline, and [S067](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/067-death-recovery-safety/spec.md) proves one death-epoch advance per open-to-closed transition in the [input tests](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/input_engine.rs) |
| Fishing signal loss | `FishingController::on_event` | `signal_lost_from_every_active_state_disables_without_emitting` |
| Auto Potion first blocker | `potion::evaluate` | [S043](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/043-auto-potion-restoration/spec.md) proves Ready, Triggered, and every runtime blocker family in the [Auto Potion tests](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/potion.rs) |
| Ultimate Auto Potion watch | `potion::low_resource`, `UltimateTelemetry` | S110 proves exact inclusive ratios, non-divisible boundaries, unavailable evidence, deterministic four-watch OR order, migration, diagnostics, settings accessibility, and current-evidence routing in the Auto Potion and application tests |
| Auto Potion request persistence | `SessionState`, `AppModel::restore_session` | S097 proves legacy default-off migration, enabled and disabled round trips, UI and F3 convergence, close-time flush, and fail-closed startup in the application session-state tests |
| Stale HUD presentation separation | `GameState::presentation_snapshot`, `AppModel::view_at`, `HudRetentionState` | S098 proves transition-stamped age without repaint, default and bounds, every runtime/focus/signal cause, visible age, recovery, immutable deadline cap, exact expiry, zero retention, and simultaneous authoritative gate closure in game-state and application tests |
| Auto Potion death retry | `AutoPotionController::tick` | [S067](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/067-death-recovery-safety/spec.md) proves recovery starts a complete new retry episode in the [Auto Potion tests](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/potion.rs) |
| Managed removal | `beacon::uninstall` | `uninstall_refuses_unmanaged_folder` |
| Managed lifecycle writes | `beacon::status`, `install_with_options`, `redeploy_for_block_size` | [S060](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/060-safety-boundaries/spec.md) proves unproven targets, unmanaged manifests, and unproven links cannot be mutated in the [PixelBeacon tests](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/beacon.rs) |
| Data-addon lifecycle and presentation | `data_addon::install`, `data_addon::uninstall`, `data_addon_view` | Data-addon and app tests prove marker-gated atomic replacement, neighbor preservation, stale-intent refusal, reload retention, separate evidence facts, row ordering, and unique confirmations |
| Encounter mode control | `addon/EsoWeaveData/Encounter.lua` command transitions | Production Lua tests prove exactly single and continuous modes, one in-game toggle, immediate truthful mid-combat start, gap handler teardown, explicit disablement, and zero desktop command ingress |
| Encounter spool recovery | Encounter controller recovery and aggregate reserve | Production Lua tests prove contiguous ordinals, same-session continuation, partial interruption records, hard-failure retention, no eviction, and no automatic retry after failure |
| Atomic session import | Encounter spool validation and store transaction | Import tests prove hostile wrappers and every member are validated before writes, repeated prefixes are idempotent, conflicts roll back the batch, and legacy canonical bytes and hashes remain unchanged |
| Fishing suspension | `FishingController::set_suspended` | [S060](https://github.com/h8rt3rmin8r/eso-weave/blob/main/specs/060-safety-boundaries/spec.md) proves initial-cast refusal and cancellation of pending reel and recast work in the [Fishing tests](https://github.com/h8rt3rmin8r/eso-weave/blob/main/tests/fishing.rs) |
| Protocol compatibility | `decode_layout_header` | `recognized_header_corruption_never_falls_back_to_legacy` |

### Testing position-aware fishing

Run `cargo test --locked --lib departure` to replay synthetic v2 messages
through the subscription decoder, bounded queue, reader and Fishing
controller. The fixture in `src/fragcap/tests/fishing.rs` controls capture,
receipt and worker times. It also decodes a PixelBeacon cast from color
samples. The mock sink records Interact times without operating the game.

Compare those times with the feed off, unavailable, stale, interrupted and
restored. The fallback trace expects 20, 550, 1050 and 1750 ms for its
chosen cast, reel, recast and retry schedule. Change the position at a
deadline and verify that confirmed departure prevents the next automatic
cast. Include a return within one batch, a repeated waiting signal and a
world change. Run `cargo test --locked --test fishing` for the standalone
controller and the full locked suite on both desktop targets.

Record synthetic delivery separately from platform results. The
[released-build checklist](../features/fishing.md#checking-a-released-build)
covers installed producer versions, motion and physical input timing.

## Platform coverage

Continuous integration runs strict Clippy and the locked test suite on Windows
and Ubuntu. Formatting runs on Ubuntu. Pure logic tests exercise both sides of
platform-independent contracts, but they do not prove a live Windows hook,
Linux evdev grab, uinput capability set, X11 compositor, XWayland focus, GPU
capture, or live ESO client.

Platform modules therefore require narrow source review and, where possible,
contract tests over exported tables and translation helpers. A passing mock test
must never be described as live-game verification.

Bundled-documentation tests use only loopback sockets and compiled fixture bytes.
They prove hostile paths cannot become filesystem reads and service lifetime is
bounded. Windows and Linux CI also run the production Cargo build after installing
exact mdBook tools, while documentation policy proves generated local references
resolve before embedding.

## Documentation capture sandbox

The S083 capture target is development-only and cannot be entered through the
shipped application. Its ordinary test invocation validates the exact seven-scene
catalog, scene models, and isolation rules without initializing a graphics adapter
or retaining generated files:

```bash
cargo test --locked --test documentation_capture
```

An explicit repository-local destination arms headless PNG generation. The command
below writes 28 variants and `capture-manifest.json` below `target/` without opening
a native window, resolving a personal configuration directory, installing an addon,
capturing the desktop, or constructing an operating-system input backend:

```bash
cargo test --locked --test documentation_capture -- --capture-to target/documentation-captures
```

Generated captures are review evidence for issue #125 and are not source assets in
S083. The target rejects repository escape, the repository root, non-directory
collisions, and symlinked destinations. Every rendered scene also proves its input
action receiver stayed empty.

## Settings runtime coverage

S062 tests Fishing configuration changes in every active phase, including
zero-output cancellation, unchanged no-op behavior, and explicit re-enable with
the new key. Reader tests cover live-subset preservation, tolerance invalidation,
worker wake, latest-value coalescing, timeout, and disconnect. App Model and
headless UI tests connect those seams to persistence and the Interact Key control.
S061 separately provides exhaustive Linux mapping plus string and menu-evidence
behavior anchors.

## Local verification sequence

Run the documentation gates first, then the full source parity suite:

```bash
node --test .github/scripts/docs-policy.test.mjs
mdbook test docs
mdbook build docs
node .github/scripts/docs-policy.mjs docs target/docs-site/html
bash scripts/validate-debian-package.test.sh
git diff --check
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all --locked
cargo build --release --locked --bin eso-weave
```

The release-note and Debian package shell contracts also run in Linux CI. The
Debian suite requires `dpkg-deb`. A missing local tool is a recorded limitation,
not a substitute for its hosted check.

## Automatic native processing and retired surfaces

S130 adds pure incremental normal/separate version 15 parser partitions and
checkpoint/resource tests, application ingest/consumer tests, restart/source
generation and stop-boundary cases, retained read-only HTTP/MCP queries and
viewer-free calculations. S131 adds producer-derived synthetic normal/inline
and verbose profiles, literal strings, optional metadata, record-local format
changes, signed quantities and exhaustive byte-partition/checkpoint equivalence.
Store rollback/deduplication/suppression, automatic partial append/restart/disable
and authenticated HTTP/MCP reads exercise those profiles without Catalog data.
Historical readers/storage/metrics keep their domain
integrity tests after presentation retirement. UI tests assert the removed
destinations and dialogs are absent while package lifecycle, both disable
preferences, keyboard/accessibility and unrelated layout behavior remain usable.
Synthetic evidence does not prove installed game/platform behavior.
