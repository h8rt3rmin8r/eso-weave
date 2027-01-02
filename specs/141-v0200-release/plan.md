# S141 implementation plan

2027-01-01. [Candidate #368](https://github.com/h8rt3rmin8r/eso-weave/issues/368)
under [Plan066](../../docs/project/build-plans/plan-066.md).

## Scope and technical context

Prepare v0.20.0 from S137 through S140 on a short-lived branch. Use the
[repository procedure](../../docs/project/releasing.md), the existing
`release.toml` configuration and the six [identity checks](data-model.md).
The Windows and Linux desktop remains a single Rust crate. No application
or addon source change is needed.

## Decisions

- Choose the minor increment selected by the owner. Opt-in feed support
  and the departure setting are user-facing additions.
- Prepare and check the notes first. Use the configured local rollover
  on a clean tree so the manifest, manual and collector fixture stay in sync.
  Check the actual diff before push. Keep the lockfile's existing resolution.
- Reuse offline controller and consumer tests. User-facing notes must
  describe the compatible-producer requirement and the fallback.
  A released pairing is still needed for #351.
- Keep #367 open after #368. Publication requires separate authorization.

## Constitution check

Before and after design, principles I through V pass. The spec traces
the issue to shipped behavior. Begin with a failing notes preview.
Run analysis before implementation and preserve the complete safety suite.
Run local formatting, strict Clippy and locked tests before commits.
No changes to pinned automation, data ownership, game access or input policy.

## Verification

Use [research](research.md), the [release contract](contracts/candidate.md)
and [quickstart](quickstart.md). Record candidate and hosted evidence separately.
