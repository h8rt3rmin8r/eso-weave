# Internal contract

- Publish current decoded observations with increasing order inside the active run. Reject historical and out-of-order evidence. Never interpret remote data as input commands.
- Advance only refreshed facts. Evaluate freshness on reads even during silence. Return the highest ranked eligible equivalent reading for this session or unknown.
- Deliver one-time events in order. Source selection alone produces no event. Do not enqueue missed triggers after eligibility returns.
- A developer registers a stable identifier and declares interests. A feature can ask the owner to honor or cancel a pending recast. The controller remains the sole writer of the corresponding game action. Cancellation wins conflicts for the same operation.
- Recheck required evidence and controller gates before output. Missing optional evidence cannot affect a valid base action. Release prior holds when authorization closes.

## Adding a built-in

1. Keep feature settings and private state in a Rust type implementing
   [Automation](../../../src/automation.rs). Declare one stable ID and the
   required and optional fact kinds. Select the pulses or timer ticks it needs.
2. Read declared facts through `View::get`. A timer runs on the existing reader
   tick. An event runs at its position in the sample. Treat a change of source
   as a baseline. Reset private state in `reset` and keep the decision bounded.
3. Register the feature on `ReaderPipeline::features` at worker initialization
   with its enabled preference. S137 registers features only in tests. The
   [handover probe](../../../tests/provider_handover.rs) shows the complete path.
4. Return a named request with an inclusive deadline or return no request.
   The two initial operations honor or cancel an existing unsent timed recast.
   The registry pairs it with the controller's operation ID. Cancellation
   wins regardless of registration order. A new feature reusing these operations
   needs no change to the decoder or dispatch. A new operation needs a typed
   request and the corresponding owner method and tests.

A missing fact invalidates only dependent proposals. Controller-owned base
actions still follow their own gates. Immediate casts and retries after an
unconfirmed cast remain controller paths. Issue #349 must cover those paths
when it adds departure policy. Binding checks and physical output stay local.
