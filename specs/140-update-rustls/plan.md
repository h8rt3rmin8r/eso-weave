# S140 implementation plan

2027-01-01. [Specification](spec.md) for [#363](https://github.com/h8rt3rmin8r/eso-weave/issues/363).

## Summary and technical context

Update the single `rustls` entry in `Cargo.lock` through Cargo. The Rust
desktop uses `ureq` for startup evidence and maintainer catalog downloads.
Both Windows and Linux CI build the release binary with the lockfile.

## Decisions

Use a precise update on merged `053f396`. PR #329 also changes another
package's dependency list. PR #356 includes other libraries. Neither
gives this patch an isolated test result. A direct manifest pin would
change how future updates resolve a transitive dependency.

Use the [lockfile check](quickstart.md) before and after the update.
Keep this version-specific comparison in the slice record. Existing tests
exercise both clients without depending on external service availability.

Cargo listed only the version update but also rewrote the `tempfile`
dependency on `getrandom`. Restore the base reference to 0.4.3. Both
target graphs accept that choice with `--locked`.

## Constitution check

Before and after design, principles I through V pass. Trace the issue to
the two manual sections in the spec. Run analysis before implementation,
observe a failing target-version check first, retain all safety tests and
run the three local gates before commit. No new authority, configuration,
input path, dependency edge, package ownership or pinned process change.

## Project structure

Only `Cargo.lock` changes the build. Review the
[consumer contract](contracts/https.md) against the existing client code.
[Research](research.md) identifies the patch. The [data model](data-model.md)
defines what the comparison permits. No new runtime module or storage.
