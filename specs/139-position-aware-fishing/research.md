# S139 decision log, 2027-01-01

The [reader](../../src/game/observations/position.rs) bounds eligibility to
one second. The subscription checks current declarations independently.
Neither limit indicates fishing range. A timer sampling only the newest fact
could miss a return within a batch or count the same reading twice. Fold the
bounded queue in source order instead.

Use straight-line 3D distance from the original cast. A moving origin hides
gradual walks and accumulated path length counts jitter. Use a provisional
eight-unit radius to tolerate small steps in the synthetic trace. Three
outside measurements spanning half a second reject single jumps and short
bursts while fitting inside the one-second sample budget. Subtract both
endpoint uncertainties. These choices exercise a testable policy, with no
claim about an ESO interaction radius or a live cadence. Record real stationary
jitter, departures, reversals and timing under #351 before calibration.

The existing [controller](../../src/fishing/mod.rs) can cast directly on
FishingStopped, an unconfirmed cast timeout or focus recovery. A timer-only
veto misses those paths. End the request synchronously after confirmation,
without touching the ordinary scheduler or synthesizing a replacement event.
A fresh confirmation can establish a missing spot. A bite timeout cannot.

An explicit setting makes opting into the source independent from changing
Fishing behavior. Keep one manual as both online and bundled source.
