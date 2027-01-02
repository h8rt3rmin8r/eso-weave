# Release inputs

The previous release is [v0.19.2](https://github.com/h8rt3rmin8r/eso-weave/releases/tag/v0.19.2).
The contributor skill advanced through #335 and #336. It belongs in the
full changelog. Player-facing changes are documented in the S137 to S140
records.

| Change | Evidence and release implication |
| --- | --- |
| [S137](../137-shared-observations/spec.md) | Shared observations and cancellation of timed inputs when authorization changes |
| [S138](../138-fragcap-ingestion/spec.md) | Automatic Windows discovery after opt-in and independent standalone use |
| [S139](../139-position-aware-fishing/spec.md) | Optional departure rule and standard fishing when readings expire before confirmation |
| [S140](../140-update-rustls/spec.md) | Updated HTTPS dependency, preserved in this candidate |

The [previous candidate](https://github.com/h8rt3rmin8r/eso-weave/pull/333)
separated candidate review from publication. Retain that split and keep
the existing installed verification issue open.
