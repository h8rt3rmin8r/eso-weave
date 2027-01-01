# S139 data model

- Fishing preference `stop_on_departure` is an independent boolean, false
  by default. It grants no permission to discover or connect to a host.
- The controller owns a request lifetime, confirmed casts, timing, stop reason
  and restart. A focus pause can retain a request. Stopping it cancels timers.
- A comparable position has a session, source generation, uninterrupted
  segment, measurement order, coordinates and capture time with uncertainty.
  Reject any break across player, feed, definition or connection.
- A spot and its outside streak live only in memory. Store the anchor, the
  last consumed order and the first outside time plus a bounded count. There
  is no location history, UI coordinate or log payload.
