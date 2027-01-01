# Fishing

The setting historically called **Interact Key** is also the use or action
binding. Fishing reads its current keyboard or mouse chord from ESO and never
keeps a separate fallback.

Fishing casts, waits for a bite, reels in and recasts. The hotkey performs
the first cast. Do not cast manually before starting the routine.

**Moving away does not stop standard Fishing.** Press `F2` or use the Fishing
toggle to stop. On Windows, you can also
[stop recasts on departure](#stop-recasts-on-departure) with a compatible
Fragcap feed.

## Before starting

- Select bait in ESO. Without bait, the cast is not confirmed and fishing stops
  after the arm timeout.
- Install the current PixelBeacon from System and State and enable it in ESO.
- If ESO marks the addon out of date, update the managed package; new code takes effect at the next natural addon load.
- Keep the PixelBeacon overlay visible and the ESO window focused.
- Face a fishing hole until the interact prompt appears.

Press `F2`, or use the Fishing toggle, to cast and start. Press it again to stop.
If ESO Weave is suspended, enabling Fishing retains the request but sends no
cast. Resume also sends nothing. Face the fishing hole and make a fresh manual
cast, or turn Fishing off and on after resuming, to recover deliberately.

On Linux, the virtual device advertises the complete portable native-control set
before interception begins.

## Stop Recasts on Departure

1. On Windows, [connect to Fragcap](../reference/settings.md#fragcap)
   and check that **Feed Status** shows **Live**.
2. Open **File > Settings > Fishing** and turn on **Stop Recasts on Departure**.
   Both options default to off. Changing this Fishing setting ends any
   current request, so set it before you start.
3. Face the fishing hole and start Fishing. The first cast that PixelBeacon
   confirms with a fresh position marks your spot. Turning in place, waiting
   again after a bite timeout and subsequent casts leave that spot fixed.

When ESO Weave confirms departure, it stops Fishing and shows
**Idle (left fishing spot)**. This cancels pending work, including an
immediate recast, a delayed recast or a retry after an unconfirmed cast.
Closing a menu, returning to the spot, restoring focus or reconnecting the
feed cannot restart it. To start again, face a fishing hole and press
`F2` or turn Fishing on.

**Fishing can still recast while position is unavailable.** If readings
stop or expire before departure is confirmed, the usual PixelBeacon reel,
recast and retry times still apply. The check starts counting from zero
when readings return. ESO Weave keeps the original spot only if it can
confirm the same player, run and continuous movement segment. Otherwise,
it waits for a new cast confirmed with fresh position. A late reading or
a reconnect cannot mark a spot or send Interact. Losing the PixelBeacon
signal itself still stops Fishing.

### How ESO Weave recognizes departure

ESO Weave measures straight-line distance from the original spot in three
dimensions. Walking gradually away counts. Small movements back and forth
do not add up. A position must be at most one second old, including clock
uncertainty. Departure requires **three or more consecutive readings more
than 8 map units away**, spanning at least **500 ms** after subtracting
the timing uncertainty at both ends. A reading at exactly 8 units or
closer breaks the streak. Rechecking one reading never counts twice.

For example, three readings at 9 units over 600 ms with 50 ms of uncertainty
at each end meet the time limit. Distances of 9, 8 and 10 units over the
same period do not. These provisional limits let synthetic tests cover
small movements, a single jump and brief excursions. The actual fishing
range, normal variation and delivery delay in ESO still need measurement.
Position alone cannot tell which way you face or identify a bite or catch.

## Status meanings

| Status | Meaning |
| --- | --- |
| Casting | The cast was sent and awaits PixelBeacon confirmation |
| Fishing (waiting for a bite) | A cast is active |
| Reeling in | A bite was observed |
| Recasting | Another cast is pending or waiting for confirmation |
| Idle | Fishing is off |
| Idle (left fishing spot) | Departure was confirmed. Face a fishing hole and start Fishing again |
| Idle (no cast detected) | PixelBeacon never confirmed the cast |
| Idle (signal lost) | The beacon heartbeat disappeared |
| Idle (game not active) | ESO exited |
| Idle (game not focused) | ESO lost keyboard focus |
| Idle (suspended) | ESO Weave is suspended; the request is retained but no input is pending |
| Idle (player unavailable) | Alive is not authoritatively observed |
| Idle (world unavailable) | World State is loading or Unknown |
| Idle (travel pending) | A recall or jump is pending or cannot be ruled out |
| Idle (settings changed) | Fishing settings changed; start Fishing explicitly to use them |
| Idle (Interact binding unavailable) | Interact evidence is unavailable, unbound, conflicting, unsupported, or changed after admission; repair the binding in ESO and restore fresh PixelBeacon evidence |

The request is retained through game inactivity, focus loss, and life, world, or
travel safety cancellation, but no generated input is retained for replay. After
game inactivity or focus loss, returning to an active, focused, and otherwise safe
game automatically starts a fresh cast. After a life, world, or travel safety
cancellation, face the fishing hole and make a fresh manual cast (or toggle
Fishing off and on) once safe evidence returns. Signal loss clears the request;
restore the heartbeat and start again. **Idle (no cast detected)** also clears the
request and requires a new start after checking bait and alignment.

Entering suspension cancels any cast-confirmation, reel, recast, or timeout
deadline and retains the request. Leaving suspension never emits or restores the
cancelled action. A fresh manual cast or an off-on Fishing toggle is required
after the other safety gates permit output.

Dead, Unknown, and all three Recovering paths cancel the current Fishing
deadline without replay. Life becoming Alive emits no Fishing input and does not
restore the cancelled timer. The reader requires a later fresh cast observation
after death recovery.

## State and safety behavior

The controller advances only on events and clock ticks. It never blocks a
worker and never sends input after losing the beacon. PixelBeacon supplies
`Heartbeat`, `FishingStarted`, `BiteDetected`, `FishingStopped` and
`SignalLost`. The optional position check can end a request. It cannot
send input or replace PixelBeacon.

After start, the controller sends the current validated Interact chord once and waits up to
`arm_timeout_ms` (8000 ms by default) for a cast. A bite schedules the reel after
`reel_delay_ms` (100 ms), then the next cast after `recast_delay_ms` (3000 ms).
All three timing values are configurable in Settings and apply to the running
controller. The detected Interact row is read-only. A changed Fishing configuration stops requested or
active work without emitting another interact, clears its pending deadline, and
shows **Idle (settings changed)**. Start Fishing explicitly to use the new
configuration. An identical settings application preserves the current state.

If a native game menu opens, autonomous reel and recast actions are deferred
until gameplay resumes. An initial cast also waits for Gameplay. A confirmed departure
cancels the request even while the menu is open.

Binding replacement and signal loss invalidate scheduled work before a later
primary press. Missing or ambiguous authority never falls back to `E`. Generated
modifiers are balanced without releasing modifiers held by the operator.

PixelBeacon recognizes an active cast from `GetInteractionType()` and recognizes
the bite only from bait consumption while a cast is active. The standing reel-in
prompt is not a bite signal, and `EVENT_CLIENT_INTERACT_RESULT` is an error-alert
channel rather than a successful-cast signal.

If fishing returns to Idle within a few seconds, confirm bait, addon status,
overlay visibility, ESO focus, and that the routine was started while aimed at
the fishing hole.

For a state-by-state recovery path, see
[Fishing returns to Idle](../getting-started/troubleshooting.md#fishing-returns-to-idle).

## Checking a released build

The online manual and **Help > Documentation** in the matching build share
these instructions. A synthetic feed can check the rule and input schedule.
Use the [installed and live checklist in #351](https://github.com/h8rt3rmin8r/eso-weave/issues/351)
to check which released combinations have been verified.

1. Record the operating system and exact ESO Weave build and package.
   For connected checks, include Fragcap, host, plugin and ESO versions
   and links to the releases. Record Windows and Linux standalone results
   separately. Mark unsupported or missing combinations as unavailable.
2. On a compatible Windows setup, try both startup orders, a second viewer,
   disconnect, reconnect, a replacement run, opt-out and clean shutdown.
   Confirm that ESO Weave leaves Fragcap and the other viewer running.
3. With the player operating ESO, measure how often samples arrive, how
   much a stationary position varies and how long delivery takes. Turn in
   place, walk away, return and move just before the interaction ends.
4. Compare Interact counts and times while stationary, after departure and
   during position loss. Check for extra presses on recovery. Record each
   expected and observed result as passed, failed or unavailable. Link
   failures to an issue and recheck the corrected release. Omit credentials,
   coordinates, raw feed records and identifying gameplay details.
