# S139 verification

## 2027-01-01 requirements review

The pre-implementation review mapped FR01 to T003, T005 and T006, FR02 to
FR04 to T004 through T008, FR05 to T009 and T010, and FR06 and FR07 to
T011 through T014. All ten checklist items passed. Scope and artifacts
agreed on the standalone default, who can stop a request, and the boundary
between repository and installed evidence. No constitution exceptions or
unresolved requirements. T001 and T002 establish scope and analysis.

## Local candidate

The opt-in test first found no saved boolean. The settings tests exposed
missing controls and the previous arm-timeout description. The first
connected trace had no ordered handoff to the controller. Subsequent tests
reproduced decimal error at the radius, a return skipped by clock regression,
future samples lost from a drain, pre-request confirmation, a late anchor and
a valid spot erased by a delayed report. Each has a regression test.

| Surface | Result |
| --- | --- |
| Windows x64, local checkout | Format, strict all-target Clippy and the full locked Rust suite passed. 1,315 tests in 58 groups, zero failures or ignored tests. |
| Synthetic connection on Windows | 19 departure tests passed. Synthetic v2 records and a PixelBeacon color sample traverse the real decoder, observation worker logic and controller. Output is a recording sink. |
| Local manual | 184 policy tests, spelling, brand checks, mdBook examples and build, site policy and five rendered checks passed. |
| Hosted builds | [Windows](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53185503135/job/164698693974) passed 1,315 tests and [Ubuntu](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53185503135/job/164698694206) passed 1,321. Both built release binaries with bundled documentation. Connected input was synthetic on both platforms. |
| Installed components and live ESO | Unverified. [Issue #351](https://github.com/h8rt3rmin8r/eso-weave/issues/351) owns versioned evidence, jitter, range and real timing. |

The [fallback trace](../../src/fragcap/tests/fishing.rs) recorded Interact
at 20, 550, 1050 and 1750 ms with the source absent. The same schedule held
with the rule off, missing declaration, replay, stale position, gap, reconnect
and opt-out. An eligible departure at 700 ms prevented the scheduled cast.
At 1400 ms it prevented retry after an unconfirmed cast. Other traces cover
immediate cast, menu deferral, focus recovery, manual restart, a return in a
single drain and scene or jump recovery. See the [test guide](quickstart.md).

## Hosted review and owner merge on 2027-01-01

All seven [required checks](https://github.com/h8rt3rmin8r/eso-weave/pull/359/checks)
and the [documentation build](https://github.com/h8rt3rmin8r/eso-weave/actions/runs/53185503103)
passed. The [automatic review](https://github.com/h8rt3rmin8r/eso-weave/pull/359#issuecomment-8288702440)
reported no findings. No review threads remained.

The owner merged [PR #359](https://github.com/h8rt3rmin8r/eso-weave/pull/359)
at 21:20:54 UTC. Reviewed head `0017e3c8b5acae1e5a30f0397c875baf7b9394aa`
and squash commit `b858a8cd26e063503f7a73a7d21b321516f02e29` share tree
`aa46955cda04f9dbc6745810f3845c67f6d7b0b6`. Local main fast-forwarded to
the merge. The remote feature branch was gone and the matching local
branch was removed. Both #349 and #350 are closed and Done. The installed
and live evidence in #351 remains outstanding under epic #343.
