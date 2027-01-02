# Validate the v0.20.0 candidate

1. Use the [release procedure](../../docs/project/releasing.md) on
   `codex/s141-v0200-release`. Preview Unreleased before and after writing
   Highlights. Run both release script test suites.
2. Verify the preparation, commit it and confirm a clean tree. Check that
   the release configuration disables publishing, tagging and pushing.
   Run `cargo release 0.20.0 --no-confirm` for the dry run. Only for the
   authorized local preparation, repeat with `--execute`.
3. Compare the [six identity files](data-model.md) with the parent.
   Run `bash scripts/release-notes.sh 0.20.0 h8rt3rmin8r/eso-weave`
   and compare with the accepted Unreleased preview.
4. Verify both stages with the local gates below. Run documentation
   policy tests, spelling, book examples, build and browser checks.

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all --locked
```

5. On the candidate, also run `cargo test --release --locked --test documentation`
   and `cargo build --release --locked --bin eso-weave`. Inspect exact-head
   CI and review threads. Leave tagging and publication to #367.
