# S140 patch selection

On 2027-01-01 the default branch resolved `rustls` 0.23.45. Four Dependabot
records identified [0.23.46](https://github.com/rustls/rustls/releases/tag/v/0.23.46)
as their first fixed version. The owner selected the later
[0.23.49 patch](https://github.com/rustls/rustls/releases/tag/v/0.23.49).
The [registry entry](https://crates.io/api/v1/crates/rustls/0.23.49) supplies
the expected checksum. Package alerts identify the locked version. They do
not establish that the application reaches every affected path.

The client is transitive through `ureq` 3.4.2. The loopback Fragcap
WebSocket uses a separate transport. No change to its feature flags or
behavior is required.
