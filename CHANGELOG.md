# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0/).

## [Unreleased]

## [0.20.0] - 2027-01-02

### Highlights

- On Windows, enable **Connect to Fragcap** to discover a compatible local
  ESO feed automatically. You can check the connection in Settings.
- Turn on **Stop Recasts on Departure** to end automatic fishing when fresh
  position readings confirm you've left your fishing spot. If readings stop
  before confirmation, standard PixelBeacon fishing continues. It also works
  without Fragcap on Windows and Linux.
- Timed combat sequences now release the modifier keys they pressed and
  cancel remaining inputs if the game loses focus.
- Startup version checks and catalog downloads use an updated HTTPS library
  with security fixes.

### Added

- S137 adds shared game observations and developer registration for built-in
  automations. PixelBeacon remains the only gameplay feed in this slice (#345, #348).
- S138 adds an optional Windows connection to a local Fragcap ESO feed.
  After opt-in, Weave finds the producer, shows connection status and accepts
  current self position for built-in features. Fishing behavior is unchanged
  (#346, #347).
- S139 adds **Stop Recasts on Departure** to Fishing. When enabled with
  fresh Fragcap position, sustained movement away from the original spot
  ends Fishing. Missing position before confirmation keeps normal PixelBeacon
  timing. The manual covers setup, recovery and developer extensions (#349, #350).

### Changed

- For contributors, the project-local Workflowy skill advanced from 1.0.1
  through 1.1.0 to 1.3.1 (#335, #336).

### Fixed

- Timed combat chords release their generated modifiers and skip the remaining
  presses if authorization changes during the chord (#348).

### Security

- S140 updates `rustls` from 0.23.45 to 0.23.49 for the startup API version
  check and catalog downloads (#363).

### Decisions

- 2026-12-31: S137 records ADR 0003 and expands Principle V in constitution
  5.2.0 (#344). Opt-in decoded observations can inform Weave. Only existing
  controllers own game input. Resolve equivalent facts separately and keep
  one-time events ordered so a change of source cannot repeat an action.
- 2027-01-01: Archived Plan062 after the owner merged S137 in PR #352.
- On 2027-01-01 S138 chose a dedicated Tokio worker with a handshake-only
  tokio-tungstenite client over numeric loopback. This keeps credentials,
  discovery and reconnects outside the reader and local API. The reader binds
  only qualified self observations to an active local world. Independent age
  limits and a bounded queue prevent backlog or silence from renewing position.
- On 2027-01-01 the owner merged S138 in PR #355. Archived Plan063.
  Epic #343 remains open for position-aware fishing, documentation and
  released-component verification.
- On 2027-01-01 S139 added a cancellation-only rule for the lifetime of a
  fishing request. A timer alone cannot cover an immediate cast or focus
  recovery. The initial distance and duration are provisional pending #351.
- On 2027-01-01 the owner merged S139 in PR #359. Archived Plan064.
  Installed and live verification remains in #351 under epic #343.
- On 2027-01-01 the owner merged S140 in PR #364. Archived Plan065
  after confirming GitHub marked all four outstanding rustls alerts fixed.

## [0.19.2] - 2026-11-20

### Highlights

- Add repository-local Workflowy support for contributors using Codex.

### Added

- S136: Install Workflowy 1.0.1, including the project backfill and Desktop MCP guides, and opt ESO Weave into the skill through AGENTS.md (issue #332).

### Changed

- Archive completed S135 Plan061 and record owner-merged PR #320, closing the active planning lifecycle (issue #321).
- S135: Date historical governance audits and reconcile retired verification, planning and release lifecycle references without promoting unperformed evidence (issue #319).
- Archive completed S134 Plan060 and synchronize owner-merge and separately authorized release records (issue #317).

### Decisions

- 2026-10-17: S135 updates constitution 5.1.0 to 5.1.1 for retired follow-up metadata only, preserving every principle and test gate. No runtime, packaging, release identity or workflow change.

## [0.19.1] - 2026-10-17

### Highlights

- Open Application Log within available window space and keep its visibility across restarts.
- Confirm PixelBeacon removal in a modal without shifting the dashboard.
- Read concise PixelBeacon status, with API warnings reserved for known incompatibility.
- Avoid recurring migration warnings for absent addon roots and repeated unchanged failures.

### Changed

- Archive completed S133 Plan059 and synchronize planning and merge records after owner-merged PR #311; no active build plan remains (issue #312).

### Fixed

- S133: Keep Application Log within available window space and usable desktop bounds, retain visibility across restarts, and keep controls reachable on constrained displays (#306, #307).
- Present PixelBeacon removal as a modal without shifting the dashboard, retaining existing package/data protections (#308).
- Keep ordinary PixelBeacon status concise and show API warnings from installed declarations and current environment evidence (#309).
- Treat absent discovered AddOns roots as idle; report real migration failures once per unchanged failure episode with accurate recovery/cleanup outcomes and bounded automatic retries (#310).

### Decisions

- 2026-10-15: S133 supersedes unconditional log-toggle grow/shrink and width-bonus rules, plus inline uninstall confirmation. Use existing UI preference storage, native Windows usable-area facts and existing transactional package authority; no new dependency or release identity change.
- 2026-10-17: S134 prepares v0.19.1 from merged S133 through the existing local release rollover under Plan060. Preserve independent addon versions, the package matrix and all safety/regression gates; candidate #315 and later publication #314 remain separate. No runtime, dependency or pinned-process change is needed.

## [0.19.0] - 2026-10-15

### Highlights

- Use one combined PixelBeacon package with automatic Catalog maintenance and
  managed migration from the former separate addons.
- Process native v15 encounter logs automatically across normal/verbose and
  separate/inline profiles, with catchup, restart checkpoints and preserved history.
- Control Catalog maintenance and native processing independently from persistent
  disable preferences; manual Catalog/Data workflows and Encounter History are retired.
- Benefit from encounter-storage, log-rotation and Windows documentation reliability
  fixes, plus updated local-service and JSON dependencies.

### Added

- S129: One combined PixelBeacon package with automatic managed migration, bounded automatic Catalog collection, useful accumulated definitions, and verified background Catalog activation/recovery (issues #285-#288).
- Independent persistent Catalog/native-processing disable preferences and accessible direct controls; absent combined addon leaves both dormant/inactive (issue #291).
- S130: Automatic incremental normal/separate v15 native-log processing with bounded discovery/catchup, durable checkpoints, preserved history and background consumer calculations (issues #289, #290 and #293).
- S131: Native v15 normal/inline and both verbose profiles, using pinned producer grammar, exact retained lines, record-local format changes and the existing automatic pipeline (issues #296 and #297).

### Changed

- Retire the complete Encounter History viewer and remaining manual Catalog/Data workflows; retain one PixelBeacon lifecycle and two independent disable controls, with current guidance/assets/contracts updated to actual supported behavior (issues #292 and #294).
- Scope PixelBeacon protocol constants privately so the complete addon stays within Lua 5.1 chunk-local limits, preserving wire values and all supported beacon observations.

- Make the documentation render smoke test discover Chrome's debugging endpoint
  from its profile when startup emits no stderr, allow a bounded startup delay,
  and retry one failed launch with a fresh profile (issue #282).
- Archive completed v0.18.0 Plan054 and synchronize planning indexes, ledger
  and final release evidence; no build plan remains active (issue #280).
- S132: Incorporate dependency PR #284: serde_json 1.0.152, rmcp 3.5.1 and
  tokio-util 0.7.20. Prepare the reviewed v0.19.0 identity and current release
  guidance under Plan058 (issue #302); tag/publication remain separate in #301.

### Fixed

- Publish a complete empty encounter store through the native commit gate so empty logs cannot expose an uninitialized public database.
- Check logical aliases and deletion suppression before completed-file native compatibility imports, retaining first accepted identities and rejecting deleted evidence without partial writes.
- Release bounded native candidate slots when a source pathname disappears during rotation, retaining its durable checkpoint for a later return.
- Keep accepted documentation connections in blocking mode under the existing read/write deadlines, preventing premature Windows failures before request bytes arrive.

### Decisions

- 2026-10-15: S131 establishes grammar through passive official-uploader and static native-producer inspection before implementation. Preserve schema 1/2 evidence and schema7/checkpoint shapes; share semantic validation across ingestion, restart, storage and projection. Keep signed observed quantities exact and qualify derived rates. Update the pinned documentation policy and its negative tests to require all four evidenced profiles while preserving existing ownership and unavailable-capability constraints. Archive Plan056 and establish Plan057. No game execution, owner field-testing task, merge or release is included.

- 2026-10-15: S129 consolidates managed modules under PixelBeacon and replaces manual Catalog authority with bounded automatic maintenance and two independent persisted optouts. Preserve verified ownership, all beacon contracts, saved/history data, immutable publication and local read access. ESO names the current saved file PixelBeacon.lua; read it alongside preserved legacy EsoWeaveData.lua without rewriting either file. Serialize package inspection, mutation and recovery per installation root. Retire obsolete exact-two-package/manual-Catalog policy clauses; update affected pinned documentation checks for this scope. Native watcher and complete viewer retirement remain subsequent issues.

- 2026-10-15: S130 follows the owner's explicit normal/separate v15 scope revision; normal/inline (#296) and verbose (#297) remain separately tracked. Reuse native models/projectors with schema-aware immutable evidence and logical identity aliases. Atomically persist schema7 native fights, checkpoints, suppression and derivations under root-specific commit/cancellation admission. Independent bounded polling owns processing outside UI paint; game files/logging/settings remain untouched. Archive completed Plan055 and establish Plan056. Update pinned documentation policy/render/curation contracts and final screenshot/diagram inventories to remove obsolete player workflows while preserving historical baseline identities, six safety invariants and meaningful accessibility/render gates. No release/tag, field-testing task or automatic merge is included.

- 2026-10-13: Keep the browser rendering gate for Pages builds while making
  headless Chrome startup tolerant of runner delays and silent stderr. A failed
  launch remains a CI failure after one fresh-profile retry.
- 2026-10-13: Post-release housekeeping records the completed owner merge and
  separately authorized publication without creating another active plan or
  changing the published v0.18.0 tag, package identity or assets.
- 2026-10-15: S132 includes #284's exact three dependency updates in the release
  candidate and corrects the pinned `docs/project/releasing.md` package wording
  to the implemented combined PixelBeacon model, alongside its canonical release
  page. Retain the existing package matrix, independent addon contract versions
  and configured local no-tag/no-push/no-publish rollover. Establish Plan058;
  candidate #302 closes only on owner merge, while #301 tracks later separately
  authorized tag/publication and artifact-integrity evidence. No runtime source,
  workflow, release configuration or field-testing requirement changes.

## [0.18.0] - 2026-10-13

### Highlights

- Follow clear recording and import guidance, with visible in-game command feedback
  and specific recovery actions for saved recordings.
- Start another recording while retaining earlier sessions, explicitly resume
  continuous capture, and discard individual sessions with confirmation.
- Import completed native Encounter.log files alongside addon history, with
  source provenance, duplicate handling and explicit metric availability. Native
  import supports normal/separate log version15.

### Added

- S125 connects Data Details to a copyable recording/import walkthrough and
  separates advanced recording recovery from maintainer catalog collection
  (issue #269).
- Inspect the selected last-saved recording before importing, including its
  path, modification time, environment, readiness and finished/partial counts.
  Source refresh and imported-history refresh have separate controls (issue #271).
- Add `/ewencounter start live|pts single|continuous`, validating the whole
  command before state changes and preserving active or retained sessions on
  repeated start. Stop remains idempotent (issue #270).

- S126 retains completed recordings across new starts, adds explicit continuous
  resume and confirmed per-session discard, and shows saved session provenance
  and whole-spool capacity (issue #273).

- S127 imports completed normal/separate version15 native Encounter.log files
  through explicit source selection, inspection and import, beside addon history
  (issue #272). Native facts need no catalog; unsupported capabilities have reasons.

### Fixed

- Use surface-aware emphasis throughout catalog and encounter details, and
  paint complete Next Step instructions across theme, scale and window sizes
  (issues #265 and #267).
- Show content-bound origin acknowledgment only for an eligible Live catalog;
  selection, refresh, content changes and unchecking reset installation intent
  (issue #266).
- Deliver both data-addon modules' replies through system chat independently
  of debug interception, with bounded initialization retry (issue #268).
- Distinguish missing, inaccessible, malformed, unsupported and mismatched
  saved sources from local-history store failures (issue #271).
- Refresh source inspection after failed imports and direct stopped empty
  sessions toward explicit restart guidance, preserving source bytes and
  imported history (issue #271).

### Decisions

- 2026-10-11: Documentation policy replaces the obsolete imported-only state
  assertions with last-saved source, timestamp/count, independent refresh and
  stale-selection contracts. Negative fixtures preserve each required instruction.
- 2026-10-11: S125 reuses the existing four-file addon bootstrap for a shared
  system-chat route. Initialization holds at most 64 replies and reports excess
  replies when chat becomes ready; recording cannot gain authority before its
  enable warning is delivered. No addon schema or dependency changes are needed.
- 2026-10-11: Last-saved inspection reuses the bounded stable-file reader and
  serialized encounter worker, carrying source identity and generation. Read
  metadata comes from the same handle; source validation and history append
  retain separate controlled diagnostics and source/history mutation boundaries.
- 2026-10-11: Essential Next Step rows derive height from wrapped content.
  Expanded dashboard cards share that measured height across responsive layouts;
  the former two fixed-height expectation is replaced by content-derived bounds.
  Data Details scrolls its body while keeping Close reachable.
- 2026-10-11: Plan050 is archived after S124 merged in PR #264. Plan051 groups
  issues #265 through #271 under S125; native logs and multiple retained sessions
  remain separately tracked by issues #272 and #273.

- 2026-10-13: S126 writes controller envelope v2/addon5 with immutable ordered
  terminal controller snapshots. Terminal capture formats and catalog/root versions
  remain unchanged. Whole-spool limits remain 100000 events/raw observations,
  1024 fights/interruptions and 32 MiB estimated bytes, with 32 retained sessions.
- 2026-10-13: Persisted creation sequences survive clear; explicit continuous
  resume appends a marker bound to the previous stop. Start retains old data
  without requiring an import acknowledgment or deletion.
- 2026-10-13: Encounter store schema5 adds durable first-import session ordering
  and atomic per-session snapshot preparation. Transactional schema1-4 migration
  preserves canonical bytes; deletion/reimport cannot reorder surviving sessions.
- 2026-10-13: External review exposed a pre-import migration commit. Schema1-4
  migration now shares the write transaction with collision preflight and append;
  rejected imports and no-op deletions preserve the existing store layout.
- 2026-10-13: Archive completed Plan051 after owner merge of PR #274 and create
  Plan052 for S126/#273. Native terminal-file import remains separate #272.

- 2026-10-13: S127 uses source-specific native schema1 evidence and store schema6.
  Migration from schema1-5 and native import share an immediate transaction;
  canonical original fields and shared first-import ordering remain immutable.
- 2026-10-13: Native normal/separate log version15 is independent of ESO API
  and addon versions. Explicit Live/PTS selection is labeled user provenance.
  Unknown records and incomplete boundaries stay explicit; hit and overflow stay
  separate. Facts do not require catalog authority; unsupported native capabilities
  remain unavailable. Native bounds permit completed files up to 256 MiB.
- 2026-10-13: Documentation policy replaces obsolete native-unsupported anchors
  with completed-file support, a matching render zoom probe and separate native
  capability/integrity guards.
  Negative fixtures preserve each boundary. Live tailing and historical platform
  qualification are not promoted; frozen historical coverage remains unchanged.
- 2026-10-13: Archive Plan052 after owner merge of PR #275 and create Plan053
  for S127/#272. Automatic push and official PR are authorized; owner merge and
  later publication remain separate.

- 2026-10-13: Native aggregate quantities use 128-bit integer arithmetic so
  valid unsigned 64-bit source amounts cannot overflow a fight total. The native
  record budget bounds every possible sum; original values remain unchanged.

- 2026-10-13: First external review found duplicate whole-store validation for
  addon details in mixed history. Detail requests now carry the summary's source
  kind and enter one source-specific service path; catalog changes do not rebuild
  native facts. Mixed-source worker/UI regressions cover the corrected routing.

- 2026-10-13: Round2 identified metadata scan amplification across many tiny
  native fights. Per-file context work now stops before snapshot/scanning beyond
  20 million record visits or 512 MiB context text, including irrelevant metadata.
  Context replacement/removal updates cached size, and new runs cannot reset the
  budget. Rejection occurs before history writes with a controlled diagnosis.

- 2026-10-13: S128 prepares the v0.18.0 candidate for merged S125-S127 through
  the governed local rollover. Plan053 is archived after owner merge of PR #276;
  Plan054 tracks candidate preparation for issue #279. Runtime, addon/store
  contracts, dependencies and pipeline pins remain unchanged. Owner final merge
  and separately authorized tag/package publication remain later steps.
- 2026-10-13: First S128 review corrected the release issue lifecycle. Parent
  #277 remains open through publication; candidate-preparation child #279 closes
  on owner merge. The PR links both without extending publication authority.

## [0.17.4] - 2026-10-07

### Highlights

- Update runtime dependencies, including the rustls security fix, while retaining
  authenticated local-service, database blob and addon import behavior.
- Repair Linux AppImage packaging with the official versioned builder and
  checksum, and refresh the pinned CodeQL scanner.

### Changed

- S124 consolidates dependency PRs #239, #240, #257 and #258: rustls 0.23.45,
  thiserror 2.0.21, ureq 3.4.2, rmcp 3.5.0, tokio 1.53.2, tokio-util 0.7.19,
  libc 0.2.190, mlua 0.12.2, getrandom 0.4.3 and base64 0.23.1 (issue #261).
- Refresh both CodeQL Actions to official v4.38.2 (PR #247, issue #262).
- Archive completed Plan049 and prepare the v0.17.4 candidate under Plan050,
  using the existing governed release procedure (issue #263).

### Fixed

- Resolve rustls advisory GHSA-2mjx-qc3c-rqvc through the patched 0.23.45 release.
- Pin the Linux release AppImage builder to official appimagetool 1.9.1 and its
  published SHA256 digest. Upstream changes to the mutable continuous download
  no longer break packaging with a stale checksum (issue #259).

### Decisions

- 2026-10-07: S124 retains existing runtime contracts and scoped dependency
  requirements. Targeted resolution avoids unrelated lockfile downgrades;
  coordinated rustls-webpki, thiserror-impl and mlua-sys updates follow their
  selected parents. Regression coverage exercises explicit MCP 2025-11-25
  initialization and canonical padded blob encodings before and after updates.
  No new runtime restrictions or addon schema changes are introduced.
- 2026-10-07: Both CodeQL init and analyze use official v4.38.2 commit
  `2892aa5e19bbd11bc0cff5427e3b750a04d9e3c2`, dereferenced from upstream
  annotated tag `88585263c0627ee42c0e1c5143a112c8d6f4aa18`. Existing workflow
  triggers, permissions and credential settings remain unchanged.
- 2026-10-07: The release workflow uses the versioned appimagetool 1.9.1 asset
  (upstream asset 324406736) with digest
  `ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0`,
  retaining strict checksum rejection before execution. The same tool and digest
  successfully packaged v0.17.3 in recovery run 37614572498. This repairs the
  normal pipeline for future tags; the published v0.17.3 tag and assets remain
  unchanged.

## [0.17.3] - 2026-10-07

### Highlights

- Repair keyboard and mouse attack admission when controller assignments are
  present, and remove the temporary HUD notice that shifted the gauges.
- Add Live/PTS game API compatibility diagnostics and reviewed addon declarations
  so source observations remain distinct from installed package support.
- Clarify encounter recording, saved-data import, addon installation and
  configuration, catalog collection and application logs across the interface
  and help. Add encounter lineage, catalog lifecycle and local API/MCP authority
  diagrams with complete text equivalents.

### Added

- S120 adds selected Live/PTS client and numeric addon API observations, with
  bounded revision-pinned sources and persistent supported, unsupported, or
  unknown diagnostics for both companion packages (issue #251).
- S121 audits and repairs encounter recording, saved-data import, addon setup,
  catalog collection and application-log messaging across desktop, in-game
  commands and public/bundled help. Instructions distinguish current game state
  from the last successfully imported save and explain each stop, clear, delete
  and removal scope.
- Accessible encounter-data lineage figure connects ordered original observations,
  validation and declared loss, immutable storage, kind-specific catalog lookup,
  versioned metrics and separately qualified provisional review prompts.
- S122 adds accessible catalog evidence lifecycle and shared HTTP/MCP authority
  maps with complete adjacent prose, preserving source rights, channel separation,
  explicit catalog selection and the authenticated read-only service contract
  (issues #221 and #223).

### Fixed

- S120 excludes positively identified controller assignments from desktop
  binding conflicts, restoring the demonstrated admission path for keyboard
  skills and mouse light attacks. PixelBeacon package 23 declares reviewed APIs
  101051 and 101050; update the managed addon and reload ESO (issue #248).
- Remove the transient HUD freshness row that shifted the gauges. Retention and
  input gating remain intact; loss, cause change, expiry, and recovery are logged
  once per transition (issue #250).

### Decisions

- 2026-10-05: S120 separates source observations from package support. Startup
  checks no longer stamp observed or cached future APIs into installed manifests;
  managed updates use reviewed embedded declarations. The source window is 30
  days, each of two reads has a five-second timeout, and failed checks remain
  unknown. A scoped constitution 5.0.1 wording correction reconciles existing
  S100-S102 PixelBeacon evidence with desktop-owned sequencing and synthesis.
  Repository fixtures cover the repair; installed real-game behavior is unobserved.
- 2026-10-05: S121 groups issues #249 and #222, preserves historical unused S115
  reservation traceability and leaves #221/#223 separate. Existing recording,
  schema, ownership, retention and input behavior remain unchanged. Documentation
  policy and headless rendering scripts expand their governed inventory and
  lineage/zoom coverage for the owned SVG; no workflow or runtime dependency changes.
- 2026-10-06: S122 regroups Plan048's remaining #221/#223 figures from unused
  S114/S113 reservations into one owner-authorized slice. The governed flow
  inventory expands from six to eight assets, with 64 paint cells, eight topology
  probes and two-theme narrow 200 percent/no-script evidence for both maps.
  Documentation policy/renderer scripts deliberately extend existing coverage;
  no workflow, tool pin, runtime contract or release behavior changes. DIA-008
  and DIA-009 update the manifest projection while retaining existing obligations.

- 2026-10-06: S123 prepares the v0.17.3 candidate through the existing governed
  rollover, archives completed Plan048 and establishes preparation-only Plan049
  for issue #255. Runtime contracts, dependencies, tool pins, workflows and
  package inventory remain unchanged. Owner merge and later tag/publication
  remain separate; installed and real-game behavior is unobserved.

## [0.17.2] - 2026-09-23

### Highlights

- Restore comfortable desktop control sizing after v0.17.1 applied oversized
  touch targets throughout the interface. This release uses the corrected
  BrandBuilder 2.0.1 fine-pointer layout while preserving readable text,
  focus treatment, and dashboard alignment.

### Fixed

- S119 adopts BrandBuilder 2.0.1's corrected egui density for precise-pointer
  desktop use. Normal controls now use the governed 28-point comfortable
  height, 8-by-4 point button padding, and 8-by-2 point item spacing instead
  of applying the 44-point conservative touch target globally. Dashboard card
  alignment, focus treatment, palette, typography, resource meters, identity,
  and product behavior remain unchanged (issue #241).

### Decisions

- 2026-09-22: S119 repins native brand provenance to BrandBuilder 2.0.1 and
  egui adapter 1.0.1, retains the exact checksummed 2.0.1 recovery
  distribution, and preserves all unchanged consumed identity, font, palette,
  and platform asset bytes. ESO Weave uses the fine-pointer comfortable
  profile because it supports keyboard and precise-pointer desktop input and
  does not expose validated touch capability detection.

## [0.17.1] - 2026-09-21

### Highlights

- Adopt the official BrandBuilder 2.0 visual system across the desktop,
  embedded documentation, installers, and Linux packages, including governed
  light and dark colors, typography, focus treatment, and application icons.
- Keep dashboard status labels, indicators, and values separated across
  supported themes, window widths, addon states, and enlarged text settings.

### Changed

- S117 adopts official package `eso-weave-brand-1.0.0-bb2.0.0` across the
  application, offline documentation, and applicable Windows and Linux assets.
  The runtime now uses governed semantic light and dark roles, 44-point
  interaction targets, 2-point focus treatment, Inter display/body weights,
  and Geist Mono technical metadata. Exact package, asset, and recovery hashes
  are enforced by local policy and regression tests (issue #233).

### Fixed

- S116 measures and bounds shared dashboard status-label columns, clips every
  row cell, preserves complete accessible labels when visible text truncates,
  and adds component plus full-surface collision gates across themes, widths,
  addon states, and enlarged logical text (issue #231).

### Decisions

- 2026-09-21: S117 extends the pinned documentation workflow to validate the
  exact brand adoption record whenever governed assets, policy, or runtime
  theme sources change. This keeps package provenance and artifact hashes in
  the hosted required-check path instead of relying on a developer-only gate.
- 2026-09-21: S117 replaces the pinned classic Win32 `assets/icon.ico` with
  the package's generated classic application icon, while retaining the
  already-current official Linux, AppImage, installer, runtime, documentation,
  banner, compatibility-logo, and social reference bytes.
- 2026-09-21: S117 adds the licensed Geist Mono Regular face and retains the
  exact checksummed BrandBuilder 2.0.0 recovery distribution. The repository
  stores a bounded consumer adoption record instead of mirroring unrelated web,
  mobile, Apple, macOS, MSIX, Tauri, and Wails suites.
- 2026-09-21: S117 follows `brand.json` and Interface Canon for the light
  background, card, muted-text, and destructive roles because those
  higher-authority values conflict with the generated egui adapter. The
  deviation is machine-recorded until a later adapter release resolves it.

## [0.17.0] - 2026-09-17

### Highlights

- Follow native ESO bindings for combat weaving, Fishing Interact, and Auto
  Potion Quickslot across keyboard, mouse, wheel, and modifier chords, while
  stale evidence continues to fail closed.
- Capture one encounter or a continuous session through the unified ESO Weave
  Data addon, retaining raw evidence, deterministic replay, interruption state,
  and historical presentation.
- Integrate local tools through an opt-in authenticated loopback HTTP and MCP
  service with player state, resources, and bounded read-only queries.
- Configure Ultimate alongside Health, Magicka, and Stamina for Auto Potion,
  retain requested potion enablement across restarts, and keep stale HUD values
  visible without granting them action authority.
- Use expanded offline documentation and troubleshooting guidance alongside a
  hardened supply chain and reliable bounded Windows service shutdown.

### Added

- S112 adds one accessible troubleshooting decision tree that routes five
  first-observation families to the next startup, game, PixelBeacon, input,
  encounter, or feature evidence check without claiming a diagnosis. The
  existing shared sequence and symptom guidance remain the complete authority,
  while source policy, generated-site policy, the finite figure inventory, and
  browser rendering and layout receipts now govern the fifth local SVG (issue
  #220). Dated decision 2026-09-17: the maintained figure inventory expands to
  21 meaningful placements and five flow diagrams by reusing the existing
  static SVG and shared native-dialog systems, with no new renderer or viewer.

- S111 audits all 49 published documentation pages against one reproducible
  four-gate visualization warrant. The exact `SUMMARY.md` inventory, approved
  and rejected candidates, cross-page clusters, all seven requested visual
  forms, accessibility and offline contracts, and update authorities now live
  in paired machine-readable and human records. Four atomic follow-up issues
  own the approved troubleshooting, catalog lifecycle, encounter lineage, and
  local-extension authority figures; S111 changes no published graphic or
  page content (issue #170; follow-ups #220 through #223).

- S110 adds Ultimate as an independent, default-off Auto Potion resource watch
  with the same 0 through 100 threshold controls as Health, Magicka, and
  Stamina. It consumes the existing atomic Ultimate observation, compares exact
  current-over-maximum ratios without floating-point or truncation errors,
  fails closed on unknown or zero-maximum evidence, preserves deterministic OR
  ordering and every existing action gate, and extends settings, diagnostics,
  tests, and documentation. The additive public threshold field advances the
  local-extension schema from `1.0.0` to `1.1.0` (issue #173).

- S109 publishes the complete Local API and MCP user and integrator guide,
  including enablement, discovery, authentication, player-state semantics,
  database queries, fixed limits, examples, compatibility, and troubleshooting.
  A machine-readable 58-field inventory is checked against production, and
  final HTTP and official RMCP evidence covers state, database, error, restart,
  recovery, disconnect, and bounded shutdown behavior (issue #180, epic #174).
  Dated decision 2026-09-17: the pinned documentation policy registers exactly
  this new canonical page, its eight semantic tables, and its three
  language-tagged examples while retaining all existing exact corpus checks.

- S108 adds one shared, bounded read-only SQLite query service for the fixed
  `catalog` and `encounters` database inventory. Authenticated HTTP and MCP
  clients receive equivalent safe schema discovery, typed parameter binding,
  exact value encodings, canonical errors, and fully materialized results.
  Layered SQLite defenses reject mutation and schema control, while global
  concurrency, duration, row, byte, SQL, parameter, and request bounds protect
  the desktop lifecycle (issue #179, epic #174).

- S107 exposes `esoweave://capabilities` and `esoweave://player-state` as the
  only fixed resources on the authenticated stateless MCP endpoint. Both return
  one canonical JSON text document from the S106 immutable snapshot authority,
  preserve the active service generation and all knowledge and freshness
  semantics, and match their HTTP counterparts field for field. Official RMCP
  client coverage verifies initialize, exact discovery metadata, reads,
  revision recovery, non-reflective unknown-resource errors, and existing
  lifecycle and transport guards. Database resources and queries remain
  unavailable for issue #179 (issue #178, epic #174).

- S106 adds a dedicated immutable canonical player-state publisher and
  authenticated `GET /api/v1`, `/api/v1/capabilities`, and
  `/api/v1/player-state` adapters. The schema covers every maintained S104
  application, game, PixelBus, player, automation, and interpretation path,
  preserves unknown, unavailable, dormant, fresh, and stale distinctions,
  advances revisions only for semantic changes, and lets slow HTTP readers
  serialize one coherent revision without holding UI or worker locks. MCP
  resources and database queries remain unadvertised for their dependent slices
  (issue #177, epic #174).

- S105 adds one persisted, off-by-default Local API and MCP server setting that
  owns an authenticated `127.0.0.1:18765` listener, a minimal stateless MCP
  initialization surface, non-secret atomic discovery, truthful lifecycle and
  endpoint status, explicit credential copy, and bounded owned shutdown. Host,
  Origin, bearer, and request-size checks protect the shared router; port
  collisions, rapid toggles, partial starts, recovery, and exit remain atomic
  and observable without exposing player state or database operations early
  (issue #176, epic #174).

- S102 makes live PixelBeacon evidence authoritative for Fishing Interact and
  Auto Potion Quickslot. One shared autonomous chord executor validates the
  binding generation and every applicable runtime gate, supports keyboard,
  mouse, wheel, and modifier chords, preserves physical modifier ownership, and
  records potion retry time only after a successful primary press. Settings now
  show both bindings read-only, while legacy gameplay-key fields load safely and
  disappear on save (issue #208, epic #188).

- S101 makes current PixelBeacon binding evidence authoritative for Skill 1
  through 5, Ultimate, Synergy, Attack, and Block. Exact keyboard, mouse, wheel,
  and modifier chords now drive interception and all four weave sequences on
  Windows and Linux. Missing, conflicting, stale, duplicated, or physically
  incompatible evidence passes through, binding replacement cancels queued and
  running work, and generated-control ownership performs reverse-order cleanup.
  Desktop keybinding settings now retain only the independent F1, F2, and F3
  application toggles (issue #207).

- S100 adds fixed-size, read-only PixelBeacon evidence for the native ESO
  bindings of Skill 1 through 5, Ultimate, Synergy, Attack, Block, Interact, and
  Quickslot. A portable keyboard-and-mouse chord model and protocol-6 decoder
  distinguish unavailable, unbound, conflicting, unsupported, and valid states,
  preserve older layouts, reject malformed or transposed cells, and leave all
  automation and settings unchanged for the next children of epic #188
  (issue #206).

- S099 defines protected `main` as the repository-policy trust anchor, keeps
  collaboration and proposed branch content outside the authority chain, adds a
  deterministic workflow and local-skill policy gate, pins executable workflow
  dependencies, verifies release tooling by digest, and enforces pull-request
  integration through hosted repository controls. A dedicated base-owned,
  read-only workflow scans proposed files without executing them (issue #181).

- S098 adds a configurable 0 through 999 second stale-retention interval,
  defaulting to 120, and keeps one coherent rendered player-state snapshot
  visible across runtime, focus, or signal loss with an accessible cause and age.
  Fresh evidence replaces it immediately, expiry restores the existing fallback,
  zero clears immediately, and no retained value can authorize input (issue #171).

- S097 persists requested Auto Potion enablement in session-state schema 4,
  restores it through the existing fail-closed controller, makes UI and F3
  toggles share the coalesced and close-time save authority, defaults legacy and
  malformed state safely, and updates canonical restart guidance without
  changing any input eligibility rule (issue #172).

- S096 adds explicit single-encounter and continuous-until-disabled capture
  modes through user-owned in-game controls, a bounded ordered session spool,
  truthful interruption and hard-failure evidence, atomic multi-encounter
  import with snapshot-authenticated session indexes, fail-closed recovered-state
  validation, historical-only desktop session presentation, and managed
  data-addon package version 2 delivery (issue #183, epic #182).

- S095 adds deterministic raw-to-normalized encounter replay for current
  addon-v3 schema-v2 captures, rejects divergent compatibility projections before
  storage, preserves partial and legacy evidence with explicit replay outcomes,
  migrates the immutable encounter store to schema v3 without changing canonical
  record formats, and completes the Live/PTS include and exclude decision matrix
  (issue #200, parent #186).

- S094 establishes a versioned lossless raw-source envelope for the encounter
  callbacks and normalization-dependent API observations already selected by
  ESO Weave Data. Exact local scalar values, source order, versions, declared
  loss, compatibility projections, and non-destructive v1 history support form
  the first bounded tranche of issue #186 (issue #198).
- S093 adds a first-class ESO Weave Data lifecycle row directly beneath
  PixelBeacon with Install, Update, atomic Repair, and confirmed Uninstall
  controls. The Data Details view uses dedicated rows to keep ownership,
  compatibility, configured
  enablement, loading, reload need, ESO runtime, catalog activity, encounter
  activity, and the next safe step explicit without manufacturing a live addon
  channel (issue #185).
- S092 replaces the temporary collector and encounter packages with one
  marker-managed `EsoWeaveData` package. Its bootstrap, catalog module, and
  encounter module use isolated namespaces and SavedVariables subtrees, a
  128 MiB hostile-input envelope, module-local clear commands, and an exact
  rollback-safe lifecycle that never changes PixelBeacon or deletes shared
  user data (issues #182, #184).
- Publish a source-pinned provisional `Encounter.log` ingestion hierarchy and
  reproducible Windows and Linux/Proton verification matrix, while retaining
  terminal SavedVariables import as the supported fallback (issue #187).
- Publish the no-go decision for real-time desktop-to-addon commands. The
  approved desktop command vocabulary remains empty and user slash controls
  remain authoritative (issue #189).
- Publish the repository's GitHub-native project-management operating guide in
  the bundled development documentation, reconciled with ESO Weave's actual
  labels, milestones, Project fields, non-blocking verification policy, and
  pull-request lifecycle (issue #167).

### Fixed

- S113 makes local API and MCP shutdown cancellation begin synchronously on the
  caller before the owner thread consumes its terminal command, preventing
  Windows scheduler latency from consuming the bounded connection-teardown
  budget. Command processing remains authoritative for discovery cleanup and
  thread completion, timeout diagnostics now report the configured duration,
  and repeated official-client coverage guards the race for v0.17.0 (issue
  #226; release #227).

- S103 reconstructs all four documentation flow diagrams on taller canvases
  with explicit stages, independent connector lanes, and unambiguous branch
  labels. A generated direct-SVG layout receipt now enforces stage spacing,
  unrelated-node clearance, route intersections, label association, arrowhead
  clearance, canvas containment for every visible text and graphical element,
  and exact reconciliation between rendered arrow paths and topology metadata.
  Tall expanded diagrams retain their normal rendered width and use bounded
  modal scrolling instead of shrinking labels (issue #168).

- S092 repairs the v0.16.0 main-branch CI regression by making collector-capture
  integration requests use the current package version and aligning the committed
  capture fixture with that same authority (issue #165).

### Decisions

- 2026-09-17: Replace the pre-protection direct release push with a reviewed
  release-branch rollover. `cargo release` now creates the version commit but
  neither a tag nor a push; after the pull request merges, the exact `main`
  commit must pass CI, documentation checks, and CodeQL before the maintainer
  creates and pushes its annotated release tag. This preserves enforced branch
  protection, the human merge ritual, and post-merge verification without
  granting the release workflow write access to `main`.

- 2026-09-17: Implement database access through one transport-neutral service
  that opens a defended short-lived read-only SQLite connection per operation
  and executes synchronous work on Tokio blocking workers behind one shared
  two-permit admission gate. Enable only rusqlite's safe authorizer and runtime
  limit features plus standard base64 encoding. Keep current database paths in
  a private replaceable registry so later catalog generations are visible
  without exposing paths or retaining old connections.

- 2026-09-17: Implement MCP player state as two native fixed resources over the
  existing snapshot publisher, with no resource templates, subscriptions,
  notifications, prompts, tools, mutable sessions, or second cache. Enable
  RMCP's client and Reqwest Streamable HTTP transport only for dev builds so
  contract tests cover the official client handshake and wire behavior while
  release builds retain the server-only dependency surface.

- 2026-09-17: Give external player state its own transport-independent snapshot
  authority instead of serializing `AppView`, whose presentation strings and
  retained HUD values are not runtime truth. Publish immutable revisions through
  a short shared-reference handoff, overlay service generation at HTTP response
  time, and align process mutation with capture lock order so a revision cannot
  combine pre-transition controller facts with post-transition game facts. Raw
  observations that are not retained, including the current fishing B1 sample,
  remain explicitly unknown rather than being inferred from controller phase.

- 2026-09-16: Ship the S104-selected Axum 0.8.9, RMCP 3.4.0, Tokio
  1.53.1, and Tokio Util 0.7.16 stack as one dedicated current-thread runtime
  owner. S105 mounts an empty stateless RMCP handler so HTTP and MCP share one
  atomic lifecycle now, while issues #177 through #179 retain ownership of
  canonical observations, MCP resources, and queries. Persist one OS-random
  256-bit bearer credential before first listener availability, restrict the
  Unix settings file to the current user, and reveal the secret only through an
  explicit clipboard copy action.

- 2026-09-15: Make the pinned responsive-table resize receipt wait for the same
  two browser animation frames already required by its table matrix. The prior
  immediate post-navigation read could run before the table initializer's
  scheduled frame and report correct overflow geometry without the focus or
  hint semantics that were about to be applied. This stabilizes evidence timing
  only and changes no documentation or application behavior.

- 2026-09-15: Select exact future versions Axum 0.8.9 and official RMCP
  3.4.0 on Tokio 1.53.1 for one authenticated `127.0.0.1:18765` listener.
  HTTP and stateless MCP Streamable HTTP will share immutable revisioned state,
  one bounded query service, one error vocabulary, Host and Origin validation,
  and a 3-second shutdown boundary. Expose only `catalog` and `encounters`, with
  layered SQLite read-only enforcement and exact concurrency, duration, row,
  byte, SQL, parameter, and body limits. S104 records this contract without
  shipping the service (issue #175, epic #174).

- 2026-09-15: Keep the diagrams 400 SVG units wide and grow them vertically so
  narrow-screen text scale does not regress. Mark nodes, stages, edges, and
  branch labels with inert topology metadata, then measure the generated SVG DOM
  in the existing hidden Chrome process. This replaces subjective paint-only
  evidence with actionable geometry without adding a renderer, dependency, or
  browser-specific pixel baseline.

- 2026-09-15: Let tall figures retain intrinsic width inside the existing
  bounded, scrollable dialog panel instead of fitting their full height into the
  viewport. Require each expanded diagram to render at least as wide as its
  normal state. This narrowly extends the S088 viewer contract because fitting a
  400 by 1080 diagram into 744 vertical pixels made its labels smaller after the
  reader selected Expand image.

- 2026-09-15: Generalize the Fishing authorization generation into one non-roll
  autonomous controller boundary shared with Auto Potion. Keep policy in each
  controller, place portable chord ownership in the input layer, and ignore
  legacy Interact and Quickslot settings without fallback. This avoids importing
  combat-only roll policy or duplicating cancellation-sensitive synthesis logic.

- 2026-09-15: Make the coherent native binding snapshot the sole authority for
  combat interception and synthesis. Trigger matching is exact, generated
  modifiers use Control, Alt, Shift, Command order, application-owned releases
  run in reverse, and any user-held modifier absent from a target chord makes
  the original action pass through. Interact and Quickslot consumption remains
  deferred to S102.

- 2026-09-15: Decompose native binding authority into evidence, combat
  consumption, and Fishing plus Auto Potion migration. S100 publishes one
  fixed RGB cell per action with color-spaced control nibbles and an exact packed
  modifier and action check. It inspects ESO bindings only through read APIs and
  permanently rejects mutation APIs, custom binding declarations, and binding
  SavedVariables in tests. The new troubleshooting state table advances the
  frozen documentation inventory to 60 tables across 27 published pages.

- 2026-09-15: Correct the pinned CI bootstrap notice to describe the actual
  running-workflow fallback without claiming that protected `main` lacks the
  policy. This changes diagnostic wording only, not trust-policy execution.

- 2026-09-15: Treat direct operator instructions as mutation authority and
  protected `main` policy as a constraining trust anchor. Issues, pull requests,
  reviews, reactions, logs, artifacts, external content, generated text, and
  unmerged branch guidance remain untrusted data and cannot expand scope or
  permissions. Remove unrelated high-risk local skills rather than retaining
  auto-discoverable guidance with no ESO Weave development purpose.

- 2026-09-15: Pin every GitHub Action invocation to a reviewed commit, disable
  checkout credential persistence, restrict Action publishers, and verify the
  moving AppImage tool asset against a fixed digest before execution. Protect
  `main` with strict pull-request checks, administrator enforcement, resolved
  conversations, linear history, and force-push and deletion blocking. The
  single-maintainer repository keeps a zero independent-approval count to avoid
  an impossible self-approval gate while preserving the final human merge ritual.

- 2026-09-15: Deliberately permit `pull_request_target` only for the dedicated
  Trust boundary workflow. A normal pull-request workflow can be changed by the
  proposal it evaluates, so the protected-base workflow uses read-only authority,
  fetches the proposed immutable SHA without retained credentials, and scans but
  never executes proposed files.

- 2026-09-15: Keep stale HUD values only as rendered, process-local App Model
  output governed by one injected monotonic interval. Game State records only the
  coherent-to-incoherent transition time from the existing Pixel Bus clock, so a
  delayed repaint cannot reset age, and the original deadline caps later setting
  increases. Reader routing, controllers, and input gates continue to consume
  current evidence and fail closed immediately, so presentation retention has no
  reverse path into action authority.

- 2026-09-15: Deliberately supersede S039 research decision R7 and S043
  requirement FR-002. Requested Auto Potion enablement now persists like other
  operator-intent toggles, while effective state, telemetry, blockers, retry
  history, and every input authorization gate remain transient and fail closed.

- 2026-09-15: Amend the constitution to 5.0.0. Replace one-shot-only encounter
  authority with exactly single and continuous capture modes while retaining
  explicit in-game user action, aggregate bounds, exact selected-source values,
  declared interruption and loss, local ownership, and no gameplay automation.
- 2026-09-15: Deliberately replace issue #183's desktop-button assumption with
  one authoritative in-game toggle and historical-only desktop status. S092
  proved that no supported real-time desktop-to-addon command path satisfies
  delivery, acknowledgement, and account-visibility requirements.
- 2026-09-15: Version continuous controller state independently as outer state
  schema 1 and addon version 4 while retaining nested S095 capture schema 2,
  addon-format version 3, and canonical format 2. Mid-combat starts are explicit
  partial evidence rather than fabricated complete or replay-verified captures.

- 2026-09-15: Keep encounter capture schema v2 while advancing the producer to
  addon version 3 with normalization profile version 1. This avoids undocumented
  hard-coded ESO enum numbers and preserves pre-profile history. Complete current
  captures must replay exactly, raw loss is indeterminate, and legacy replay is
  unavailable rather than fabricated (issue #200).

- 2026-09-15: Amend the constitution to 4.0.0. Deliberately selected encounter
  sources retain their exact scalar values locally, including names and
  identifiers, while one-shot authority, hard bounds, declared loss, no upload,
  value-free diagnostics, and no gameplay authority remain mandatory.
- 2026-09-15: Keep normalized encounter events as a linked compatibility
  projection during S094 and make a separate raw source sequence authoritative.
  Defer full Rust-side renormalization and event-family expansion to later #186
  slices.
- 2026-09-15: Preserve schema-v1 SavedVariables and immutable SQLite bytes
  without fabricated raw evidence or hash rewriting during the v2 transition.
- 2026-09-13: Treat data-addon installation, ownership, compatibility,
  configured enablement, loading, reload need, runtime, catalog activity, and
  encounter activity as separate evidence facts. ESO process state is not addon
  load proof, and flush-bound SavedVariables is never called live evidence.
- 2026-09-13: Make System and State the sole data-addon lifecycle authority.
  Catalog Update retains capture and catalog-build workflow controls but no
  longer duplicates package install or uninstall actions.
- 2026-09-13: Amend the constitution to 3.0.0 and replace the three-package
  development topology with exactly PixelBeacon and ESO Weave Data. Catalog
  and encounter modules retain separate activation, bounds, namespaces, and
  state ownership inside the shared data package.
- 2026-09-13: Bound the shared `EsoWeaveData.lua` hostile-input envelope at
  128 MiB while retaining all module-specific record, chunk, string, event,
  actor, and estimated-byte limits. The desktop no longer deletes that file.
- 2026-09-13: Select incremental native encounter-log tailing only as a
  provisional preferred candidate pending platform receipts. Terminal native
  logging and terminal SavedVariables import remain ordered fallbacks.
- 2026-09-13: Reject real-time companion-to-addon command ingress under the
  documented ESO APIs. Reconsider only for a documented inbound API or a
  separately authorized live-account binding experiment.
- 2026-09-13: Update the pinned release inventory so the embedded ESO Weave
  Data package is one exact four-file asset rather than two development addons.
- 2026-09-13: Consume the untracked generic project-management guide into the
  published development tree, adapting it to the existing ESO Weave Delivery
  Project instead of maintaining a second generic governance contract. Expand
  the exact documentation table inventory from 55 tables across 26 pages to 59
  tables across 27 pages.
- 2026-09-11: Amend the pinned release rollover and documentation-policy checks
  so every future package version bump also updates the committed collector-capture
  fixture with exact cardinality. This prevents a successful release from leaving
  the following main-branch CI run red because of a stale fixture version.

## [0.16.0] - 2026-09-11

### Highlights

- Capture one privacy-minimized encounter with a dedicated addon, import it into
  local history, inspect loss-aware DPS, HPS, ability share, effect uptime, and
  cast order, then review deterministic provisional prompts with complete
  evidence provenance.
- Use the new bundled versioned ESO catalog, bounded discovery collector,
  reviewed Live and PTS candidate pipeline, explicit user-initiated updates, and
  placeholder-first local icon cache without redistributing game artwork.
- Browse substantially refreshed offline documentation with official branding,
  a formal glossary, guided screenshots, accessible diagrams and figure
  expansion, restored code highlighting, and responsive keyboard-accessible
  tables.

### Added

- S090 adds deterministic `s090-v1` encounter review prompts over one immutable
  S077 projection. At most one dominant known-ability damage prompt and one low
  known-effect uptime prompt appear after observed facts, each with complete
  encounter, projection, calculation, catalog, channel, API, raw-hash, and policy
  provenance. Exact duration, cast-count, loss, and rule-local unknown-ID gates
  qualify or suppress advice without persistence, network or model calls,
  telemetry, or any gameplay-action authority (issue #136).
  The new policy table advances the maintained documentation inventory to 55
  published tables across 26 pages.
- S089 inventories all 54 published Markdown tables across 26 pages and adds
  responsive semantic containment with compact, dense, very dense, and five
  named-page profiles. Only genuinely overflowing tables receive a visible
  scroll instruction, named keyboard focus region, deterministic arrow-key
  scrolling, and tracked scroll state. Resize, font readiness, 200 percent page
  scale, print, blocked-script fallback, generated semantics, and a 20-cell
  Navy, Light, narrow, and wide browser matrix are enforced without adding a
  dependency or alternate mobile markup (issue #127).
- S088 gives all 20 meaningful documentation image placements one visible,
  keyboard-accessible expansion control and one shared native modal with close,
  backdrop, Escape, inert-background, caption-description, intrinsic-sizing, and
  exact focus-return behavior. It also establishes a readable body-relative
  caption hierarchy and adds source policy plus a 20-cell light, dark, narrow,
  and wide browser matrix without a dependency or network resource. Trusted
  pointer hit tests, sequential focus, 200 percent scale, print, blocked-script,
  modal-caption, and both brand-surface observations complete the browser receipt
  (issues #155 and #156).
- S087 inventories all 23 documentation fences, corrects 12 prompt-free
  commands to accurate Bash metadata, explicitly binds eight intentional plain
  blocks, extends mdBook's bundled Highlight.js runtime with local command and
  PowerShell grammars, and enforces exact text, selection, contained scrolling,
  offline assets, and AA token contrast across 40 theme and viewport browser
  observations (issue #157).
- S085 establishes `S###` as the only published work-slice provenance form,
  replaces 31 long slice-prefixed test-symbol mentions with behavioral evidence
  and compact repository links, preserves exact identifiers in source and stable
  representative relationships in unpublished project evidence, and enforces the
  convention in Markdown and generated HTML while retaining the exact
  encounter-metrics algorithm identifier (issue #126).
- S084 adds nine task-focused local documentation visuals: seven deterministic
  application captures for first launch, System and State, Weaving, Auto Potion,
  and PixelBeacon; the maintainer-supplied Windows MSI Properties image; and a
  clearly labeled synthetic PixelBeacon overlay. Exact provenance, lossless crop
  rectangles, alternative text, captions, responsive layout, offline delivery,
  and the refresh workflow are enforced by documentation policy (issue #125).
- S083 adds a development-only deterministic documentation capture sandbox with
  seven truthful application scenes, dark and light themes, narrow and wide
  viewports, an ordered receipt manifest, and repository-contained generated
  output. The headless target opens no native window, uses no live ESO state,
  constructs no operating-system input or screen backend, calls no addon lifecycle
  mutation, resolves no personal configuration directory, and asserts that every
  scene emits no input action (issue #124).
- S082 adds four purposeful top-down diagrams for architecture ownership, action
  authorization, coherent safety recovery, and Pixel Bus frame validation. Each
  checked-in local SVG has internal accessibility metadata, a meaningful image
  alternative, a complete adjacent text equivalent, responsive containment, and
  policy-enforced static and offline delivery (issue #123).
- S081 turns the Brand Standard into a visual reference with byte-identical local
  copies of the approved banner, badged mark, and badge-less glyph, valid dark and
  light surface examples, reproduction and compatibility-output guidance, and
  accessible bounded chips beside all 25 dark and light palette tokens. Source,
  asset identity, responsive styling, and generated offline delivery are enforced
  by documentation policy (issue #122).
- S080 replaces the documentation landing-page square mark with the official
  full-color wordmark, adds an accessible semantic build-time snapshot of the
  package handle, applicability version, release date, and canonical repository,
  and enforces those values plus local banner delivery against their repository
  authorities (issue #121).
- S079 replaces the split bullet glossary and Search vocabulary list with one
  formal alphabetical reference covering the complete established terminology
  map, explicit aliases, definitions, canonical related pages, accessible
  populated-letter navigation, responsive focus targets, and policy-enforced
  source and generated-search integrity (issue #120).
- S078 adds a private local Encounter History window with explicit import from
  the selected Live or PTS environment, deterministic raw summaries, on-demand
  versioned observed metrics, visible capture loss and catalog coverage,
  distinct store/catalog compatibility states, and confirmed one/all deletion
  through a serialized background worker (issue #135).
- S077 adds deterministic algorithm-versioned encounter projections for observed
  DPS, effective HPS, ability damage share, effect uptime, and cast order, with
  explicit loss quality, exact catalog compatibility, known/unknown ID receipts,
  later catalog reconciliation, and atomic rebuildable JSON output (issue #134).
- S076 adds bounded non-executing import for terminal encounter SavedVariables,
  strict schema, payload, privacy, ordering, and loss validation, deterministic
  canonical SHA-256 identity, immutable user-owned SQLite storage, idempotent
  reimport, collision preservation, deterministic listing, explicit deletion,
  and atomically published snapshot backups (issue #133).
- S075 adds a separately identified, explicitly armed encounter addon that
  records one bounded Live or PTS combat observation with encounter-local actors,
  authoritative sequence and elapsed time, fourteen event families, declared
  loss, local clearing, and no persisted personal names, upload, Pixel Bus
  transport, or automation authority (issue #132).
- S074 adds an accessible, user-initiated catalog update workflow with
  background Live and PTS status, verified local candidate discovery, explicit
  origin acknowledgement, immutable user-data installation, atomic selection,
  cooperative cancellation, rollback, startup recovery, redacted receipts, and
  a save-boundary-gated local collector path that remains separate from
  PixelBeacon (issue #118).
- S073 adds a reviewed catalog candidate pipeline with exact Live and PTS
  version tuples, bounded local or explicitly opted-in HTTPS acquisition,
  immutable source and icon caches, removal thresholds, canonical redacted
  reports, deterministic no-clobber candidates, and a pinned read-only
  scheduled workflow. Candidate review additionally enforces exact source
  rights, cache-independent provenance, coverage and redistribution downgrade
  gates, visible stale-cache warnings, post-install source and icon cache
  publication, and a bounded scheduled job (issue #117).
- S072 adds a placeholder-first local icon cache with explicit virtual-path
  mappings, bounded PNG and DDS decoding, deterministic content-addressed PNG
  objects, immutable verified manifests, and no network or distributable game
  image bytes (issue #116).
- S071 adds an explicit bounded in-game discovery addon, deterministic
  checksummed SavedVariables export, a non-executing restricted importer,
  atomic normalized staging, and an isolated marker-gated lifecycle for five
  API-visible catalog categories (issue #115).
- S070 adds a deterministic provenance-backed SQLite catalog compiler, stable
  semantic and artifact checksums, integrity and diff reports, atomic rollback,
  typed read-only application access, visible graceful degradation, and one
  rights-compatible baseline across supported packages (issue #114).
- S069 adds a validated user-owned encounter model, deterministic synthetic
  metric projection, explicit order and loss semantics, privacy-minimized raw
  retention, unknown-ID reconciliation, and a Combat Metrics parity roadmap
  (issue #113).
- S068 adds a validated ESO catalog source contract with category-specific
  stable identities, honest completeness classes, immutable live and PTS
  evidence, explicit redistribution decisions, and compiler, collector, and
  icon handoffs (issue #112).

### Changed

- S091 prepares the v0.16.0 game-data and encounter-analysis release candidate,
  reconciles the cargo-release rollover with the bundled documentation snapshot,
  and validates that both landing metadata fields advance with exact
  cardinality. The detailed record covers all 23 merged pull requests since
  v0.15.1, while three independent field-verification issues remain nonblocking
  (issue #163).
- S076 centralizes the collector and encounter data-only SavedVariables grammar
  in one bounded non-executing parser while preserving separate roots, limits,
  schemas, and destinations.

### Fixed

- S086 gives all four documentation flow diagrams explicit intrinsic geometry,
  preserves the aspect ratio of mdBook's expanded clones, removes duplicate
  assistive-technology announcements, and adds source-to-generated identity,
  zoom-DOM, media-type, and dependency-free browser rendering regressions across
  light and navy themes at narrow and wide viewports (issue #154).

### Decisions

- 2026-09-11: Target v0.16.0 because the versioned game-data catalog, user-owned
  encounter capture and history, observed metrics, evidence-scoped prompts, and
  substantial offline manual improvements are backward-compatible capabilities.
  Amend the pinned release configuration and guide because S080 introduced
  enforced documentation version and date fields without adding them to the
  one-command rollover. Match each semantic metadata field with exact
  cardinality, share cargo-release's version and date templates, enforce the
  contract in documentation policy, and trigger that policy whenever the release
  configuration changes. Clarify that Cargo controls application and package
  versions while addon manifests retain independent contract versions.
- 2026-09-11: Implement encounter recommendations as a pure top-level domain over
  an immutable versioned projection, not as part of Encounter Metrics, storage,
  catalog lookup, or egui rendering. Keep every prompt provisional and bounded to
  evidence the current projection actually supplies. Suppress globally only for
  duration below 10 seconds, fewer than three casts, invalid sequence evidence,
  or at least 10 percent declared loss. Unknown IDs qualify known-target advice,
  unknown targets are omitted, and at least 25 percent unknown damage share
  suppresses only the damage rule so unrelated uncertainty cannot become a false
  global blocker. Archive completed Plan 039 and activate Plan 040 for S090.
- 2026-09-11: Preserve semantic Markdown tables and mdBook's existing local
  overflow wrapper as the script-free authority. Add one progressive geometry
  enhancer instead of duplicate cards, hidden columns, smaller text, or a table
  library. Only measured overflow creates a named and described focus region;
  ResizeObserver, font readiness, and resize remove that state when it becomes
  obsolete. Use normal token wrapping, named width profiles for the five
  correctness-bearing references, and print-only fixed layout plus emergency
  wrapping that fits every column on the page.
- 2026-09-11: Replace mdBook's generated checkbox image modal at runtime with
  one local native dialog shared by Markdown diagrams and raw HTML figures. The
  checkbox behavior lacks the required obvious close control, dialog semantics,
  caption association, background inertness, and exact focus return; patching it
  would retain duplicate modal state and invalid nested interaction. Keep every
  authored figure readable without JavaScript, preserve the diagram rendering
  evidence, add no viewer dependency, and use `0.9em` for captions because
  mdBook's 10-pixel root would make the initially suggested `0.9rem` only 9
  pixels rather than the required body-relative 14.4 pixels.
- 2026-09-11: Retain the four static local SVG diagrams as their own delivery
  authority and harden their compatibility contract instead of adding Mermaid,
  alternate raster assets, or a page-time renderer. Require intrinsic dimensions
  equal to each viewBox, byte-identical generated assets, scoped normal and
  expanded sizing, and one decorative expanded clone. Add a single
  dependency-free Chrome DevTools smoke that serves only generated local files,
  uses a host-provided headless browser with hidden Windows process creation, and
  validates semantic geometry and raster paint rather than brittle screenshot
  hashes. The pinned documentation workflow runs this bounded matrix after build.
- 2026-09-11: Keep deterministic documentation capture structurally outside the
  shipped application as a no-harness integration-test target. Require an explicit
  `--capture-to` marker and repository-local destination before initializing WGPU
  or retaining generated files, and stage every exact output without following
  symlink collisions. Exercise the real application frame seam with bundled fonts
  and use only synthetic deterministic scene state. The published egui_kittest
  WGPU feature currently requests unavailable `pollster ^1.0`, so retain
  egui_kittest for frame driving and adapt its upstream offscreen design through
  matching test-only egui-wgpu plus available pollster 0.4. This proportional
  dependency deviation preserves production isolation without building a parallel
  painter.
- 2026-09-11: Use four checked-in static SVG files as both editable source and
  delivered documentation assets for the selected architecture, authorization,
  recovery, and validation flows. Avoid Mermaid, a browser renderer, a build-time
  generator, external fonts, and remote assets because those add theme, security,
  and offline failure modes without improving this bounded set. Require internal
  title and description metadata, exact meaningful image alternatives, complete
  adjacent text equivalents, labeled non-color outcomes, an opaque ink canvas,
  top-down progression, and policy checks over source and generated delivery.
- 2026-09-10: Treat the full-color banner, badged mark SVG, and badge-less glyph
  SVG as the approved Brand Standard set. Publish byte-identical local copies for
  Pages and bundled documentation, label older clear and white raster logos as
  generated compatibility outputs rather than masters, and never demonstrate the
  badge-less glyph on a light surface. Represent each palette token with a static,
  labeled chip beside visible role, hex, and use text, with a theme-independent
  boundary and no JavaScript, network request, image regeneration, or application
  behavior. Trigger the documentation and Pages workflow when any approved asset
  authority changes so byte-identity policy cannot be bypassed by path filtering.
- 2026-09-10: Keep landing-page project metadata as an explicitly static
  build-time snapshot. Treat the package name, version, and repository in
  `Cargo.toml` plus the matching dated release heading in `CHANGELOG.md` as its
  existing authorities, and fail documentation policy when the authored block
  drifts. Copy the approved full-color banner byte-for-byte into the mdBook source,
  preserve ESO Weave Documentation as the accessible H1 while showing only
  Documentation beside the visual wordmark, and add no preprocessor, network
  query, second metadata file, or runtime behavior. Trigger documentation policy
  whenever either metadata authority changes, enforce normal-text contrast for
  metadata labels, and reject every hidden-text rule that removes the H1 wording
  from assistive technology.
- 2026-09-10: Use native H2 letter groups and H3 canonical terms for the formal
  glossary, with visible Aliases and Related fields plus one labeled wrapping
  alphabet navigation region. Preserve the complete S059 terminology map as well
  as the smaller legacy glossary inventory, rather than publishing a formally
  structured but incomplete reference. Keep Markdown as the single authored
  authority and add no generator, JavaScript search replacement, external asset,
  or runtime application behavior.
- 2026-09-10: Keep S078 encounter projections disposable and calculate only the
  selected raw encounter against the current catalog path. Store UI-imported raw
  history under the per-user application root, derive the fixed terminal capture
  path from the explicitly selected ESO environment, and serialize all history
  I/O outside the render thread. Do not add a derived database, arbitrary scan,
  file-picker dependency, automatic retention, upload, telemetry, or action
  coupling. Preserve raw summaries whenever catalog detail is unavailable.
- 2026-09-10: Implement encounter calculation as an explicit schema-v1 canonical
  JSON projection over the immutable S076 raw store and a verified exact-channel,
  exact-API catalog. Retain algorithm ID `s069-v1`, omit creation time for byte
  reproducibility, identify the local player by combat source type 1 rather than
  allocation-order actor ID, exclude pets until ownership is observed, and derive
  effect uptime from clipped unions of recorded durations anchored at elapsed
  event time. Keep live semantic parity under issue #131 and defer any indexed
  derived database to the history UI contract in issue #135.
- 2026-09-10: Normalize validated terminal encounter facts into deterministic
  compact JSON and use their SHA-256 as immutable raw identity while retaining a
  separate source-byte hash for each import attempt. Keep those records in a
  dedicated caller-selected SQLite store with no update path, no automatic
  pruning, and explicit consistent backup and deletion. Accept truthful partial
  captures, retain unknown numeric IDs and Live or PTS provenance, and reject
  corrupt or future-version stores in place. Share only the restricted table
  grammar with collector import so the two typed schemas and destinations remain
  independent.
- 2026-09-09: Amend the constitution to 2.2.0 for a third narrow addon bridge,
  keeping encounter capture separately identified from PixelBeacon and the
  discovery collector. Require explicit one-encounter Live or PTS authority,
  encounter-local actors, bounded events and conservative byte estimates,
  reserved loss and terminal capacity, no personal names or upload, and no
  action authority. Execute the exact addon under a vendored test-only Lua 5.1
  runtime because source-string checks cannot prove consent, privacy, overflow,
  recovery, or callback teardown. Leave hostile import and canonical SHA-256 to
  issue #133 and live parity and storage measurement to issue #131.
- 2026-09-09: Keep catalog updates local, explicit, and review-format based.
  Candidate SHA-256 proves integrity but not authenticated origin, so require a
  trusted-source acknowledgement and add no remote feed, silent download, or
  automatic install. Resolve verified immutable Live selections from user data
  before the bundled fallback, keep PTS preview-only, serialize operations with
  a cross-process lock, and change the canonical selection only after staged
  verification and read-only first open. Treat receipt persistence as best
  effort after selection because a full disk cannot guarantee both writes;
  surface that failure without invalidating the safe selection.
- 2026-09-09: Keep catalog candidate generation maintainer-only and separate
  from active catalog selection. Require request and command network gates,
  immutable raw GitHub revisions, bounded streamed reads, exact SHA-256, and
  explicit stale-cache reporting. Publish only the catalog and canonical
  review reports, never source bundles, collector captures, or icon bytes. The
  pinned scheduled workflow has read-only repository permission and no install,
  promotion, release, or repository-write authority, with a 30 minute job
  timeout for unattended runs.
- 2026-09-09: Keep catalog icon references independent from user-local image
  bytes and use an immutable manifest as their explicit association authority.
  Resolve only selected paths beneath an explicit user-owned directory, reject
  traversal and link-like filesystem objects through stable no-follow handles,
  reject animated PNG, decode bounded static PNG and DDS input without encoder
  or native ISPC features, and publish deterministic RGBA PNG objects without
  replacement. Ship only the project placeholder; do not add
  network acquisition, archive extraction, installed-client discovery, cache
  activation, or third-party image bytes to S072.
- 2026-09-09: Amend the constitution to 2.1.0 so the approved user-initiated,
  read-only, local SavedVariables collector is a narrowly defined second addon
  surface, separate from PixelBeacon and all input automation. Preserve the
  prohibitions on memory, packet, upload, gameplay mutation, and multi-account
  control. Use a fixed Lua table envelope with sorted JSON-line records, 64 KiB
  chunks, per-chunk Adler-32, and desktop SHA-256; parse it without a Lua runtime
  and stage through the catalog model before any explicit SQLite build.
- 2026-09-09: Keep the catalog compiler as an explicit second binary in the
  existing Cargo package and use bundled SQLite for consistent Windows and Linux
  behavior. Model approved game concepts through constrained entities,
  attributes, relations, and aliases rather than speculative empty tables; add
  specialized tables only through forward migrations backed by source shapes.
  Treat the canonical semantic SHA-256 as cross-platform content authority and
  the SQLite file SHA-256 as exact artifact evidence. Package the minimal
  rights-compatible baseline in MSI, Debian, AppImage, and tarball layouts, with
  no third-party image bytes or user-collected prose.
- 2026-09-09: Keep raw encounter observations outside `catalog.sqlite`, order
  them by session sequence and monotonic duration, expose declared capture loss,
  and rebuild versioned metrics without rewriting raw data. Preserve unknown IDs
  for later catalog reconciliation, exclude bulk encounters from Pixel Bus, and
  keep observation independent of action automation. Treat the synthetic spike
  as determinism evidence only and require a separately tracked same-parse
  Combat Metrics comparison before making live parity or retention claims.
- 2026-09-09: Keep API 101050 live and API 101051 PTS as independent immutable
  source snapshots, forbid automatic promotion, and extend documentation policy
  so transient keys, unsupported exhaustive claims, unsafe collector input, and
  distributable game icon bytes fail review. Permit stable IDs, normalized
  numeric facts, virtual texture paths, and project-created placeholders while
  keeping localized collector records and image bytes local. Track live game
  experiments separately in issue #129 so missing field access cannot block the
  bounded compiler, collector, or placeholder architecture.

## [0.15.1] - 2026-09-09

### Highlights

- Automation remains fail closed through death, ghost or reincarnation,
  load-based respawn, and instant resurrection. Pre-death weave, Fishing, and
  Auto Potion work is discarded, and fresh game observations must arrive before
  generated input can resume.

### Changed

- S067 keeps every generated-input path closed through ghost, world-activation,
  and no-load death recovery, refreshes action-driving observations before
  reopening Life, cancels stale Fishing and weave work, and starts a complete
  new Auto Potion retry interval after coherent recovery (issue #109).
- S065 records released-package verification for the bundled v0.15.0
  documentation across Windows and Linux without changing application runtime
  behavior (issues #84 and #83).
- S066 clarifies that verification requiring downloadable release artifacts
  follows publication in a separate lifecycle without weakening any
  pre-publication gate (issue #104).
- S066 adds explicit Debian maintainer metadata and validates required control
  fields before a package can be uploaded or published (issue #105).

### Decisions

- 2026-09-09: Model resurrection as a death episode with typed recovery paths.
  Treat player-alive events as recovery evidence rather than authorization,
  require a later coherent baseline, republish current controller inputs before
  Alive, and preserve protocol compatibility by retaining B21 while assigning
  distinct fail-closed recovery values. Reset Auto Potion retry eligibility only
  for an observed death episode, not an ordinary signal or tolerance recovery.
- 2026-09-08: Amend the constitution to 2.0.1 and align pinned release guidance
  so mandatory automated and repository gates precede publication while
  artifact-dependent installed verification follows it in a separate issue.
  Add one reusable pinned Debian control validator, exercise it in Linux
  pull-request CI, and gate the tagged release package before upload.

## [0.15.0] - 2026-09-09

### Highlights

- Read a comprehensive searchable guide online or open the same documentation
  offline from Help > Documentation, with no separate manual or network
  dependency.
- Automation now stops cleanly when authorization closes, while PixelBeacon
  protects unmanaged add-on files and restores managed content after failed
  updates.
- Linux input handling now preserves physical keyboard capabilities, reports
  forwarding failures, and blocks generated input until valid menu evidence
  arrives.
- Fishing timing and Interact Key changes now apply immediately, as do Pixel Bus
  tolerance and sampling intervals, with clear guidance for Block Size changes.

### Added

- S057 establishes a branded mdBook documentation shell with local search,
  checked navigation and links, offline runtime assets, and a main-only GitHub
  Pages delivery path (issue #79).
- S058 adds a machine-checked migration ledger and explicit published, project,
  and archive documentation lifecycles (issue #80).
- S059 adds complete task-oriented user and developer documentation, backed by
  a source-and-test coverage manifest, terminology aliases, and policy checks
  for content dimensions and accessible visuals (issue #81).
- S063 bundles the complete searchable documentation site in production
  executables and adds Help > Documentation backed by a read-only, loopback-only
  service that is reused until application exit (issue #82).

### Changed

- S064 prepares the concise v0.15.0 release candidate from the complete S057
  through S063 record while leaving version rollover, publication, and installed
  package verification to separately authorized post-merge work (issue #102).
- S062 applies Fishing timing and Interact Key changes to the running controller,
  safely stops requested work across configuration changes, and live-updates
  Pixel Bus tolerance and cadence while preserving staged block geometry
  (issue #95).
- S061 advertises every supported Linux application control and physical
  keyboard key before interception, reports pass-through failures, starts menu
  evidence fail closed, and aligns latency and logging help with runtime behavior
  (issues #93 and #96).
- S060 makes input authorization revocable across queue and sequence boundaries,
  cancels suspended Fishing deadlines without replay, and distinguishes unmanaged
  PixelBeacon targets from an absent installation. Managed add-on updates commit
  the manifest last and restore prior embedded bytes after a failed commit
  (issues #92 and #94).
- S058 splits the former technical specification and root manual into canonical
  audience pages, archives all 27 completed build plans and the orphaned Ultimate
  article, moves current maintainer records under `docs/project`, and reduces
  the root README to a documentation gateway.
- S059 expands the canonical corpus with first-launch, troubleshooting, settings,
  status, state-machine, testing, packaging, release-flow, and coverage guidance.

### Dependencies

- Upgrade the direct `x11rb` dependency from 0.13.2 to 0.14.0 (PR #89).
- Upgrade the direct `thiserror` dependency from 1.0.69 to 2.0.18 (PR #90).

### Decisions

- 2026-09-07: Generate the canonical mdBook inside every release-profile Cargo
  build with exact mdbook 0.5.4 and mdbook-linkcheck2 0.13.0 prerequisites, then
  compile its sorted files directly into the executable. Debug and test profiles
  use a checked fixture. Serve the production corpus only through a bounded
  `127.0.0.1` GET and HEAD service with no filesystem or application-state access.
  Update the pinned CI and release workflows plus maintainer release guidance so
  Windows and Linux package builds fail rather than ship missing documentation.
  The Windows executable grew from 12,802,048 to 17,332,736 bytes, a 4,530,688
  byte (35.4 percent) increase for a 4,525,155 byte generated site.

- 2026-09-07: Apply scalar Fishing and Pixel Bus settings live, but keep PixelBeacon
  Block Size staged until ESO reload or relog and ESO Weave restart. Cancel a
  requested Fishing session without input when its configuration changes so an
  old deadline cannot emit a newly selected key.
- 2026-09-07: Derive Linux uinput application capabilities from the canonical
  key universe, union the selected physical keyboard's keys before grab, and
  forward only key events with explicit failure reporting. Initialize menu
  evidence closed for every generated-input controller because the prior open
  defaults contradicted the documented fail-closed safety boundary.
- 2026-09-07: Carry a monotonic authorization epoch from physical interception
  through weave execution. Closing any applicable gate invalidates queued and
  running work even if the gate reopens before the worker observes it, while a
  held generated input may still receive its matching release.
- 2026-09-07: Treat every existing PixelBeacon target without provable managed
  ownership as user-owned. Enforce that rule inside install, update, API refresh,
  block-size redeploy, and uninstall writers, and update managed content in place
  so stale UI state cannot authorize deletion or overwrite.
- 2026-09-07: Pin `typos-cli` 1.50.1 in documentation CI and keep its project
  dictionary narrow and reviewed. This adds deterministic spelling checks to the
  existing pinned mdBook toolchain without introducing a runtime site dependency.
- 2026-09-07: Replace the S058-preserved claim that suspension stops all
  synthesis with the source-backed limitation tracked by issue #92. Update the
  frozen preservation digest deliberately so completeness checks reject both
  accidental deletion and restoration of the disproven guarantee.

- 2026-09-07: Amend the constitution to 2.0.0, replacing the mandatory
  single-file architecture of record with issue-backed numbered slices,
  canonical shipped behavior and architecture under `docs/src`, and active
  sequencing under `docs/project/build-plans`. This is a MAJOR governance
  change because the former named authority is retired, while the full spec-kit
  sequence, blocking analyze gate, safety principles, CI parity, and pull-request
  workflow remain mandatory.
- 2026-09-07: Move pinned release guidance to
  `docs/project/releasing.md`, update its workflow, release configuration,
  Linux dependency script, contributor, and agent references atomically, and
  preserve plans 001 through 027 under `docs/archive/build-plans`. Preserve the
  orphaned Ultimate announcement under `docs/archive/website` while moving its
  durable explanation into the canonical site. These path and lifecycle changes
  separate active process from published and historical material without
  deleting unique evidence.
- 2026-09-07: Standardize the future public and bundled documentation source at
  `docs/src`, using mdBook 0.5.4 and mdbook-linkcheck2 0.13.0 with exact version
  pins. Add a pinned Pages workflow whose action dependencies use immutable
  commits, whose pull-request path remains read-only, and whose guarded deploy
  job alone receives Pages and OIDC writes. This avoids a temporary site under
  `website/` and preserves #80 as the sole owner of legacy corpus migration.

## [0.14.0] - 2026-09-07

### Highlights

- The dashboard now keeps Live HUD and System and State cards balanced as the
  window grows, stacks them when System and State is collapsed, aligns controls,
  uses clearer labels, separates resources from context, and gives status text
  room to stay readable.
- Live HUD now adds quarter landmarks to every resource meter and a purple
  Ultimate meter with exact charge, a cast-cost marker that follows the active
  weapon bar, and a stable green Ready signal that appears without shifting the
  interface.

### Added

- S055 adds exact Ultimate charge and front/back slotted costs through PixelBeacon
  protocol v5, then renders a purple fourth Live HUD meter with shared quarter
  landmarks, an active-bar cast threshold, and a fixed green Ready state (#71).

### Changed

- S056 prepares the concise v0.14.0 release candidate from the complete S054 and
  S055 record while leaving version rollover, publication, and live Ultimate
  verification to their post-merge stages (issue #85).
- S054 keeps expanded Live HUD and System and State cards equal in width and
  height, splits wide layouts evenly, and forces top-down order whenever System
  and State is collapsed. System controls now share one trailing column with
  equal horizontal lifecycle buttons, Live HUD values use available width before
  truncating, and field labels use concise title case (issues #72, #73, #74, #75).

### Decisions

- 2026-09-07: Advance PixelBeacon to addon version 20 and protocol version 5 with
  four exact 9-bit values in B25 through B28. The ninth bit uses a field-specific
  marker variant while blue retains the complement checksum. This replaces the
  issue's three rounded percentages because rounding cannot support exact numbers
  or exact readiness, and it keeps the 32-cell overlay on one maximum-size row.
- 2026-09-07: Keep Ultimate structurally separate from the three auto-potion
  resources. Select front or back cost from the typed active bar, hide the marker
  for unknown or special hotbars, and reserve Ready geometry in every state.

- 2026-09-07: Treat disclosure state as a responsive-layout input while retaining
  the 880-point breakpoint for expanded cards. Use Live HUD as the shared expanded
  height authority, a fixed interaction column sized for two lifecycle buttons,
  and one count-independent resource-group boundary. Ultimate telemetry remains
  separate under #71.

## [0.13.0] - 2026-09-06

### Highlights

- Adds truthful life and world-state telemetry, including Alive, Dead,
  Reincarnating, Transitioning, and Active, and blocks generated input whenever
  safety is uncertain.
- Detects roll dodge to suppress generated weaving, and pending travel to
  suppress weaving, fishing, and auto-potion, without swallowing physical input
  or replaying blocked work.
- Detects bounded keyboard-mode on-foot sprinting and defers auto-potion until
  sprint ends; unsupported movement modes remain explicitly unavailable.
- Renames and collapses the System and State panel so expanding safety telemetry
  remains organized, accessible, and compact.

### Added

- S052 completes the reserved B9 sprint axis with a bounded keyboard-mode,
  on-foot detector. Explicit sprint state is debounced, lifecycle scoped, and
  watchdog bounded; mounted sprint and gamepad mode remain honestly unsupported.
  Auto-potion now reports `Blocked: sprinting`, emits no rejected attempt while
  sprinting, and re-evaluates current eligibility after sprint ends without a
  queued replay (issues #17 and #61).
- S051 adds bounded travel detection and a truthful Travel field. Recall cooldown
  edges and ESO jump events publish Pending before loading, with movement,
  failure, lifecycle, and watchdog recovery. World and travel evidence now form
  one fail-safe gate across weaving, fishing, and auto-potion, while physical
  input passes through and suppressed work is never replayed (issue #59).
- S050 adds authoritative roll-dodge detection to PixelBeacon and Live HUD. The
  generated-weave path now fails closed while a dodge is active or unavailable,
  passes the player's physical skill input through, cancels remaining mid-sequence
  synthesis safely, and never replays blocked work. Lifecycle-invalidated state
  ignores late combat events, and interception sampling is capped at 375 ms so the
  bounded Active signal cannot disappear between supported reads (issues #57 and #60).
- S049 adds a PixelBeacon world-state signal and System and State field that
  distinguish Unknown, Transitioning, and Active. Active is published only after
  every player-derived payload has been freshly re-baselined for the current
  world (issue #56).
- S048 adds an authoritative PixelBeacon player life-state signal and displays
  Alive, Dead, Reincarnating, or unavailable evidence in Live HUD. Only Alive
  permits weave, fishing, or auto-potion synthesis, and recovery never replays
  work that became due while blocked (issues #55 and #58).

### Changed

- S053 prepares the concise v0.13.0 release candidate from the complete S048
  through S052 record while leaving version rollover, publication, and live
  verification to their post-merge stages (issue #68).
- S048 renames System and automation to System and State and turns the complete
  panel into a keyboard-accessible, default-open disclosure whose preference is
  saved and whose collapsed layout reclaims its height (issues #53 and #54).

### Decisions

- 2026-09-05: Advance PixelBeacon to addon version 19 while retaining protocol
  version 4 and its 25-block geometry. B9 code `0xA0` now means bounded on-foot
  keyboard sprint; mounted code `0xE0` remains reserved and decodes Unknown.
- 2026-09-05: Infer sprint only while movement is requested and every active-bar
  slot reports a non-cost failure, with hard exclusions for gamepad, mounts,
  swimming, falling, death, roll dodge, and inactive worlds. Entry and ambiguous
  exit use 200 ms debounce and stale positive state has a 1500 ms watchdog.
- 2026-09-05: Block auto-potion only on explicit Sprinting. Unknown movement is
  non-blocking because valid unsupported modes would otherwise disable the
  feature indefinitely; all stronger lifecycle and context gates retain priority.
- 2026-09-05: Advance PixelBeacon to addon version 18 and protocol version 4.
  B24 publishes Unknown, Inactive, or Pending travel state. A recall-cooldown
  increase of at least 500 ms detects paid recall, jump preparation covers other
  travel, resumed movement after 250 ms detects recall cancellation, and a 15
  second watchdog bounds missing completion or failure events.
- 2026-09-05: Permit synthesized input only while world state is Active and
  travel state is Inactive. Gate-closing evidence reaches the hook before locks,
  recovery updates controllers before reopening interception, held synthesized
  input is released, and blocked work is discarded instead of replayed.
- 2026-09-05: Decode the player's dodge-roll combat event for ability 28549 as a
  dedicated B23 state and advance the negotiated header to protocol version 3.
  A fixed 1500 ms watchdog clears the known gained-without-faded rejection path;
  lifecycle loss and invalid evidence remain Unknown.
- 2026-09-05: Gate generated weaves at physical interception, queued execution,
  and the real synthesis sink. Active and Unknown roll state pass physical input
  through, stop remaining generated input, release held buttons, and drop rather
  than defer work. Unsafe transitions close before controller locks; recovery
  opens only after worker state is synchronized so its first key is not swallowed.
  In-place resurrection restores Inactive, and no-output cancellations consume no
  global cooldown.
- 2026-09-05: Model world transition as a dedicated B22 observable rather than
  overloading heartbeat or life state. Player deactivation owns Transitioning,
  and player activation owns Active only after one complete named baseline.
- 2026-09-05: Advance the negotiated header to protocol version 2 for B22 while
  retaining version 1 geometry at its 22-cell extent. World state is sampled only
  from version 2, preventing ordinary pixels beyond older overlays from decoding.
- 2026-09-05: Treat every player life state except a freshly decoded Alive as a
  hard input gate, enforced independently at physical interception, queued weave
  execution, fishing timers, and auto-potion evaluation. Blocked work is dropped
  instead of retained for replay.

## [0.12.0] - 2026-09-05

### Highlights

- Detects Store, Steam, Epic, and Proton installations and truthfully tracks
  inactive, launcher-open, active, focus, and telemetry states.
- Rebuilds quickslot detection and auto-potion around explicit item readiness,
  cooldown, safety gates, and visible blockers.
- Stops PixelBeacon from wrapping early by negotiating and validating the live
  game client's actual pixel capacity.
- Replaces the flat status list with a responsive Live HUD, accessible resource
  meters, and a separate system and automation dashboard.
- Strengthens CI, dependency maintenance, issue closure, project tracking, and
  technical documentation across the repository.

### Added

- S047 generates compact GitHub release notes from an explicit changelog
  Highlights section, enforces a six-item and 120-word budget, links the complete
  tag-specific changelog, and tests the contract in pull-request and release CI
  (issue #51).

- S046 replaces the flat pre-Skills metric list with a responsive dashboard.
  Live HUD groups the three resource meters with game context, combat, movement,
  weapon, and quickslot observations. System and automation separately groups
  game, application, PixelBeacon installation and signal, fishing, and
  auto-potion readiness (issues #28 and #29).

- S045 adds a three-cell, versioned PixelBeacon layout header carrying the
  addon's authoritative 16-bit column capacity. The reader validates magic,
  version, byte markers, checksums, numeric bounds, and measured surface fit
  before locating any of the 21 payload signals. Legacy version-13 layouts remain
  readable only after a positive heartbeat match (issues #42 and #43).

- S044 adds a tested issue-link policy for pull requests targeting `main`,
  atomic issue and release-verification guidance, and a public ESO Weave Delivery
  Project containing every repository issue. Its table is grouped by milestone,
  its board is grouped by delivery Stage, and known spec-kit slice identifiers
  preserve the implementation trail (issues #45, #46, and #47).

- S043 restores production auto-potion triggering through the explicit S042
  quickslot contract. The controller now reports Off, dormant, blocked, Ready,
  and bounded Triggered states, identifies the current blocker in the main view,
  records the triggering resource, and preserves the session-only request across
  game, focus, and beacon lifecycle changes (issue #25).

- S042 reconstructs selected-quickslot observation around an explicit B20
  classification. Empty, non-potion wheel kinds, depleted or blocked potions,
  usable potions, legacy addons, corrupt samples, and unavailable game facts are
  distinct. Cooldown and optional numeric identity are attached facts and can no
  longer imply potion presence. PixelBeacon 13 adds `/pbquickslot` one-shot and
  change-only field receipts plus the game's slot-state, cooldown, inventory,
  selection, and activation convergence events (issue #24).

- Pull-request CI now runs the pinned local merge gate on Windows and Linux,
  with dependency-diff review on proposed changes. CodeQL analyzes Rust changes
  and runs weekly, while Dependabot groups routine Cargo and GitHub Actions
  updates into low-noise maintenance proposals.

- Contributor and pull-request guidance now records the spec-kit, validation,
  safety, review, and post-merge housekeeping expectations. Public issue forms
  direct security reports to GitHub's private advisory flow. Bug and feature
  forms use current durable prompts and area choices, and dedicated task and epic
  forms preserve the project's label, dependency, milestone, and completion-gate
  conventions.

- Game installation and runtime observations now distinguish ESO Store, Steam,
  Epic Games, and Steam Proton evidence from the independent Inactive, Launcher
  open, Active, and Unknown process lifecycle. Active game detection outranks the
  launcher, so closing the launcher during play does not break tracking (issues
  #22 and #23). Linux discovery inspects every native and sandboxed Steam root.

- Game Context replaces Game Menu and combines runtime, operating-system focus,
  PixelBeacon freshness, and a valid observed surface. Gameplay is shown only
  when all required evidence is authoritative. Game exit clears live metrics,
  pauses requested fishing, and blocks every input path until the client returns
  focused. Requested fishing and auto-potion choices resume without retaining a
  stale menu gate. Runtime probes remain bounded to one second regardless of
  reader settings, and a restarted game receives a freshly resolved sampler.

### Changed

- Health, Stamina, and Magicka now use accessible, unanimated percentage meters
  whose observed, low, dormant, and unavailable states remain distinct without
  relying on color. The dashboard uses two columns at 880 or more logical points
  and stacks Live HUD first below that breakpoint while leaving Skills intact.

- PixelBeacon now uses the complete physical width of the live game client and
  keeps all current header and payload cells on one row at every supported width
  and block size. It reflows on resize and periodic scale checks. Screen capture
  follows the validated occupied extent, and Settings reports the actual live,
  legacy, waiting, or unavailable layout instead of a fixed estimate.

- Auto-potion now requires positive game, focus, beacon, suspension, context,
  resource, explicit usable-potion, cooldown, and retry evidence before submitting
  one complete quickslot down/up attempt. Signal loss blocks the feature without
  clearing the user's request. This intentionally corrects S039, which treated a
  temporary beacon outage as a settings change. Missing or corrupt surface
  evidence now keeps the shared synthesis gate closed, and applied auto-potion
  settings update the live controller without a restart.

- The main quickslot readout now shows classification, potion availability, and
  cooldown instead of an ambiguous cooldown plus raw item number.

- Routine dependency maintenance updates serde, serde_json, time, dirs,
  windows-sys, ureq, eframe, and the matching egui test harness. The ureq 3
  migration preserves the five-second whole-request timeout, and the eframe
  migration keeps production and rendered-frame test types on the same egui
  release (Dependabot PRs #32 through #36).

- The master specification is refreshed to describe the shipping system and
  rewritten for how it reads (issue #15). Nine slices of behavior are now in the
  architecture of record: the menu gate, the combat, movement, resource, cooldown,
  and quickslot block families, the two-row grid, out-of-band display detection,
  and auto-potion. The document is renamed to `docs/ESO-Weave-Specification.md`
  and every reference in the repository is updated. No application behavior
  changes; `src/`, `addon/`, and `tests/` are untouched.

- The README is restructured for a reader rather than for the order the features
  were built. It opens with what the application is, the three capabilities, and
  a hotkey table; weaving moves ahead of fishing, being the headline capability
  and previously the shortest section behind the longest; and the PixelBeacon
  overlay becomes its own section, because fishing, auto-potion, weapon-bar
  detection, and latency adaptation all depend on it and it was documented only
  under fishing. Corrects a stale claim that multi-bar weaving was unfinished and
  undocumented: per-bar timing profiles ship and apply on bar swap.

### Decisions

- 2026-09-04: Keep `CHANGELOG.md` as the complete release record while using a
  bounded Highlights subsection as the only prose embedded in GitHub releases.
  Select highlights explicitly rather than heuristically, cap them at six
  top-level bullets and 120 words, and link the full changelog at the immutable
  release tag so downloadable assets remain easy to reach.

- 2026-09-04: Use one 880-point responsive breakpoint and keep expanding
  dashboard containers out of intrinsic minimum-width measurement. Permit the
  intrinsic height to switch between the documented wide and narrow layouts.
- 2026-09-04: Treat resource values as observed, low, dormant, or unavailable;
  derive Low only from an enabled configured auto-potion watch; and expose a
  numeric accessibility value only for observed telemetry.
- 2026-09-04: Keep PixelBeacon installation and live signal as independent
  operational facts, and expose only the applicable Install or Update action as
  primary while preserving guarded Uninstall.

- 2026-09-04: Supersede slice 035's fixed shipping column count without
  reintroducing its rejected dual-derivation failure. PixelBeacon alone derives
  live physical capacity and publishes it through three invariant cells; the
  reader validates and consumes that value without computing a competing count.
  Give protocol versions tolerance-safe spaced wire codes, fail closed after
  recognized corruption, and keep 16 columns only as heartbeat-gated legacy
  compatibility.

- 2026-09-03: Treat one actionable issue as one independently closeable outcome
  and lifecycle. Separate merged implementation from later release or field
  verification, require one complete GitHub closing reference per issue, and
  reserve `skip: issue-link` for visible maintainer-approved exceptions. The new
  workflow remains read-only, dependency-free, and based on `pull_request`, not
  `pull_request_target`. It tests proposed policy changes in an isolated job and
  enforces the policy copy from the trusted base commit in a separate job after
  its one-time bootstrap.

- 2026-09-03: Keep the GitHub Project minimal. Add only Stage and Slice, reuse
  native issue labels and milestones for all other planning dimensions, and
  leave GitHub's undeletable default Status field unused. Historical metadata is
  corrected only from merge, tag, release, issue-state, or field evidence; this
  audit removed one stale verification label from closed issue #22 and changed
  no milestones.

- 2026-09-03: Separate requested auto-potion enablement from effective runtime
  state. Temporary game, focus, beacon, suspension, and context conditions block
  input but do not rewrite user intent. Keep enablement session-only and default
  it Off, reuse S041 and S042 as authoritative facts, and emit normal diagnostics
  only on categorical state changes. The post-release real-client matrix remains
  required before issue #25 closes.

- 2026-09-03: Remove `GetItemLinkOnUseAbilityInfo` as a quickslot acceptance
  predicate. ESO's action-button source bases slot truth on action type, bound ID,
  count, usability failures, and cooldown; on-use metadata remains diagnostic
  context only. Double-read the selected binding and fail closed when its facts
  change during collection, without assuming the documented action ID equals an
  item-link ID. Reject a B20 sample when a widened user tolerance matches multiple
  state codes. One dedicated B20 discriminant is the smallest protocol change that
  keeps classification independent from cooldown and identity.

- 2026-09-03: Adopt the sibling-project pull-request baseline without copying
  their product-specific matrices. ESO Weave runs only its canonical Rust gate
  on its supported Windows and Linux hosts, adds one dependency-review job and
  one Rust CodeQL job, and leaves release publication tag-only. The release
  workflow now grants write access only to its publication job, serializes runs,
  and uses the current official artifact and checkout action majors. This keeps
  the administration proportional while making CI a real merge gate.
- 2026-09-03: Amend the project constitution and autopilot protocol to match the
  established short-lived branch, pull-request, automated review, human merge,
  and post-merge housekeeping flow. Direct main pushes remain exceptional and
  require explicit administration or release authorization.

- 2026-09-03: Installation provider comes from platform-owned evidence plus
  validated game artifacts, never from an assumed default path. A strong Steam
  or Epic claim wins over the generic ESO uninstall entry for the same normalized
  root; different roots and conflicting strong providers are reported as
  ambiguous rather than selected by enumeration order.
- 2026-09-03: A valid no-menu surface and an unavailable menu sample are separate
  states. Conflating them made a missing addon or inactive game appear as
  Gameplay. Only Active, Focused, Fresh, and observed no-menu can now produce that
  label.
- 2026-09-03: Runtime and focus are safety gates independent of PixelBeacon.
  Basic weaving remains usable without the optional addon, while an inactive or
  unknown or unfocused game process cannot receive synthesized input. Runtime
  inactivity and focus loss preserve requested fishing and auto-potion toggles;
  the older signal-loss behavior still switches those features off.

- 2026-07-28: The specification's filename no longer carries its version. A
  version in a filename forces every revision to choose between churning every
  reference and letting the name lie, and this document chose the latter for nine
  slices while 47 references pointed at `v0.2.0`. The version lives in the header
  block, so a future revision edits one line.
- 2026-07-28: The document version is independent of the application version, and
  the header says so. Tying them is what made the drift look worse than it was: a
  0.2.0 document beside a 0.8.1 application read as seven versions behind when the
  document had simply never been renumbered. The document is 1.0.0 because it now
  describes the whole shipping system.
- 2026-07-28: The diagram count drops from ten to four, and no two are adjacent.
  The previous document put three in close succession across the architecture,
  concurrency, and interception sections, which made all three hard to read as a
  group. A diagram survives only where the subject is genuinely a graph: the
  component architecture, the interception decision, the fishing state machine,
  and the pixel-bus data flow. The six that were cut were linear sequences drawn
  as pictures, and each is now the table or ordered list it always was.
- 2026-07-28: The open-items section and the owed-validation appendix are removed.
  Both enumerated what is absent or owed, which is the opposite of a declarative
  statement of what the system is; outstanding work lives on the issue tracker.
  For the same reason, the prose no longer narrates which slice changed what. The
  reasoning behind a design is architecture and stays; the account of when it
  arrived is what version control and this changelog are for.

## [0.11.0] - 2026-07-28

### Added

- Auto-potion: the application drinks the quickslotted potion when a watched
  resource runs low. Off by default, off after every restart, and off for every
  resource until the operator enables it. Toggled with `F3` or the Auto-potion
  switch in the Status region, and configured with a per-resource enable and
  threshold, the quickslot key, and a minimum retry interval (issue #20).

  **This is the first feature in the project that acts on a beacon-derived
  value**, and it acts by synthesizing a keypress, which puts it on a
  constitution NON-NEGOTIABLE surface. Every prior signal was deliberately inert,
  with a test asserting the engine behaved identically for every value it could
  take. The controller uses the established synthesis backend and recursion
  marking, receives focus as an explicit fail-closed gate because autonomous
  input bypasses interception, and ticks on the existing worker loop with no new
  thread and no new timer.

  It fires only when all of these hold: auto-potion is on, at least one enabled
  resource is readable and at or below its own threshold, the active quickslot
  holds a usable potion, the quickslot cooldown is zero, the retry interval has
  elapsed, the application is not suspended, and no game menu or text field is
  open. The resource condition is an OR and is not configurable: waiting for all
  three to be low would fire only when a potion no longer helps.

### Decisions

- 2026-07-27: An unreadable value is never a permissive one. An unknown resource
  is not low, an unknown quickslot is not a potion, and an unknown cooldown is
  not zero. The failure directions are not symmetric, and that is what settles
  it: treating unknown as permissive fires a potion on every beacon hiccup, addon
  reload, and loading screen, each a wasted potion and an unexplained keypress,
  while treating it as blocking means the feature quietly does nothing during an
  outage and the operator drinks a potion themselves as they did before. The rule
  is stated three times (a clarification, FR-004, SC-003) because it is the
  decision most likely to be reversed later as a tidy-up.
- 2026-07-27: The minimum retry interval is kept alongside the quickslot
  cooldown rather than folded into it. They cover different windows: the cooldown
  is read from the screen and does not update until at least one sampling
  interval after the key is pressed, and in that window the rule still evaluates
  to "low, potion present, cooldown zero" on every sample. Without the interval
  the controller empties a stack of potions in about a second.
- 2026-07-27: The trigger rule is a pure function returning a typed reason for
  declining, not a boolean on a stateful object. SC-002 requires each of the
  blocking conditions to be tested in isolation with every other condition
  satisfied, and only a typed reason lets a test assert *which* condition
  blocked. This earned itself immediately: the first draft kept the menu gate and
  the suspend flag both on the controller and in the inputs struct, and the
  controller read the caller's copy, so a gated controller would still fire. Both
  gate tests failed and named the condition that had not blocked. The fix was to
  split the input types so the controller owns the gates and the broken state
  cannot be constructed, rather than to make the read pick the right copy.
- 2026-07-27: Auto-potion does not survive a restart, deliberately inconsistent
  with suspend and fishing, which are both restored. A restored fishing session
  does nothing until the operator stands at a fishing hole; a restored
  auto-potion waits silently to press a key days later, in a fight the operator
  does not associate with this application. "Defaults to off" is read as "starts
  off", which costs one keypress per session to undo.
- 2026-07-27: The settings modal's maximum height rose from 880 to 1120 points.
  The auto-potion group added five settings and the new toggle added a keybinding
  row, taking the settings body past the FR-017 bound that at least half of it is
  visible at the modal maximum. Slice 030 recorded that margin as thin and that
  any added settings row would require raising the maximum; this is that. The
  modal is still capped at 92 percent of the window, so a small display is
  unaffected.

## [0.10.0] - 2026-07-27

### Added

- The application shows what is in the active quickslot and whether it is ready:
  the remaining quickslot cooldown and the slotted item's identity, published by
  PixelBeacon as four new blocks (B16 to B19) and shown as two new rows in the
  Status region. Nothing acts on the values; they are observables, like combat
  state. Addon version advances to 12 (issue #19).

  **This takes the beacon grid onto a second row for the first time.** The block
  count goes from sixteen to twenty against a fixed column count of sixteen, so
  the overlay in the corner of the game client is now two squares tall (256 by 32
  physical pixels at the default size) where it was one. No existing block moved.
  The application now reports the overlay's footprint beside the Block size
  setting and in its log, and the README documents it.

  The reason to add this signal rather than another is that the feature which
  follows it, drinking a potion automatically when a resource runs low, cannot
  safely fire anything without all three facts: that the quickslot holds a potion,
  that it is off cooldown, and which item it is. That consumer is a separate slice
  because it synthesizes a keypress and therefore lands on a constitution
  NON-NEGOTIABLE surface; publishing the observable first means that when a potion
  fires at the wrong moment, the reading underneath it is already known good.

- The application shows how long each skill slot has left before it can be used
  again, published by PixelBeacon as six new blocks (B10 to B15) covering the five
  skills and the ultimate. The Skills grid gains a Cooldown column. Nothing acts
  on the values; they are observables, like combat state. Addon version advances
  to 11 (issue #18).

  The reason to add this signal rather than another is that the weave engine
  currently guesses at exactly this information: the global cooldown is a fixed
  setting and the per-weapon heavy-attack delays are, by the admission of the
  comment beside them, community estimates never validated in game. The game knows
  the real answer per slot and had never been asked.

- The application shows whether the player is mounted, published by PixelBeacon
  as a tenth block (B9). Nothing acts on the value; it is an observable, like
  combat state. Addon version advances to 10 (issue #11).

### Decisions

- 2026-07-27: The quickslot cooldown is read with
  `GetSlotCooldownInfo(GetCurrentQuickslot(), HOTBAR_CATEGORY_QUICKSLOT_WHEEL)`,
  not the `remainingCooldown` return of `GetItemLinkOnUseAbilityInfo` that issue
  #19 proposed. Three reasons, in order of weight: the slot rather than the item
  link is authoritative on whether the thing can be used right now, because
  potions share a cooldown; it is the same call the skill cooldown blocks already
  make, so the quantization contract is shared by construction rather than
  reimplemented beside itself; and the signature turned out to take an explicit
  nilable hotbar category, which is the doubt that sent the issue to the item link
  in the first place. `GetItemLinkOnUseAbilityInfo` is still used, for its
  `hasAbility` return only.
- 2026-07-27: The quickslot publishes the item's identity, not what the potion
  restores. The restore types are not available as structured data: they appear
  only inside a localized human-readable ability description that the game's own
  interface consumes as tooltip text. Parsing it would be a locale-dependent
  heuristic baked into a colour contract shared byte for byte between two
  codebases, which is the same class of construct the sprint verification rejected
  in slice 036. The identity is machine-readable, gives the consumer swap
  detection, and leaves restore awareness addable later in the companion without
  touching the bus contract.
- 2026-07-27: The decoded quickslot carries a cooldown and an optional identity,
  and answers "is there a potion" as the cooldown not being unknown, rather than
  storing that as a third field the way issue #19 proposed. The three-field shape
  is equivalent but admits states that cannot exist, such as a flag claiming a
  potion while the cooldown says unknown. Making those unrepresentable matters
  more here than elsewhere, because the next slice acts on this value by
  synthesizing a keypress.
- 2026-07-27: "Empty quickslot", "not a potion", "no readable cooldown", and
  "unreadable block" are one outcome, not four. The reserved payload and an absent
  block are indistinguishable by construction, so naming them apart would invent a
  distinction the transport cannot carry and tempt the consumer to branch on it.
  This follows the skill cooldown blocks, which settled the same question one
  slice earlier.
- 2026-07-27: The compile-time assertion that the block count does not exceed the
  column count, which slice 037 deliberately left at its limit to fail here, is
  **replaced** rather than relaxed. It did exactly its job: the build stopped at
  the edit that raised the count. Three assertions succeed it, stating that the
  grid is exactly two rows, that the first row is full, and that the last row is
  partial, so the slice that adds a twenty-first block is told just as clearly.
  `grid_rows` and `grid_position` became `const fn` so the assertion calls the
  real function instead of open-coding its arithmetic. Separately, the bound
  `COLUMNS >= NUM_BLOCKS` in the column-count test was restated as
  `COLUMNS >= BLOCKS_AT_WRAP`: its stated justification was always about the block
  count at the moment the wrap shipped, and it was written in terms of the current
  count only because the two were the same number at the time.
- 2026-07-27: The doubled overlay is reported, not managed. The anchor is not
  moved and the square size is not adjusted automatically; both would change
  shared geometry on one side of a byte-for-byte contract, and an origin
  disagreement is exactly the failure neither side can detect. What the
  application owes instead is that the footprint is knowable: a derived caption
  beside the Block size setting, which is where an operator stands when they want
  the overlay smaller, and a debug log line at sampler start, which is the record
  that explains a field report afterwards.
- 2026-07-27: A latent defect in the live-log boundary was found and fixed while
  landing this slice. The no-overlap bound constrained the log panel's *inner*
  height while the boundary is about the space the panel occupies, so the panel's
  frame overhead (two 8-point margins plus the separator stroke) was never
  budgeted. It has been wrong since slice 030 and was unreachable until now: the
  bound only binds when the content comes within that overhead of filling the
  window, and until two status rows were added the content never did. The fix
  derives the overhead from the margin constant and the style rather than a
  literal.
- 2026-07-27: The cooldown blocks cover six slots, not the seven the application
  displays. Synergy gets no block. This was settled by checking the game's own
  action bar, which iterates its slots from the first normal slot index through
  the ultimate slot index; Synergy is outside that range because it is a
  contextual prompt rather than an action slot, so there is no cooldown to read in
  any state. A seventh permanently-unavailable block would have cost a square, a
  marker, a permanently muted interface cell, and would have pushed the grid onto
  a second row to carry nothing. The Synergy row simply shows a dash.
- 2026-07-27: The six cooldown markers are `0x0B`, `0x21`, `0x4E`, `0x92`, `0xC6`,
  and `0xE8`, the midpoints of the six widest gaps left in the block-centre green
  registry. This puts the minimum separation across the whole registry at 11,
  five and a half times the default tolerance, which is tighter than the 22 a
  single added marker achieved and is the honest price of adding six at once: with
  seventeen values in a 256-wide channel and the incumbents fixed, 11 is the best
  achievable minimum. Six distinct markers rather than one shared marker, because
  six adjacent blocks carrying the same kind of value are exactly where an
  off-by-one geometry error would otherwise decode a neighbour's cooldown as this
  slot's, silently and plausibly.
- 2026-07-27: The block count now equals the column count exactly: the grid fills
  one row completely and the next block added anywhere wraps onto a second row.
  The compile-time assertion that the count does not exceed the column count is
  deliberately left in force rather than relaxed. It now sits at its limit with no
  margin, which is precisely when it becomes valuable, and the slice that adds the
  seventeenth block is the one that should be told.
- 2026-07-27: Issue #11 asked for one block covering mounted and sprinting, and
  made verifying the sprint observable a blocking entry condition. The
  verification is done and conclusive: the game exposes no sprint state to an
  addon. `IsUnitSprinting`, `IsPlayerSprinting`, and `EVENT_SPRINT_STATE_CHANGED`
  return zero hits against both the indexed API database and the live
  `esoui/esoui` source, and the only four `Sprint` references in that source are
  the `SPECIAL_MOVE_SPRINT` keybind actions (which call into the engine and
  expose no state), the `IN_WORLD_UI_SETTING_TOGGLE_SPRINT` preference, and a
  `sprintf`. The same evidence shows sprint is toggled on gamepad but held on
  keyboard, with a preference letting keyboard users opt into toggle, so any
  heuristic reconstruction would have to model three input semantics. The slice
  therefore ships the mounted axis alone, which issue #11 names as the sanctioned
  fallback, and sprint becomes a follow-up. This is the entry condition that
  unblocked build plan 010's last slice.
- 2026-07-27: The movement marker is `0x43`. It is the midpoint of the widest gap
  left in the block-center green registry (`0x2D` to `0x5A`), 22 from its nearest
  neighbour, eleven times the default tolerance. `0xE8` tied on separation and
  lost the tiebreak because unrelated screen content clusters at the channel
  extremes and `0xE8` sits 23 from `0xFF`. The nibble-swap convention
  (`0xA5`/`0x5A`, `0x2D`/`0xD2`) is not continued: it was a mnemonic, the
  resource markers already abandoned it, and `0x34` would sit 7 from `0x2D`.
- 2026-07-27: The movement code is two bits (bit 0 mounted, bit 1 sprint) with
  four evenly spaced reds, of which `0xA0` and `0xE0` are reserved for the
  deferred sprint axis and never emitted. Reserving them costs nothing now and
  means a future sprint feature adds its axis without a second block, a second
  marker, or recolouring either live value. They are defined and rejection-tested
  on the companion side only: a constant the addon never emits would have no
  counterpart for the cross-language agreement check, and exempting it would
  weaken the mechanism that makes that check trustworthy. Later slices adding a
  block inherit both the reservation pattern and the naming rule that a signal is
  named for the concept it will grow into, not the axis that ships first.

## [0.9.0] - 2026-07-27

### Added

- The beacon blocks now wrap into a grid instead of extending one ever-widening
  row, so the number of signals PixelBeacon can publish is no longer bounded by
  the width of the screen. At the current nine blocks the grid is exactly the row
  it replaces, block for block and pixel for pixel, which is asserted by test:
  this is a change to the contract and not to what anything draws or reads. The
  application also warns if a block size and block count combination would put
  part of the grid outside the game's client area, because a block drawn past the
  edge reads as absent and looks exactly like a missing addon. Addon version
  advances to 9 (issue #16).

- The application now knows how big the game's render surface is, which physical
  display it is on, how that display is scaled, and where the surface sits on it,
  resolved from the operating system without reading a single pixel of the beacon
  and kept current as the window is moved, resized, or switched between windowed
  and fullscreen. The game's stored video settings are parsed as a cross-check and
  as a pre-launch fallback, and can never override a live reading. Nothing acts on
  the result yet: it is the out-of-band input the future grid-wrap layout needs,
  because the bus cannot be used to locate the bus. No addon change and no
  manifest version change (issue #3).

- The application shows the player's Health, Stamina, and Magicka as percentages
  of their current maximums, published by PixelBeacon as three new blocks (B6 to
  B8). Nothing acts on the values; they are an observable, like combat state.
  Addon version advances to 8 (issue #2).

- The application stops interfering while a native game menu or text field is
  open. PixelBeacon publishes which UI surface is active as a sixth block (B5),
  and while any is up the application suspends key interception and starts no new
  weave or fishing interact, so typing in chat, composing a mail, renaming an item,
  or searching the guild store is no longer disturbed. The application's own
  suspend and fishing hotkeys keep working, exactly as they do while manually
  suspended. Addon version advances to 7 (issue #10).
- The strip is now sampled at the fast cadence whenever the application can
  intercept, not only during a fishing session, because a gate that engages a
  second late does not solve the problem it exists for. A suspended application
  still samples slowly.

- The PixelBeacon addon publishes the player's combat state as a fifth beacon
  block (B4), and the companion decodes it and shows it beside the weapon-bar
  readout. Driven by `EVENT_PLAYER_COMBAT_STATE` with a re-baseline from
  `IsUnitInCombat("player")` after each loading screen, so it is instant on a
  transition and correct after a zone. Nothing in the application acts on the
  value; it is an observable only. Addon version advances to 6 (issue #9).
- The block count is now stated once on each side of the pixel-bus contract, with
  `tests/beacon.rs` parsing the addon source embedded in the binary to assert the
  two sides agree on the strip length and on every combat color. The "shared byte
  for byte" discipline the weapon-class codes have always claimed is now enforced
  by the suite rather than by review.
- A block-center color registry (`pixelbus::BLOCK_CENTER_GREENS`) with a test
  asserting every marker is separated from every other by more than the default
  match tolerance, so a future block cannot introduce a colliding marker without
  the build failing and naming the collision.

### Decisions

- 2026-07-27: The beacon grid's column count is a fixed constant (16) stated once
  on each side of the contract and asserted equal by the build, not a value each
  side derives from the live client width. This reverses the premise of issue #3,
  which justified out-of-band display detection partly as the input to the wrap,
  and it demotes that descriptor to a fit check. The argument is about failure
  modes rather than difficulty: a derived count requires the addon (from its
  interface root, scaled) and the application (from the window's client
  rectangle) to produce the identical integer from independent measurements, and
  a disagreement of one does not degrade. It shifts every block from the second
  row onward, so the application reads real blocks that pass their marker and
  checksum checks and reports each signal as another signal's value, with the
  error sitting underneath the validation built to catch precisely that.
  Rounding, UI-scale handling, overscan, and a mid-session resolution change are
  four independent ways to cause it, none of which announce themselves. 16 was
  chosen because it is at least the block count, so no block moved when the grid
  landed, and one row at the maximum block size is 512 pixels, half the narrowest
  supported client width. Capture cost played no part: the captured area depends
  on the block count and block size, not on how the blocks are arranged.
- 2026-07-27: The game's stored window-mode value is reported exactly as read and
  is never mapped to a named window mode. Issue #3 records that the integer's
  meaning is unconfirmed and asks that it be verified before shipping; instead the
  design's dependence on it was removed, because the mapping is needed for exactly
  one decision (which of two stored resolution pairs is live) and the operating
  system answers that decision authoritatively whenever a window exists. Guessing
  would produce a confident wrong answer on precisely the installs where the two
  pairs differ, and on the one install measured they differ by a lot. The
  consequence is that a configured descriptor is produced only when both stored
  pairs are identical, which is the sole case where the mapping is irrelevant.
  When both a measurement and a stored reading are available, the pair the
  measurement matched is logged alongside the raw mode value, so the evidence the
  issue asked someone to gather by toggling modes and diffing the file now
  accumulates from ordinary use. Nothing acts on that inference.
- 2026-07-27: Display detection extends the existing `SurfaceSampler` seam with a
  defaulted `display()` method rather than introducing a second trait. The
  boundary is the same one that trait already draws (here is where the operating
  system starts), both platform backends already hold the handle it needs, and a
  parallel trait would have meant a second resolution path, a second boxed object
  in the worker, and a second mock. Later work adding a platform backend inherits
  the default, so the addition breaks nothing.
- 2026-07-27: The Linux probe uses only the core X protocol and reports no scale
  factor, so the display it names is the X screen rather than the head the window
  is on. RandR would give per-monitor rectangles and is the better long-term
  answer, but this repository compiles Linux only in the release pipeline, so an
  unverifiable dependency change is a poor trade for a value the wrap layout does
  not need. A scale derived from the screen's millimetre dimensions was rejected:
  drivers routinely fabricate those, and a plausible wrong scale is worse than an
  honest unknown.
- 2026-07-27: The resource blocks encode the percentage numerically in the payload
  channel rather than as an index into a hundred-entry colour table, reversing what
  issue #2 specifies and dissolving the deliverable it names as gating. The issue
  rejected a numeric channel as "more fragile at 1-step resolution", but the
  latency block has encoded a number in a channel since the first slice and decodes
  correctly in the field, and more importantly the two encodings fail differently:
  a lookup table maps a one-step channel error onto whichever entry is nearest in
  colour space, which can be any percentage at all, while a numeric channel maps it
  onto one percent. Unbounded error is acceptable for a discrete state and not for
  an ordered quantity. The guarantee is now provable by enumeration over the full
  publishable range rather than by inspecting a hundred colours by eye, and the 5
  percent fallback the issue allows is unnecessary.
- 2026-07-27: A resource payload slightly above 100 clamps to 100 rather than being
  rejected. Full is the ordinary out-of-combat state, so rejecting it on any upward
  capture drift would have made the most common value the least stable reading on
  the strip.
- 2026-07-27: Resource changes log at TRACE, breaking the DEBUG pattern the combat
  and menu blocks set. Those change a few times a minute; three resources at 1
  percent granularity change many times a second, and at DEBUG they would bury the
  live log, which is the tool that diagnosed every field defect this project has
  had.
- 2026-07-27: Marker selection has stopped being free. Ten greens now occupy the
  channel and the nibble-swap mnemonic that produced `0xA5`/`0x5A` and
  `0x2D`/`0xD2` is abandoned, because the remaining swap partners land badly
  (`0xD6` is four away from the menu marker). The three resource markers `0x16`,
  `0x6D`, and `0xBB` sit in the widest remaining gaps, giving a minimum separation
  of 19. A future block has roughly that much headroom, and the registry test is
  what will say so.
- 2026-07-27: The menu gate reads the game's UI-mode state, not the addon's
  existing HUD scene test, reversing what issue #10 proposed. Opening chat does not
  hide the gameplay scenes, so the scene test reads "no menu" while the player is
  typing in the most common in-game text field, which is the case the gate exists
  to cover. Verified against the live `esoui/esoui` source: the game's own
  `ZO_IngameSceneManager:ConsiderExitingUIMode` declines to leave UI mode while
  chat text entry is open. Chat entry is ORed in explicitly so the guarantee does
  not rest on that internal behavior staying the same.
- 2026-07-27: The gate covers two synthesis paths, not one. The weave path is
  gated at the interception decision; the fishing controller synthesizes on its own
  timers in response to beacon events and never passes through that decision, so
  its autonomous reel and recast are deferred separately. They are deferred and
  retried rather than dropped, so the controller's state never advances past an
  interact the game did not receive. Gating only the interception decision would
  have left a reel free to land in a chat message, and waiting for a bite is
  exactly when someone opens chat. The operator-initiated first cast is not
  deferred: the fishing hotkey is exempt from the gate, and the cast is the direct
  and immediate result of pressing it.
- 2026-07-27: Both gates default to inactive and are set through methods rather
  than constructor parameters. Inactive reproduces the pre-feature behavior, so
  every existing safety test keeps passing with no edit at all, and every failure
  mode (an addon too old to draw the block, a sample that fails validation, a lost
  signal) lands on the safe value by construction rather than by handling. The
  one-way property is proven by an exhaustive cross product over the interception
  decision's inputs rather than by chosen scenarios, because the risk it guards
  against is the combination nobody thought to try.
- 2026-07-27: The fast sampling cadence now applies whenever the application can
  intercept, not unconditionally. Making it unconditional would have left
  `interval_idle_ms` with no effect, which is the mirror image of the defect where
  `interval_fishing_ms` was dead and every fishing session sampled once a second. A
  suspended application intercepts and synthesizes nothing, so it has no gate to
  keep current; both settings keep a real meaning and the extra capture cost is
  paid only while the application is working.
- 2026-07-27: The combat block uses green marker `0x2D`, red state codes `0xE0`
  (in combat) and `0x20` (out of combat), and a blue complement checksum, adopting
  the latency block's marker-and-checksum validation rather than the weapon
  block's exact code match. The weapon block compares its blue channel exactly
  against `0`, `1`, and `2`, codes one apart under a default tolerance of 2, so it
  carries no margin and is safe only because the capture path happens to return
  exact values; repeating that in a new block would build in a known fragility.
  The marker is at least 45 from every other block-center green. Its nibble swap
  `0xD2` is reserved as the next block's marker, continuing the `0xA5` and `0x5A`
  pairing.
- 2026-07-27: `PixelBusReader::observe` now takes a `BlockSamples` struct with a
  derived `Default` instead of four positional `Option<Rgb>` arguments. Adding a
  block becomes one new field, and existing constructions using
  `..Default::default()` keep compiling, so the three following PixelBeacon slices
  do not each rewrite every call site. Named fields also remove a latent hazard:
  four arguments of the same type allowed two blocks to be transposed silently.
- 2026-07-27: The combat block clears to unavailable on any sample that does not
  decode, deliberately diverging from the weapon-bar block, which holds its last
  decoded value while the beacon is alive and clears only on signal loss. Holding
  would let a stale "in combat" survive an addon downgrade or a mid-session
  reload, which is the false reading the tri-state exists to prevent. The cost, a
  one-sample flap on a transient misread, is nil while nothing consumes the value;
  a consumer needing hysteresis adds it at the consumer. Both blocks' behavior is
  asserted in the same test so the divergence cannot drift unnoticed.
- 2026-07-27: The decoded combat state is stored on the weave engine beside the
  latency and weapon-bar state, because that is already the shared home for
  beacon-derived observables and is already behind the mutex both the reader
  thread and the interface thread take. Nothing reads it for any decision, and
  `tests/weave_engine.rs` asserts the engine behaves identically for all three
  values, so wiring combat into timing later has to break that test deliberately
  rather than happen by accident.

## [0.8.1] - 2026-07-25

### Fixed

- The window can be shrunk to its content minimum in a single continuous drag
  again, on both axes. The enforced minimum was measured from the central panel's
  own rectangle, which is the window size less the frame margins, so the window
  was pinned at approximately its own current size and each drag gesture yielded
  only about one text line before locking. The minimum is now intrinsic: the
  widest content-sized block and the height the laid-out content occupies, a
  function of the controls, the theme, and the scale only, never of the window
  (issue #12).
- The live-log pane can no longer be dragged over the Skills controls. The
  boundary is now enforced on every frame rather than computed from the inflated
  content height, the height egui commits after a drag is clamped before it is
  stored or persisted, and a window too short for both the content and six log
  lines now compresses the log rather than covering the controls (issue #13).
- The settings modal grows with the window again. Its height was never set, only
  its width, so it inherited the roughly half-window space its centered area left
  and stayed frozen at its 400 point floor no matter how large the window grew,
  showing about 22 percent of the settings body. The rendered rectangle now equals
  the computed extent on both axes, and 51 percent of the body is visible at the
  maximum (issue #14).

### Changed

- The egui rendering layer is no longer excluded from the tested surface. Its
  sizing behavior is covered by `tests/app_ui_sizing.rs`, which drives the real
  frame body through a headless egui harness and asserts rendered geometry: the
  intrinsic extent, the minimum pushed across a simulated resize gesture, the log
  pane boundary under drag and resize, and the modal's rendered rectangle. Every
  prior window-sizing defect shipped with a fully green suite because the tested
  part (the pure arithmetic) was never the broken part.

### Decisions

- 2026-07-25: Added `egui_kittest` 0.35 as a dev-dependency with
  `default-features = false`. It has five feature flags and zero enabled by
  default, so the test build gains no GPU, windowing, or image stack; the three
  crates added are `egui_kittest`, `kittest`, and `accesskit_consumer`. This
  follows the `ureq` precedent from slice 018 for recording a new dependency. The
  alternative, extracting still more arithmetic into pure functions, was rejected:
  it is exactly the strategy that produced three consecutive green-suite failures.
- 2026-07-25: The settings modal's configured maximum height stays at 880 points.
  FR-017 permits raising it only if half the settings body is not visible at the
  maximum; the measurement is 820 of 1612 points, or 51 percent, so the bar is met
  and the constant is left alone. The margin is thin: adding settings rows will
  push it below half and require revisiting.

## [0.8.0] - 2026-07-25

### Added

- Advanced Pixel Beacon "Block size" setting: the physical-pixel size of each
  beacon square is now configurable (even, 2 to 32; default 16), so the overlay
  can be shrunk on screen. Changing it re-deploys a managed PixelBeacon at the new
  size and takes full effect after an in-game `/reloadui` and an app restart. An
  unmanaged or absent addon folder is never modified (issue #1).

### Changed

- The pixel-bus block geometry is now derived from a single `block_px` value on
  both sides of the bus: the reader's four block-center sample points and the
  Windows screen-capture region are computed from it, and the deployed addon's
  `BLOCK_PX` is written to match at install time (mirroring the manifest's
  API-version templating). At the default size the reader points (8,8), (24,8),
  (40,8), (56,8) and the 64 by 16 capture are byte-for-byte unchanged.

### Fixed

- The window no longer keeps a permanent empty band below the controls. The
  enforced minimum height was latched at the 480 by 420 boot floor even after the
  real content measured shorter; it now hugs the measured content once the layout
  is stable and can shrink when a control row is removed (issue #8).
- The live-log pane is resizable again and reserves no phantom band. Its available
  height is computed against the true content height (not the inflated floor), and
  the enforced minimum open-window height reserves one extra line of drag room so
  the pane is never frozen while the window can still shrink and compress the log
  to six lines (issue #8).
- Enlarging the window with the log open now shares the added height between the
  central area and the log pane in proportion to what each already occupies,
  instead of giving it all to the central area (issue #8).
- Opening then closing the log is height-neutral even when the pane was resized:
  close shrinks the window by the pane's actual height rather than a fixed minimum,
  leaving no residual empty band (issue #8).

### Decisions

- 2026-07-25: Slice 029 (window sizing model rebuild) closes issue #8, a breaking
  UI regression from slice 027. The permanent running-max `content_min` (seeded at
  the boot floor, never released) is replaced by a stable-measured model:
  `content_min_size(measured, boot_floor, stable)` returns the boot floor until
  `measurement_stable` (two consecutive frames equal within 0.5pt) holds, then the
  measured extent per dimension (which may shrink). The log pane's range is
  computed against the true `content_extent.y`; the enforced minimum open-window
  height reserves `open_log_reserve = log_min_height + one row` so the pane is
  resizable at the minimum (max one row above min) while the window stays
  shrinkable. Window-height changes are split proportionally by the live pane
  fraction (`split_log_height`), driving the egui bottom panel to the computed
  height on resize frames and reading the user's drag back otherwise. Open/close is
  height-neutral by the pane's actual height, with the persisted `log_panel_height`
  as the single source of truth. All sizing math is pure and unit-tested; the egui
  glue is validated by build and a desk run. Consequence of the drag-room reserve:
  at the absolute minimum open window with the log dragged to six lines, the
  central area gains one row (~14pt) of slack, a deliberate tradeoff far smaller
  than the fixed dead band it replaces. Issue-driven work, so no `docs/plans/` row
  (same convention as slices 027 and 028). Details in
  `specs/029-window-sizing-rebuild/`.

- 2026-07-25: Slice 028 (pixel-bus block size single source of truth) closes
  issue #1. `block_px` becomes the sole stored geometry value on `ReaderConfig`;
  the four read points are computed methods (`block_center`) and the Windows
  capture region is `capture_dims`, so the reader and addon can no longer drift.
  The addon Lua is templated at deploy (`render_lua` rewrites only the
  `local BLOCK_PX` line, preserving the managed marker), matching the existing
  `rewrite_api_version` pattern; no codegen was added. A block-size change drives
  a managed-only re-deploy (`redeploy_for_block_size`): `ManagedUpToDate` or
  `ManagedVersionMismatch` are re-written, `Unmanaged` and `NotInstalled` are
  skipped and reported, so the safety-critical managed-marker guarantee is
  upheld. Reader geometry applies at the next app start, like the existing
  tolerance and interval settings (the pixel-bus worker owns its config by move);
  a settings-apply log line states the `/reloadui` plus restart requirement.
  Supported sizes are even integers 2 to 32; `sanitize_block_px` corrects an
  invalid value (odd rounds down, out-of-range clamps) with a non-fatal notice.
  The default stays 16, so existing and fresh installs are unchanged; the
  minimum reliably readable size is an owed in-game validation (quickstart
  OV-1..OV-3), not a merge blocker, and the default is not lowered until then.
  This is issue-driven work, so it carries no `docs/plans/` build-plan row (the
  same convention as slice 027). Details in `specs/028-pixelbus-block-size/`.

## [0.7.0] - 2026-07-25

### Added

- Tracked two Claude skills in the repository under `.claude/skills/`:
  `shruggie-speckit` (runs a spec-kit feature slice under autopilot, driving
  the installed `/speckit-*` commands end to end and halting once before push)
  and `gh-fix-ci` (inspects failing GitHub Actions PR checks with `gh`,
  summarizes the failure, and drafts a fix plan before implementing).

### Fixed

- The smallest allowed window now fits every interactive control. Previously,
  at the minimum height the bottom Skills row was clipped (a regression from
  adding the Weapon Bar row) and at the minimum width the Pixel Beacon
  Install/Update/Uninstall row was cut off. The window minimum size is now
  derived from the actual laid-out content extent and pushed at runtime, so it
  fits the content and tracks new rows automatically instead of relying on a
  hand-tuned constant (issue #4).
- The live log viewer no longer covers the Skills area. Enabling it grows the
  window height by the log pane's minimum instead of squeezing the controls,
  the pane now shows at least six lines of text at its minimum height, the
  window is wider while the pane is open so log lines wrap less, and the resize
  bar is hard-clamped so its top can never cross into the Skills area.
  Disabling the viewer shrinks the window back by the same amount, so toggling
  it is height-neutral (issue #5).
- The "Settings saved" confirmation no longer appears for window moves, window
  resizes, or log-pane resizes. Those still persist silently (window geometry
  and log height are saved as before); the confirmation now appears only for a
  meaningful settings change such as a toggle or a form-field edit (issue #6).

### Changed

- Buttons, toggle switches, and dropdown menus are about 20 percent shorter,
  applied consistently through the shared control style, with control text kept
  fully legible in both themes (issue #7).

### Decisions

- 2026-07-24: Slice 027 (UI window-sizing and layout hardening) bundles issues
  #4, #5, #6, #7. The window minimum size is derived from the measured
  central-panel content extent (pushed via `ViewportCommand::MinInnerSize`)
  rather than a fixed constant, so the floor tracks content and cannot silently
  under-size when a UI row is added. Control heights were reduced by the full 20
  percent (`interact_size.y` 22.0 to 17.6, `button_padding.y` 5.0 to 4.0), bounded
  by a legibility floor of the font line height plus 3 points so text is never
  clipped. The log viewer enforces a wider minimum width while open
  (`LOG_WIDTH_BONUS = 100` points). The save-confirmation toast is gated on a new
  meaningful-change signal in the save scheduler; window geometry and log height
  are marked through silent layout paths so persistence is unchanged while the
  toast stays quiet. All behavior is verified at the desk without the game.
  Details in `specs/027-window-sizing-hardening/`.

## [0.6.2] - 2026-07-13

### Fixed

- The app no longer reels in immediately after casting. Version 5 of the
  addon (v0.6.1's version 4) misread the reel-in interact prompt as a bite:
  that prompt is shown for the entire time the line is in the water (it is
  how a player reels in early manually), so every cast registered a bite on
  the first poll tick, reeled 100 ms later, recast, and looped at roughly
  two casts per second, consuming bait each cycle. The prompt is no longer
  consulted at all; the sole bite signal is the equipped bait's stack
  decreasing (the game consumes the bait when the fish takes it), the same
  trigger both proven reference implementations use. A cast now waits as
  long as the fish takes.

### Decisions

- 2026-07-13: Corrected the 2026-07-13 slice 025 decision. The reticle
  action matching `SI_GAMECAMERAACTIONTYPE17` ("Reel In") is the standing
  cast prompt, not a bite indicator, proven by the v0.6.1 field log (bite
  fired 200 to 800 ms after every cast, on the first poll tick). The
  fishing-detection contract (specification section 10.2) now names the
  lure-scoped bait-consumption inventory event as the sole bite signal,
  matching InfoPanel 1.63 and fishyboteso's FishingStateMachine (which
  never compares the action string). Evidence and citations in
  `specs/026-fishing-bite-signal/research.md`.

## [0.6.1] - 2026-07-13

### Added

- Fishing engine transition logging. The fishing controller now narrates every
  state transition at debug level under `eso_weave::fishing`: the cast interact
  and its confirmation window, cast detected, bite detected, reel and recast
  interacts, and every disable with its stop reason. A failed fishing session is
  now diagnosable from the log alone.

### Fixed

- Fishing casts are now detected. PixelBeacon's fishing detection previously
  hinged on `EVENT_CLIENT_INTERACT_RESULT`, which the game's interface registers
  as an error-alert channel that never fires on a clean successful cast, so the
  waiting signal was never rendered and every session timed out to Idle with no
  cast detected. The addon (version 4) now polls the game's interaction state on
  a 100 ms tick, mirroring the game's own reticle: `GetInteractionType() ==
  INTERACTION_FISH` drives the waiting signal, the reticle action matching the
  localized reel-in string is the primary bite signal, and bait consumption
  (now scoped to `ITEM_SOUND_CATEGORY_LURE`, fixing a false-bite defect where
  any single-stack decrease counted) remains the secondary bite signal.

### Decisions

- 2026-07-13: Retired `EVENT_CLIENT_INTERACT_RESULT` from the PixelBeacon
  fishing-detection contract and replaced it with poll-authoritative detection
  (specification section 10.2 updated). Verified against the official interface
  source (github.com/esoui/esoui, branch live, pushed 2026-06-29, APIVersion
  101050): the event's sole official consumer is the alert-text error handler
  (alerthandlers.lua:1387), while the game's reticle polls `GetInteractionType()`
  every frame (reticle.lua:310) and the string table defines the reel-in action
  (en_client.lua:3258). Citations recorded in
  `specs/025-fishing-interaction-detection/research.md`.

## [0.6.0] - 2026-07-13

### Added

- Window geometry persistence. The application window now records its position,
  size, and maximized state as they change and restores them on the next launch,
  reopening where and how it was last left, including on the same monitor of a
  multi-monitor desktop. A recorded position that is no longer on any connected
  monitor (a disconnected or reconfigured display) falls back to a visible default
  rather than opening off-screen, and a degenerate size is clamped to the usable
  range. Geometry is written to `state.json` and a change made immediately before
  closing is flushed on exit.
- An Update control for the PixelBeacon addon, beside Install and Uninstall. It is
  greyed while the addon is not installed and enabled whenever it is installed
  (even when current); pressing it reinstalls the addon (uninstall then install)
  for a clean managed copy. The managed-marker uninstall safety rule is unchanged,
  so an unmanaged folder is never deleted.

### Fixed

- The Weapon Bar line is now drawn in the same grid as the Status, Fishing, and
  Pixel Beacon rows, so its title and state align with them instead of hanging out
  of alignment.
- Dropdowns on the main window (the skill Weave selector and the live-log level
  filter) now keep a constant width regardless of the option selected, so
  selecting an option no longer shifts the rows below.
- The Skills delay column now reads `Delay (ms)` and renders each delay in a
  right-aligned field wide enough for four digits, in both states: an editable
  field when the override is on, and a matching greyed read-only field showing the
  inherited value when it is off, so toggling the override no longer changes the
  cell width or appearance.
- The F2 key is now selectable in the keybindings. It was missing from the key
  list even though it is the default Toggle Fishing binding, so that binding could
  not be seen or changed; F2 now appears and the binding shows it.
- Keybindings now display friendly key names (Number 1 through Number 5, E, R, X,
  Q, Space, F1, F2) instead of raw internal strings; the stored key values are
  unchanged.
- The live-log verbosity dropdown and the settings Log level are now one setting:
  changing either updates the other and the captured verbosity. Hiding the live
  log panel no longer has any effect on the logging level.
- The settings modal now sizes both its width and height to the current window
  each time it opens and as the window resizes, growing in pixels but taking a
  progressively smaller fraction up to a maximum, so it looks right from a small
  window up to a QHD ultrawide display and no longer conforms to a stale size.
- The Settings saved confirmation now uses a green success color so it is easy to
  notice, kept legible in both light and dark themes.
- Fishing could report Casting and then revert to Idle (no cast detected) because
  the Windows sampler read the game window device context with GetPixel, which on a
  hardware-accelerated (DirectX) surface returns the GDI front buffer (black or
  stale pixels), so the PixelBeacon signal was never read. The Windows sampler now
  captures a small strip of the composited desktop at the window's top-left and
  reads the beacon blocks from it, so accelerated content is read as displayed. The
  live log also gains clearer diagnostics: a message when the beacon heartbeat is
  acquired or lost, and the decoded fishing signal and heartbeat age on the verbose
  per-sample trace, so a single session shows whether the signal is being read.

### Decisions

- 2026-07-13: Window geometry is stored as session state in `state.json` (session
  schema 2 to 3, additive forward migration), not in the settings file, because it
  is automatically captured runtime state; this honors the constitution's
  configuration-holds-user-settings-only constraint. eframe's built-in window
  persistence was rejected to avoid a second persistence store and to keep the
  project's JSON-with-schema-version convention.
- 2026-07-13: Added the `Win32_UI_HiDpi` feature to the windows-sys dependency for
  `GetDpiForSystem`, used to convert the physical virtual-screen bounds to egui
  points for the off-screen recovery check. windows-sys is not a pinned artifact.
- 2026-07-13: The Windows pixel-bus capture changed from a window device-context
  `GetPixel` to a screen-composited `BitBlt` of the beacon strip, so DirectX-
  rendered content is read from the desktop framebuffer rather than the GDI front
  buffer. The master specification section 10.3 is updated to match. The addon
  interaction-detection contract and the keypress synthesis are deliberately left
  unchanged so the capture fix stays isolable; the end-to-end result requires an
  in-game validation run (see `specs/024-fishing-capture-hardening/quickstart.md`).

## [0.5.0] - 2026-07-13

### Added

- ESO API version check automation. On startup, off the GUI thread, the app
  fetches the live ESO game client version from the official esoui/esoui GitHub
  live branch as a bump-detection signal, keeps the on-disk PixelBeacon manifest
  `## APIVersion:` current (marker-gated, never downgrading, preserving all other
  lines), and warns in the live log when the client has moved ahead of this build
  so the player knows to update. A compiled default API version guarantees a valid
  manifest with no network and no stored value; the last known API version and
  last seen game version persist in `state.json`.

### Fixed

- Buttons grew slightly on hover and shifted the whole window up and down. The
  egui theme set a wider border stroke on the hovered state, which fed the widget
  inner margin and reflowed the layout. All widget states now use the same
  size-affecting inputs (zero interaction expansion and a 1.0 border stroke width),
  so hovering a control changes only its color, never its size.
- The settings modal filled only part of its width and its scrollbar floated in
  the middle instead of at the right edge. The modal scroll area now disables
  horizontal auto-shrink, so the body fills the modal width and the scrollbar sits
  at the far right edge.

### Documentation

- The master specification is rewritten as `docs/ESO-Weave-Specification.md`,
  documenting the system as built in a declarative voice with expanded mermaid
  diagrams (system architecture, concurrency and ownership, input interception,
  weave sequence, fishing state machine, pixel-bus pipeline, beacon lifecycle, API
  version check, GUI layout, and config and state persistence). Every repository
  reference is repointed to v0.2.0 and the superseded v0.1.0 file is removed.
- The README fishing usage now includes bait selection: without bait selected in
  game the F2 cast fails and fishing never starts. Bait is added as a
  prerequisite, as an explicit step in "Using it", and as a troubleshooting check.

### Decisions

- 2026-07-12: The master specification is superseded by
  `docs/ESO-Weave-Specification.md`. Per the constitution, a new master-spec
  version lapses the standing Build-Phase Autopilot authorization; this rewrite was
  produced under an explicit operator kickoff, and the standing autopilot
  authorization is re-affirmed against v0.2.0. The version is bumped (not a v0.1.0
  in-place edit) so the document maturity matches its filename, at the cost of
  repointing the path references, which are updated in the same change.
- 2026-07-12: Added a networked dependency, `ureq` (blocking, rustls TLS), to
  support the startup ESO API version check. No async runtime is introduced; the
  check runs on a `std::thread`. `Cargo.toml` is not a pinned artifact; this entry
  records the added networked dependency per the constitution. The chosen version
  source is the esoui/esoui GitHub `live` branch head commit, because the exact
  numeric API version is only published behind bot challenges a plain client
  cannot pass, whereas GitHub reliably reports the live game version string as the
  bump-detection signal. The numeric value written to the manifest resolves as the
  maximum of the stored last known value and the compiled default.

## [0.4.3] - 2026-07-13

### Documentation

- The README now has dedicated Fishing and Weaving usage sections. Fishing
  documents the interaction model (the F2 hotkey casts for you; do not cast
  first), the PixelBeacon prerequisites (installed, enabled, not out of date,
  beacon visible, window focused), the status progression, the interact key and
  timings, and troubleshooting for the early-stop symptom. Weaving documents the
  single-bar overview, the skill slots and defaults, the weave types, and the
  default timings (global cooldown 500 ms, light 50 ms, heavy 1000 ms, bash
  125 ms); multi-bar weaving is noted as out of scope. The Disclaimer is moved to
  be the next-to-last section, immediately before the License.

### Fixed

- Fishing would start (status "active") and then revert to Idle within a few
  seconds, and a caught fish was never reeled in. Three causes are addressed.
  First, the embedded PixelBeacon manifest declared a stale API version
  (`101044`), so the game flagged the addon out of date and, unless the player had
  enabled out-of-date addons, did not load it at all; with no beacon rendered the
  app never saw the cast or bite signal. The manifest now declares
  `## APIVersion: 101050 101054` (the current live value plus a future value, the
  game's supported two-value form) and bumps `## Version`/`## AddOnVersion` to 3 so
  an existing on-disk install is classified as outdated and refreshed. Second, the
  pixel-bus worker loop always slept at the idle interval (1000 ms) and never used
  the fishing interval (100 ms), so it sampled the beacon and ticked the fishing
  state machine only once per second and missed the transient cast and bite pulses
  and the reel window; the loop now polls at the fishing cadence while a session is
  active. Third, fishing deadlines were stamped on the GUI clock but evaluated on a
  separate worker clock; both now share one monotonic origin. The default arm
  timeout is raised from 5000 ms to 8000 ms for margin. The safety behaviors (no
  blocking on the hook thread, focus-scoped suppression, SignalLost cancels any
  pending interact, and managed-marker-gated uninstall) are unchanged and stay
  tested.

### Added

- The Fishing status now reads in plain language (Casting, Fishing (waiting for a
  bite), Reeling in, Recasting) instead of internal state names, and when the
  routine returns to idle it explains why: Idle (no cast detected) after an arm
  timeout, Idle (signal lost) on signal loss, or a plain Idle when the player
  stopped it. The reason persists until fishing is next started and colors a
  fault-stop as a warning, so an early stop is diagnosable at a glance.

### Decisions

- 2026-07-12: The PixelBeacon manifest `## APIVersion` is set to `101050 101054`,
  closing open item R4 (the live API version could not be confirmed offline when
  the value was last left at 101044). The current live value (game Update 50) is
  declared so the game loads the addon, and a future value is declared using the
  supported two-value form to keep the addon current across several future updates.
  `## Version`/`## AddOnVersion` are bumped to 3 so existing installs refresh; the
  managed-marker line is unchanged so marker-gated safe uninstall is unaffected.
- 2026-07-12: The pixel-bus worker selects its poll interval from the live fishing
  state (fishing interval while active, idle interval otherwise) through a pure,
  unit-tested helper, rather than always polling fast (wasteful) or redesigning the
  loop to be event-driven (out of scope). The GUI and worker share one monotonic
  clock origin so fishing deadlines are stamped and evaluated on one timeline. The
  arm-timeout default rises to 8000 ms as a provisional value pending in-game
  validation.

## [0.4.2] - 2026-07-12

### Fixed

- The default F1 (suspend) and F2 (fishing) hotkeys had no effect in-game. The
  input engine hands their actions off on the action channel, which is drained
  only by the weave worker, and the weave engine maps both toggle actions to no
  operation; the real suspend and fishing state is owned by the GUI intent path
  (`AppModel::apply_intent`), so the hotkeys never reached it. The weave worker
  now forwards the two application-level toggle actions to the GUI over a
  dedicated channel, and the GUI drains them each frame and applies them through
  the same intent path as the Status and Fishing buttons. A hotkey and its button
  now share one state, one persistence mark, and one display update. The
  safety-critical `InputEngine::classify` path (recursion breaking, focus-scoped
  suppression, non-blocking hand-off) is unchanged, and toggles still only take
  effect while the game window is focused.

### Added

- Pixel-bus reader diagnostics for weapon-bar detection. The reader now logs a
  DEBUG line when a weapon bar is first detected (with the decoded bar and
  classes) and when it is cleared on signal loss, and a TRACE line with the raw
  sampled block bytes on every observation. This lets the operator confirm
  in-game whether the weapon-bar signal is present and decoding, and tell a
  present heartbeat with a non-decoding B3 (a stale or misrendered addon) apart
  from no heartbeat at all, without a debugger. Nothing weapon-related logs at the
  default level on an idle sample. The decode path and the B3 encoding are
  unchanged; this slice wires up detection visibility only, with no effect on
  weave timing or skill weaving. The live pixel signal is validated in-game (an
  explicit operator follow-up).

### Decisions

- 2026-07-11: Hotkey suspend and fishing toggles are routed from the weave worker
  to the GUI intent path over a dedicated `std::sync::mpsc` channel, rather than
  mutating the shared state from the worker or splitting the action channel inside
  the safety-critical `InputEngine`. Reusing `AppModel::apply_intent` makes a
  hotkey and its button provably identical in state, persistence, and display, and
  leaves the most-tested core untouched. Worst-case reflection latency is the
  existing 250 ms idle repaint cadence.
- 2026-07-11: Weapon-bar reader diagnostics are layered by log level (DEBUG for
  detected and cleared transitions, TRACE for raw per-sample bytes) so detection
  is diagnosable in-game without emitting per-sample log lines at the default
  level, and without changing decode behavior.

## [0.4.1] - 2026-07-11

### Fixed

- Main-window emphasis labels (the Status, Fishing, Pixel Beacon (Addon), and
  Weapon Bar titles, and the Skills column headers Skill, Enabled, Weave,
  Override, Delay) were nearly unreadable on the dark base: they rendered in the
  dark ink used for text on a gold button. egui derives bold (`.strong()`) text
  color from the active-widget text color, which the brand theme sets to
  `gold_text`, so every strong label inherited it. Emphasis labels now go through
  a new `widgets::label_strong` helper that draws them in the primary text color
  (Inter SemiBold at body size), which the palette legibility test already
  guarantees is readable in both themes. Presentation layer only; no
  safety-critical surface changed.

## [0.4.0] - 2026-07-11

### Added

- Weapon-Bar-Aware Adaptive Timing (S014): the app now detects which weapon bar is
  active and each bar's weapon class and applies per-bar skill-delay timing. The
  PixelBeacon addon gains a fourth pixel block (B3) that encodes the active bar and
  a normalized weapon-class code computed in Lua from the game weapon-type
  constants (so the reader never needs the raw enum integers), edge-detected so
  per-attack redraws do not churn and re-baselined after loading screens. The
  pixel-bus reader decodes it, the weave engine keeps a front and back timing
  profile selected by the active bar, and an "auto timing from weapon" preference
  fills each bar's heavy-attack delay from weapon-class presets (dual wield fastest
  through staves and bow slowest). The main window shows the detected bar and
  weapon classes, and the settings expose the auto-timing toggle and a back-bar
  timing group. Closes research item R1 with a new timing appendix
  (`docs/ESO-Weave-Specification.md` Appendix A). The exact preset values
  and the pixel signal require in-game validation (an explicit follow-up).
- GUI Ergonomics, Information Design, and Auto-Save (S013): a substantial rework
  of the main window. Two-state controls (suspend and resume, fishing, per-skill
  enabled and override, and every boolean setting) are now colorized toggle
  switches; sections use real headings from the bundled Inter SemiBold weight; the
  status region is renamed (Status, Fishing, Pixel Beacon (Addon)), spread across a
  full-width grid, and shows a normalized, color-coded state field; the Skills grid
  has labeled columns (Skill, Enabled, Weave, Override, Delay) and shows the
  inherited default (muted) instead of a literal zero when no override is set, with
  the override targeting the delay for the row's weave type. The Settings screen is
  now a full-frame modal over a dimmed backdrop that closes on an outside click,
  Escape, or the close control, reorganized into labeled clusters (Appearance,
  Combat timing, Fishing, Pixel Beacon and bus, Logging, Keybindings) with no
  underscores in any label and a short inline help line under every option; the
  previously hidden beacon AddOns-folder override and game environment are now
  surfaced. The live log moved into a resizable bottom panel with a darker
  terminal-like fill and a monospace font. All persistence is now automatic and
  coalesced (no Apply or Save control anywhere): main-window skill edits, the live
  suspend and fishing intents, and the log-panel height are all persisted and
  restored across restarts, with a gentle bottom-right save confirmation. Hover
  tooltips and inline help cover the controls, section titles, and Skills columns.

### Decisions

- 2026-07-11: Weapon-Bar-Aware Adaptive Timing (S014) changes pinned contract
  surfaces. The pixel-bus contract (`specs/004-pixelbeacon-addon/contracts/pixel-bus.md`)
  gains the B3 weapon-bar block at x=48 (sample (56,8)): green `0x5A` marker
  (distinct from the latency marker `0xA5`), red packing the front and back
  weapon-class nibbles, blue the active-bar code; the marker is matched within
  tolerance while the data channels are read exactly. The reader contract
  (`specs/005-pixel-bus-reader/contracts/reader.md`) gains `decode_weapon_bar`, the
  `ActiveBar`/`WeaponClass`/`WeaponBarSignal` types, the `WeaponBar` event (emitted
  only on change and only with a heartbeat), and the fourth sample point, and
  `observe` takes a `b3` argument. The PixelBeacon manifest
  (`addon/PixelBeacon/PixelBeacon.txt`) bumps `## Version` and `## AddOnVersion` to
  2 (single-sourced into the app's embedded-version check); the managed-marker line
  is unchanged so safe uninstall still verifies it, and `## APIVersion` is left at
  101044 because the weapon-bar API predates it and the live value cannot be
  confirmed offline (tracked under R4). The weapon-class codes are shared
  byte-for-byte between the addon Lua and the reader. The R1 appendix in the master
  specification records the evidence-based defaults and marks R1 closed. Session
  state is unaffected. In-game validation of the pixel signal and the exact preset
  timings (including one-hand-and-shield) is owed.
- 2026-07-11: GUI Ergonomics and Auto-Save (S013) persists live session state
  (the suspend and fishing on/off intents) so the app restores the state it was
  closed in. Because the constitution requires the configuration file to hold user
  settings only, with no session, runtime, or derived state, this session state is
  written to a separate `state.json` in the config directory, never to
  `config.json`. Folding it into `config.json` was rejected as a constitution
  violation; not persisting it was rejected because the operator requested the
  restore. Restoring under the focus-scoped input invariant is safe: a restored
  running or fishing-on state performs no input until the game window is focused,
  and the fishing intent restores as a clean re-arm rather than a transient
  sub-state. The log-panel height is a user layout preference and is kept in the
  config UI section. No pinned artifact is changed by this slice.

## [0.3.0] - 2026-07-11

### Added

- Brand and UX Polish (S012): a documented "Arcane gold on ink" brand standard
  (`docs/brand/ESO-Weave-Brand-v1.md`) applied across the app and installers. A new
  woven-caret brand mark (gold and teal on an ink badge) replaces the antique
  two-fish gold mark and is regenerated at every size from SVG masters under
  `assets/brand/` by `assets/brand/generate.sh`. The application window and the
  Windows executable now carry the mark (a `build.rs` embeds the exe icon on
  Windows), and the app is themed for both dark (default) and light modes with the
  bundled Inter typeface, aligned skill columns, and a pointer cursor on every
  clickable control. The installer license page is rendered as clean proportional
  text, the wizard uses branded artwork, and the desktop shortcut is now an opt-in
  Custom Setup feature that is off by default. Adds a GitHub social-share image
  (`assets/eso-weave-social.png`).

### Decisions

- 2026-07-11: Brand and UX Polish (S012) changes the pinned packaging artifacts.
  `wix/main.wxs` switches the wizard from `WixUI_InstallDir` to `WixUI_FeatureTree`,
  adds the `WixUIBannerBmp` and `WixUIDialogBmp` branded-artwork variables, and
  moves the desktop shortcut into its own `Level="2"` (off-by-default) `Feature`,
  nested under the application feature, so it is opt-in via the Custom Setup step,
  while the application feature is `Absent="disallow"` and configurable for the
  install location. The shortcut `Target` values use the resolved path
  `[APPLICATIONFOLDER]eso-weave.exe` instead of the `[#EsoWeaveExe]` file key so
  the opt-in shortcut in a child feature does not trip ICE69 (a cross-feature file
  reference); this was confirmed by building the MSI locally with WiX 3.11. A single
  checkbox on the install page was rejected because it requires replacing the entire
  built-in WixUI dialog set, which cannot be validated without a local WiX build.
  `packaging/windows/License.rtf` is regenerated from `LICENSE` as proportional
  (Segoe UI) RTF with headings and spacing, text preserved verbatim. New pinned
  wizard bitmaps `packaging/windows/banner.bmp` (493x58) and
  `packaging/windows/dialog.bmp` (493x312) are added, and the pinned Linux and
  AppImage icons (`packaging/linux/eso-weave.png`,
  `packaging/appimage/AppDir/eso-weave.png`) are regenerated from the new mark. The
  pinned `.gitattributes` adds `*.bmp binary` so the wizard bitmaps are never line
  normalized. All packaging rasters are reproduced by `assets/brand/generate.sh`
  (ImageMagick 7). Rationale is in `specs/012-brand-ux-polish/`.

## [0.2.0] - 2026-07-11

### Added

- Installer and First-Run Experience (S011): the Windows MSI now presents a guided
  WixUI wizard (welcome, license, install location, progress, finish) with a
  license acceptance gate, adds a desktop shortcut alongside the Start Menu entry,
  and offers a de-elevated "Launch ESO Weave" checkbox on the finish page that
  never launches on a silent install. The application is built for the Windows
  subsystem on release, so it no longer flashes a console window, and a startup
  panic hook shows a native message box and writes a log line so a first-run
  failure is never silent. Adds `packaging/windows/License.rtf` and a bin-local
  `startup` module behind a testable `Notifier` seam; the README documents the
  shortcut and log locations.
- README: the `assets/eso-weave-banner.png` banner now heads the README, and the
  static version badge is bumped automatically by the release rollover so it no
  longer drifts from the released version.

### Decisions

- 2026-07-11: Installer and First-Run Experience (S011) changes the pinned
  packaging artifact `wix/main.wxs` (adding the WixUI_InstallDir wizard, the
  `WixUILicenseRtf` variable, a desktop shortcut component, and the ExitDialog
  launch custom action) and adds `packaging/windows/License.rtf` (the repository
  Apache-2.0 license rendered as RTF for the wizard license page). The
  launch-on-finish uses the WixUI ExitDialog with `WixShellExec` and
  `Impersonate="yes"`, which runs in the InstallUISequence as the invoking user for
  a de-elevated launch; a silent install has no UI sequence and never launches.
  cargo-wix links WixUIExtension and WixUtilExtension by default (verified in the
  cargo-wix linker source), so the pinned `.github/workflows/release.yml` is
  unchanged. The WixShellExec custom action takes no `Return` attribute (WiX
  CNDL0038 forbids `Return` without `ExeCommand`). Rationale is in
  `specs/011-installer-first-run/research.md`.
- 2026-07-11: Automate the README version badge in the pinned `release.toml` with a
  `[[pre-release-replacements]]` entry that rewrites the static shields.io badge
  version on every `cargo release`, and correct `docs/releasing.md` (both pinned
  artifacts) which had described the badge as dynamically read from the latest
  GitHub Release. The badge is static, so it needs the rollover to stay in sync.

## [0.1.1] - 2026-07-11

### Added

- Foundations (S001): a single Rust crate with the Config Store (settings-only
  JSON, corruption fallback with `.invalid` preservation, forward migration) and
  the Logging subsystem (runtime-selectable level, always-on ring buffer,
  optional monthly file sink, input-privacy guarantee).
- Input Engine (S002): a platform-agnostic engine core with focused-window-only
  interception, injected-input recursion breaking, a non-blocking bounded
  hand-off, suspend with suspend-exempt toggles, and a conflict-rejecting
  keybinding model persisted as an additive settings section, behind an
  `InputBackend` seam with a mock plus Windows (low-level hook, SendInput) and
  Linux (evdev grab, uinput) backends.
- Weave Engine (S003): seven skill slots with four weave types, a pure
  sequence builder, global timing with per-slot overrides, monotonic-clock
  cooldown gating, inactive-slot pass-through fed to the Input Engine, and
  additive `skills` and `timing` settings sections, executed through a testable
  `WeaveSink` seam. Adds mouse synthesis (primary and secondary) to the input
  backends.
- PixelBeacon addon (S004): the embedded in-game Lua companion under
  `addon/PixelBeacon/`, rendering the three pixel-bus blocks (status heartbeat,
  fishing state, latency with marker and checksum) at constant physical-pixel
  geometry and detecting a bite from bait consumption, with the managed marker
  line in its manifest. No Rust changes.
- Pixel Bus Reader (S005): pure decoders (status heartbeat, fishing signal,
  checksum-validated latency) with per-channel tolerance and a `PixelBusReader`
  state machine that emits typed events and raises SignalLost on heartbeat
  timeout against an injected clock, behind a `SurfaceSampler` seam with a mock
  plus thin GDI (Windows) and X11 (Linux) samplers.
- Beacon Manager (S006): on-disk lifecycle of the embedded PixelBeacon addon
  (embedded manifest and Lua, single-sourced embedded version), pure four-state
  classification, install confined to the `PixelBeacon` subtree of an injected
  AddOns root, and a marker-gated uninstall that deletes only when the managed
  marker line is verified present in the on-disk manifest. AddOns discovery sits
  behind thin backends (Windows Documents known folder; Linux Steam
  `libraryfolders.vdf` plus Proton app id 306130 compatdata), with a manual path
  override and a selectable `live`/`pts` environment persisted as an additive
  `beacon` settings section, plus a best-effort running-game probe feeding the
  `/reloadui` reminder. No new crates.
- Fishing Controller (S007): a pure, non-blocking fishing state machine (Disabled,
  Armed, Waiting, Reeling, Recast) driven by detector events and an injected clock,
  with configurable arm/reel/recast timing persisted as an additive `fishing`
  settings section. On SignalLost it disables fishing and cancels any pending
  interact rather than blind-firing. A `BiteDetector` trait (with a stub) and a v1
  `PixelBusDetector` adapt the Pixel Bus Reader events (dropping Latency), and the
  interact key is synthesized through a `FishingSink` seam over the input backend
  (mock plus real), with `Key::E` added as the default interact key. No new crates.
- Latency-Adaptive Delays (S008): an opt-in weave enhancement that scales the
  `d_weave` and `d_bash` delays by server latency using
  `effective_delay = base + clamp(round(k * latency), 0, 300)` (k default 0.25),
  leaving `d_heavy` and `global_cooldown` untouched. The computation lives in the
  pure weave sequence builder; `sequence_for` delegates to the adapted builder with
  the feature disabled, so existing weave timing is byte-for-byte unchanged unless
  the feature is enabled with live latency. The engine takes latency in via
  `set_latency(Option<u16>)` (clearing on signal loss reverts to base delays), and
  the enabled flag and `k` persist as an additive `latency` settings section. Off by
  default. No new crates.
- Graphical User Interface (S009): an eframe/egui main window that integrates and
  controls every subsystem, built around a testable application view-model (status
  and beacon-light derivation, UI-intent handling, the settings-to-config mapping
  for all of section 10.3, and the reader-event routing) separated from the egui
  rendering. Status region (Suspend/Resume, Go Fish/Stop, a PixelBeacon status light
  with exact-condition tooltip, Install, confirm-gated Uninstall), skills region
  (per-slot active, weave type, and delay override), a colorized live log panel over
  the ring buffer with pause-scroll and a level filter, and an in-app settings
  surface for every section-10.3 category. A worker loop pumps the pixel bus reader
  and routes its events (latency to the weave engine, signal loss to weave and
  fishing, fishing events to the controller) without blocking the UI thread. Adds the
  `eframe`/`egui` dependency (glow backend) and additive `pixelbus` and `ui` settings
  sections.
- Packaging and Distribution (S010): the artifacts that complete the pinned release
  pipeline, a WiX MSI source (`wix/main.wxs`) and `assets/icon.ico`, cargo-deb
  metadata in `Cargo.toml` with a desktop entry, icon, and a packaged `/dev/uinput`
  udev rule, an AppImage `AppDir`, the `scripts/changelog-section.sh` and
  `scripts/linux-build-deps.sh` scripts, `release.toml` for cargo-release, and a
  Linux evdev-permission section in the README. The MSI installs only the
  application and never writes to game or Documents directories; the version stays
  single-sourced from `Cargo.toml`.

### Changed

### Fixed

### Decisions

- 2026-07-11: Pin the Rust toolchain to 1.96.0 via `rust-toolchain.toml` (a
  pinned artifact; this dated entry records its creation) and adopt serde,
  serde_json, tracing, tracing-subscriber, dirs, time, and thiserror for the
  foundations slice. Rationale is recorded in
  `specs/001-foundations/research.md`.
- 2026-07-11: Adopt target-specific dependencies for the Input Engine backends:
  `windows-sys` (Windows) for the low-level hook, SendInput, and timer
  resolution, and `evdev` plus `x11rb` (Linux) for the keyboard grab, uinput
  synthesis, and X11 focus. The Linux backend is type-checked and clippy-clean on
  the linux target; its runtime is validated on a Linux host. Rationale is in
  `specs/002-input-engine/research.md`.
- 2026-07-11: Beacon Manager (S006) single-sources the embedded addon version by
  parsing the embedded `PixelBeacon.txt` manifest at runtime rather than
  declaring a separate version constant, so the file written on install and the
  version verify compares can never drift. Beacon settings (AddOns path override
  and `live`/`pts` environment) reuse the additive opaque config-section pattern
  (like `timing` and `skills`), requiring no config `schema_version` bump. Enable
  the `windows-sys` `Win32_System_Diagnostics_ToolHelp` feature for the
  best-effort running-game process probe; no new crates. Rationale is in
  `specs/006-beacon-manager/research.md`.
- 2026-07-11: Fishing Controller (S007) is a non-blocking, event-and-tick-driven
  state machine with all delays and timeouts modeled as deadlines against an
  injected clock, so it is pure and fully unit-tested. Its interact sink is a
  dedicated key-only `FishingSink` over the input engine's `InputBackend` (not the
  weave engine's `WeaveSink`), keeping the fishing module dependent only on the
  input engine and the reader. Fishing settings reuse the additive opaque
  config-section pattern (no `schema_version` bump), and a `Key::E` variant was
  added to the input engine as the default interact key (its Windows and Linux
  scan-code mappings included). Rationale is in
  `specs/007-fishing-controller/research.md`.
- 2026-07-11: Latency-Adaptive Delays (S008) computes the effective delay in the
  pure weave sequence builder, exactly where the per-slot-resolved delays are
  consumed, so the scaling respects per-slot overrides and stays unit-testable.
  `sequence_for` delegates to `sequence_for_adapted` with the feature disabled,
  structurally guaranteeing no regression to existing weave timing. The adaptation
  config (enabled flag and `k`, valid finite in `[0.0, 4.0]`) persists as a new
  additive `latency` settings section (no `schema_version` bump); the transient
  current latency is runtime state fed via `set_latency` and never written to the
  config file. Rationale is in
  `specs/008-latency-adaptive-delays/research.md`.
- 2026-07-11: Packaging (S010) creates the pinned artifacts the release pipeline
  references for the first time: `scripts/changelog-section.sh` and
  `scripts/linux-build-deps.sh` (the shared changelog extractor and Linux build
  dependency source), `release.toml` (cargo-release: version bump, CHANGELOG roll,
  `release: vX.Y.Z` commit, tag, push), the WiX MSI source `wix/main.wxs`, the
  AppImage `AppDir` under `packaging/appimage/`, and the udev rule and desktop entry
  under `packaging/linux/`. It also adds `[package.metadata.deb]` to `Cargo.toml`
  and generates `assets/icon.ico` from the logo art with ImageMagick. The pinned
  `.github/workflows/release.yml`, `docs/releasing.md`, and `rust-toolchain.toml`
  are not modified, and no release tag is cut. The MSI never writes to game or
  Documents directories. Rationale is in `specs/010-packaging-and-ci/research.md`.
- 2026-07-11: The GUI (S009) adds the `eframe`/`egui` 0.35 dependency with the glow
  backend (`default-features = false`, features `glow`, `default_fonts`, `x11`,
  `wayland`), the spec-named GUI framework; the glow backend is lighter than wgpu and
  builds on both targets. The correctness-bearing logic lives in a testable
  `app` view-model separated from the egui rendering, which is validated with a
  manual checklist because a native window cannot be exercised in the automated
  environment. The input hook thread keeps its own message pump (the S002 contract)
  while eframe owns the main thread; the subsystems are shared across the
  interception, weave-worker, and pixel-bus worker threads via a `SharedBackend`
  adapter so synthesis stays self-originated. Theme and always-on-top, and pixel bus
  sampling tolerance and intervals, persist as additive `ui` and `pixelbus` settings
  sections (no `schema_version` bump). Rationale is in `specs/009-gui/research.md`.
