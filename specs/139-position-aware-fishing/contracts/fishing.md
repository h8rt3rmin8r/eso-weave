# Internal contract

1. Only a player request with the separate preference on is eligible.
   Before automatic output the worker applies current positions in order.
   It never runs feature logic on the input hook or under the inbox lock.
2. The controller reports an actual cast confirmation at the PixelBeacon
   edge. Bind a fresh position then or wait for another genuine confirmation.
   A new session, source break or incomparable observation retires the spot.
3. A continuous series strictly outside 8 units needs three distinct samples
   and at least 500 ms of guaranteed elapsed source time. No polling votes.
4. The only new controller operation ends the current request for departure.
   It cannot arm, emit, replay, or enable anything. Reject stale work.
   Existing pending recast requests and cancellation priority remain intact.
5. Leaving the feed, reconnecting or receiving an advisory cannot start a
   cast. Waiting for evidence never delays standalone behavior.
