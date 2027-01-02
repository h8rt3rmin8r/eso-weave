# Documentation Migration Ledger

The machine-readable [migration ledger](migration-ledger.json) freezes the
documentation corpus at commit
`bdc7b228b78ef535d07357e7b33a36bbade917cc`. It is the preservation authority
for S058.

## Frozen Baseline

| Inventory | Count |
| --- | ---: |
| Files beneath `docs/` | 49 |
| Orphaned website article | 1 |
| Total artifacts | 50 |
| Technical-specification H2 units | 20 |
| Legacy build plans | 27 |
| Safety invariants | 6 |

Each artifact row records its original Git blob, disposition, destination,
authority, and preservation evidence. Specification units may map to multiple
canonical destinations. Their normalized required excerpts, plus the six safety
excerpts, make removal of a named destination's substantive contract fail policy.
The suite compares inventory rows with an independently frozen path-and-blob
manifest, so changing a count cannot hide an omission or substitution.

## Lifecycle Result

- Published and future bundled documentation lives only under `docs/src/`.
- Current maintainer records live under `docs/project/`.
- Plans 001 through 027 and the website announcement live under `docs/archive/`.
- The post-baseline lifecycle preserves every completed plan with concrete
  delivery evidence. Plans 028 through 042 are archived after their named pull
  requests or release completed. Plan 044 completed the diagram-legibility
  sequence, Plan 045 completed the local extension surface, Plan 046 completed
  the Ultimate Auto Potion resource watch, and Plan 047 completed the full
  documentation visualization audit. Plan 048 completed all four approved
  figures through merged S112, S121 and S122, preserving the intervening S120
  recovery and unused S113-S115 reservations in its archive. Plan 049 completed
  S123 in PR #256 and v0.17.3 published on 2026-10-07. Plan 050 completed
  S124 dependency maintenance and v0.17.4 candidate preparation in PR #264
  on 2026-10-07. Plan 051 completed S125 data-addon workflow recovery for
  issues #265 through #271 in PR #274 on 2026-10-12. Plan 052 completed
  S126 retained recording sessions / issue #273 in PR #275 on 2026-10-13.
  Plan 053 completed S127 native import / issue #272 in owner-merged PR #276
  on 2026-10-13. Plan 054 completed S128 candidate preparation / issue #279 in owner-merged
  PR #278 on 2026-10-13. Separately authorized v0.18.0 publication completed
  #277 that day. Plan 054 is archived. Plan 055 completed S129 in owner-merged PR #295 on 2026-10-15 and is archived. Plan 056 completed S130, #289/#290/#292-#294, in owner-merged PR #298 on 2026-10-15 and is archived. Plan 057 completed S131/#296/#297 in owner-merged PR #299 on 2026-10-15 at b28d34e and is archived. Plan 058 completed S132/#302 v0.19.0 candidate preparation in owner-merged PR #303 on 2026-10-15 at 629bc92, including #284, and is archived. Separately authorized v0.19.0 publication and the five-asset integrity audit completed #301 at 20:40:52 UTC; release workflow 38801670245 passed. #304 records documentary closeout.
  Plan059 completed S133/#306-#310 in owner-merged PR #311 on 2026-10-16 at be1a054 and is archived. All five issues are closed and Done; #312 documentary closeout merged in owner PR #313 on 2026-10-17 at b7e264c. Plan060 completed S134/#315 in owner-merged PR #316 on 2026-10-17 at 6a3c952 and is archived. Exact-main gates passed, the separately authorized v0.19.1 tag was pushed and release workflow 39008830108 passed. v0.19.1 published at 06:25:02 UTC and its five-asset audit passed; #314 is Closed/Done and milestone v0.19.1 is closed. #317 documentary closeout merged in owner PR #318 on 2026-10-17 at f230aa8. Plan061 completed S135/#319 in owner-merged PR #320 on 2026-10-17 at e354281 and is archived. Issue #319 is Closed/Done; #321 records documentary closeout.
  [Plan062](../archive/build-plans/plan-062.md) completed S137 in
  [PR #352](https://github.com/h8rt3rmin8r/eso-weave/pull/352) on 2027-01-01
  at `ef48116`. Issues #344, #345 and #348 are closed and Done under open epic #343.
  [PR #354](https://github.com/h8rt3rmin8r/eso-weave/pull/354) archived Plan062.
  [Plan063](../archive/build-plans/plan-063.md) completed S138 in
  [PR #355](https://github.com/h8rt3rmin8r/eso-weave/pull/355) on 2027-01-01
  at `5ca133f`. Issues #346 and #347 are closed and Done under open epic #343.
  [PR #358](https://github.com/h8rt3rmin8r/eso-weave/pull/358) archived Plan063.
  [Plan064](../archive/build-plans/plan-064.md) completed S139 in
  [PR #359](https://github.com/h8rt3rmin8r/eso-weave/pull/359) on 2027-01-01
  at `b858a8c`. Issues #349 and #350 are closed and Done. Only #351 remains
  under #343 for release verification.
  [PR #362](https://github.com/h8rt3rmin8r/eso-weave/pull/362) archived Plan064.
  [Plan065](../archive/build-plans/plan-065.md) completed S140 in
  [PR #364](https://github.com/h8rt3rmin8r/eso-weave/pull/364) on 2027-01-01
  at `7b31677`. Issue #363 is closed and Done. All four outstanding
  dependency alerts were fixed.
  [Plan066](build-plans/plan-066.md) directs S141 for the v0.20.0
  candidate in #368 under release coordinator #367.
  Independent release verification does not reactivate a completed plan. The
  policy requires the matching plan file and index row for
  every state and rejects simultaneous current and archive copies.
- The old monolithic specification is removed only after all 20 units and six
  safety invariants have named canonical destinations.

No legacy plan is deleted. All 27 are Complete and Archived. Plan 008 corrected
the bite signal delivered during plan 007, but plan 007 remains useful history.
Ultimate field issue [#77](https://github.com/h8rt3rmin8r/eso-weave/issues/77)
closed Completed on 2026-09-09 with an earlier operator observation recorded in
its [closure comment](https://github.com/h8rt3rmin8r/eso-weave/issues/77#issuecomment-5594418189).
That historical report is retained without repeating or broadening its evidence;
plans 025 and 026 remain archived. Later #110/#129/#131/#190 work closed Not
planned on 2026-09-23 without the corresponding field evidence. The
[S135 audit](../../specs/135-governance-status-cleanup/audit.md) distinguishes
those dispositions from evidence and explains the corrected ledger summaries.

## Historical Exceptions

Live references use the new paths. A retired literal may remain only when the
JSON ledger names the exact file, literal, occurrence count, and provenance
reason. Current exceptions are limited to release-era statements in
`CHANGELOG.md`; the exception mechanism accepts no wildcard.

## Validation

Run the fixture suite and complete documentation policy from the repository
root:

```text
node --test .github/scripts/docs-policy.test.mjs
node .github/scripts/docs-policy.mjs docs target/docs-site/html
```

The checks reject incomplete or duplicate inventory, erased preservation
excerpts, unsafe deletion, dangling destinations, unshaped delivery evidence,
undeclared plan lifecycle state, publication or search-boundary leaks, stale live
paths, inexact history exceptions, invalid text encoding or punctuation, and a
root README longer than 120 lines.
