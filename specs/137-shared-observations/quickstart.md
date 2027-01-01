# Reproduce locally

From the repository root, run the observation and automation integration tests
with simulated providers, then the pixelbus, fishing, potion, weave_engine and
input_engine suites. No game or feed is required.

Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`
and `cargo test --all --locked` in the foreground. Check changed text and links,
build the reader docs and run the applicable repository and docs policies.
Record the exact outcomes separately from installed and live verification.
