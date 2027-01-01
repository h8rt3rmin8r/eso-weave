# ADR 0003 - Decoded local observations for built-in automations

Accepted on 2026-12-31 for [issue #344](https://github.com/h8rt3rmin8r/eso-weave/issues/344)
under [Principle V](../../../.specify/memory/constitution.md).

## Decision

Allow a player to opt into a local, read-only subscription to decoded ESO
observations from an independently running Fragcap producer. Weave decides
which observations apply and owns every in-game action.

```text
PixelBeacon -> pixel decoder  ----+
Local process and focus probes ---+-> current facts and ordered events
Fragcap -> future local adapter --+                |
                                                   v
                                      built-in automation
                                                   |
                                          named request
                                                   v
                                      owning controller -> local input
```

S137 defines the observation and request interfaces. It uses local sources
and simulated providers. It adds no Fragcap client, player setting or new
player-facing automation. The [integration epic](https://github.com/h8rt3rmin8r/eso-weave/issues/343)
tracks connection, translation, position-aware fishing and released-build
verification separately.

## Subscription lifecycle

With the preference off, perform no discovery or connection attempts. After
opt-in, discover a compatible feed at startup and as runs change. Either app
can start first. Validate the local owner, endpoint, credential reference and
protocol, authenticate and match the plugin, host, run and ESO process.
An ambiguous match leaves standalone operation intact.

Retry transient failures with bounded backoff away from the input hook and
pixel sampler. Distinguish waiting, catching up, live and unavailable. On
opt-out or shutdown, cancel the subscription and pending retries, reject late
callbacks and invalidate that source. Never launch or stop Fragcap or displace
another subscriber. Persist only the preference. Keep credentials and private
payloads out of logs.

## What can drive a decision

Join typed observations after decoding and before controller routing. Keep
the early local input checks. A fact describes current state, such as the
player's position. An event records one occurrence, such as a cast. Deliver
events once in source order with the facts available at that point.

For each fact, developers define equivalent sources, priority, acceptable
confidence and lifetime. Attribute each reading to its player, game session,
source run, order and observation time. Compare age on the worker clock using
the source's time basis. A delivery timestamp alone cannot prove freshness.
Standalone readings use the local session. Foreground status alone cannot
establish that an external reading describes the same player.

Choose the highest-priority eligible reading. If it expires or becomes invalid,
fall back automatically to the next equivalent reading for that player and
session. Otherwise report unknown. Speed cannot establish sprint mode. A valid
unchanged sample refreshes its own fact. A heartbeat cannot renew another
source. Neither fallback nor recovery creates an event.

Require a reliable boundary between retained history and live delivery. Reject
duplicates and out-of-order records. A gap or expired cursor invalidates the
affected evidence and cancels dependent work until a fresh baseline arrives.
Resume only within the same run. A replacement run discards the old cursor
even at the same address. A new game session clears prior facts and pending
actions. Recovery never replays missed triggers.

## Who acts

Register a built-in feature by stable ID, settings, required and optional
facts, event or timer interests and reset rules. A producer's conclusion may
inform a rule. Only a local feature can request a named operation from its
owner. Cancellation wins a conflict for the same operation. The owner retains
deadlines, cooldowns and retry history. Before a delayed press, recheck the
session, required facts, settings, deadline, bindings and
[local authorization gates](../../src/concepts/action-authorization.md).
Discard obsolete work and release any held output it owns.

Keeping rules downstream lets a new feature reuse observations and controller
operations without editing decoders. Sending commands through the feed would
duplicate input policy. Reusing retained HUD values or encounter history would
let stale observations drive live actions. The desktop never intercepts game
traffic, accesses game memory or sends commands into the addon. The existing
[local API and MCP service](../../src/reference/local-api-and-mcp.md) remains
an independent read-only service.

## Position examples for the future fishing feature

| Observation | Decision |
| --- | --- |
| A fresh position accompanies the first confirmed cast. | Record the original spot. Only sustained departure in the same continuous segment can cancel later automatic recasts. Position alone establishes neither a bite nor a cast. |
| Position becomes unavailable before a recast. | Skip the optional departure check. Keep the existing PixelBeacon reel, recast and retry deadlines. Actual beacon signal loss still disables Fishing. |
| An old position arrives just after reconnect. | Ignore it even if received now. It cannot move the spot, stop a recast or restart a stopped session. If continuity broke, wait for a newly confirmed cast with fresh position to establish a spot. |
