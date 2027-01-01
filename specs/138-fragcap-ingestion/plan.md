# S138 implementation plan

Start from merged S137 on 2027-01-01. Follow [the specification](spec.md)
and [contract](contracts/subscription.md).

## Constitution check

I. #346 and #347 have scenarios, checklists, tasks and a blocking analysis.
II. No input, hook, addon lifecycle or shared storage change. Keep existing tests.
III. Begin with failing contracts and use loopback fixtures, a controlled
clock and mock observations. IV. Run foreground formatting, strict all-target
Clippy and the complete locked test suite before committing.
V. Only a read-only local subscription to interpreted observations. One
persisted preference, no producer control, no external action authority.
Windows 10/11 x64 is the discovery target supported by the upstream descriptor.
Linux x64 retains standalone operation and an explicit unavailable reason.

## Decisions

Use a cancellable worker on its own Tokio runtime. Avoid per-poll subprocesses,
foreground waits and an extension of the inbound API. Use a WebSocket library
with the existing Tokio stack and no TLS or remote dialing. Keep a bounded
handoff with generation invalidation. Use the existing reader's monotonic
clock at the join to shared observations. Keep provider progress and local
fact order independent. Preserve exact metadata using bounded values.

Test alongside an independent viewer, then run repository and documentation
checks. No release or game operation. See [verification](verification.md).
