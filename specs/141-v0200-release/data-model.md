# Candidate identity

| File | Expected value after rollover |
| --- | --- |
| `Cargo.toml` | Package version 0.20.0 |
| `Cargo.lock` | Only the root eso-weave package version changes |
| `CHANGELOG.md` | Empty Unreleased section followed by 0.20.0, generated date and Highlights |
| `README.md` | Badge version 0.20.0 |
| `docs/src/README.md` | Applies to v0.20.0 and the same generated date in both time fields |
| `specs/073-reviewed-catalog-pipeline/fixtures/capture-request.json` | Tool version 0.20.0 |

All prior release sections and addon versions remain intact. There is no
settings or catalog schema migration in this preparation.
