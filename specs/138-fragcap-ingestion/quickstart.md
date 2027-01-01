# Reproduce S138

Run `cargo test --locked fragcap` with no live game or producer. Check both startup
orders, progress, interruption, replacement and cancellation with synthetic data.
Use `cargo test --locked --test provider_handover` for controller timing. Run
the full locked suite and documentation checks before committing.

A manual standalone check starts with the preference off. Enable with no host,
observe the status and turn it off again. A compatible host is optional.
Do not report a fixture or an old host as installed live qualification.
