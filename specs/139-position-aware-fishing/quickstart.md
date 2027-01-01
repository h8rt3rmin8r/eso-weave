# S139 verification

1. Run `cargo test --locked --test fishing`, then the connected synthetic
   traces with `cargo test --locked --lib departure`. No ESO client or
   actual input is required.
2. Compare Interact times with position off, unavailable, stale, discontinuous
   and restored. Check an inside return within one batch and a departure at
   a recast deadline. Confirm a visible stop until a new player request.
3. Run `cargo fmt --all -- --check`,
   `cargo clippy --all-targets --all-features -- -D warnings` and
   `cargo test --all --locked`. Build and check both documentation surfaces.
4. Record Windows and Linux CI separately from synthetic connection evidence.
   Installed versions, player-operated timing and calibration belong to #351.
