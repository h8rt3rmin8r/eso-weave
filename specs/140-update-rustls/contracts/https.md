# Existing HTTPS consumers

| Consumer | Contract retained | Evidence |
| --- | --- | --- |
| [Startup](../../../src/beacon/version_source.rs) | Limit each read to five seconds. Pin documentation to the selected revision. Failed evidence cannot establish current support. | [API checks](../../../src/beacon/api_check.rs) |
| [Catalog](../../../src/catalog_pipeline/acquire.rs) | Require both network permissions, an approved immutable HTTPS source, no redirects, a timeout, a size bound and a matching digest. Stale fallback requires explicit permission and verification. | [Pipeline tests](../../../tests/catalog_pipeline.rs) |

Review unchanged request settings in source. Offline fixtures cover policy
and failure handling. They cannot demonstrate an actual TLS connection.
