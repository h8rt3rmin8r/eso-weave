# Settings Reference

Open **File > Settings**. Changes are saved automatically after a short settle
period; there is no Save button. Exact labels below match the interface.

## Appearance

| Setting | Choices and default | Effect |
| --- | --- | --- |
| Theme | Dark (default), Light | Changes the application color scheme immediately |
| Always on Top | Off by default | Keeps the ESO Weave window above other windows immediately |
| Stale Retention (seconds) | 120; 0 through 999 | Keeps the last coherent player-state presentation visible after runtime, focus, or signal loss; 0 clears immediately |

HUD loss, cause changes, retention expiry, and recovery are recorded in logs;
no temporary freshness row shifts the gauges. Fresh coherent observations replace
retained values immediately. This
setting changes presentation only; current game evidence still blocks weaving,
Fishing, Auto Potion, and every other input-producing path at once.

## Combat Timing

| Setting | Default and accepted value | Effect |
| --- | --- | --- |
| Global Cooldown (ms) | 500; 0 through 60000 | Minimum interval between submitted weaves |
| Light Attack Delay (ms) | 50; 0 through 60000 | Gap before the skill for Light Attack and Block Casting |
| Heavy Attack Delay (ms) | 1000; 0 through 60000 | Heavy Attack hold before the skill |
| Bash Delay (ms) | 125; 0 through 60000 | Additional gap before the bash part of Bash Attack |
| Auto Timing from Weapon | Off | Replaces each known bar's Heavy Attack delay with its weapon preset |
| Adapt to Latency | Off | Adds a bounded latency allowance to Light Attack and Bash delays |
| Latency Factor | 0.25; finite 0 through 4 | Multiplies current latency before the allowance is rounded and capped at 300 ms |

When Auto Timing is off, the modal also shows separate back-bar Light Attack,
Heavy Attack, and Bash delays. The active bar selects the profile. Latency
adaptation adds its scaled allowance to Light Attack and Bash only, with a
300 ms cap.

## Fishing

| Setting | Default and accepted value | Effect |
| --- | --- | --- |
| Arm Timeout (ms) | 8000; 0 through 60000 | Maximum wait for cast confirmation |
| Reel Delay (ms) | 100; 0 through 60000 | Wait after a detected bite before reeling |
| Recast Delay (ms) | 3000; 0 through 60000 | Wait after a catch or timeout before recasting |
| Stop Recasts on Departure | Off | Stop Fishing when fresh [Fragcap](#fragcap) readings confirm that you left the original spot |
| Detected Interact Binding | Current ESO evidence; read-only | Chord generated for cast, reel, and recast actions; non-valid evidence blocks output |

All four Fishing controls apply live. The detected binding is read-only.
Changing a timing value or **Stop Recasts on Departure** while Fishing is
requested or active stops that session without sending another input. Start
Fishing again after the edit. Applying an unchanged form preserves the session.

You can save **Stop Recasts on Departure** even when the feed is off.
The check needs **Connect to Fragcap** and a current player position at a
confirmed cast. **Fishing can still recast during position loss.** See
[how departure works](../features/fishing.md#stop-recasts-on-departure).

## Addons and Game Readings

**Game Environment** selects Live or PTS for ordinary PixelBeacon lifecycle actions. **AddOns Folder Override** supplies an existing root when needed. Automatic data work discovers actual installed contexts independently; changing lifecycle selection does not relabel queued work or change the two application-wide preferences. One PixelBeacon package supplies beacon signals and automatic Catalog collection. File changes take effect at the next natural addon load. They do not turn on encounter recording.

The two direct controls below persist immediately, without Apply or confirmation. They remain visible but gray/inactive when no compatible combined package is available, retaining saved choices. Neither changes weaving, Fishing, Auto Potion or ESO's native logger. Native processing discovers supported sources and resumes durable progress automatically when eligible.

| Setting | Choices and default | Effect |
| --- | --- | --- |
| Disable Catalog maintenance | Unchecked by default | Stops desktop consumption/build/activation immediately; loaded Catalog Lua applies the persisted choice at its next natural load |
| Disable native encounter log processing | Unchecked by default | Independently requests stopping native desktop processing; retains history and progress |
| AddOns Folder Override | Blank by default; existing directory | Takes precedence over automatic AddOns discovery |
| Game Environment | Live (default), PTS | Selects the ESO environment directory |
| Block Size (px) | 2, 4, 8, 16 (default), 32 | Changes each overlay square and capture geometry |
| Color Tolerance | 2 by default; 0 through 255 | Permits bounded per-channel sample variation; layout metadata caps its effective tolerance at 15 |
| Fast Sample Interval (ms) | 100; 1 through 60000 | Polling while Fishing or interception is active; safety-authoritative interception caps it at 375 ms |
| Sample Interval While Idle (ms) | 1000; 1 through 60000 | Polling while no fast condition applies |

Changing Block Size redeploys only an exactly managed combined package while preserving its data preference. Updated Lua applies the size at its next natural addon load; the reader uses the configured geometry on its next start. An unmanaged PixelBeacon target has no lifecycle buttons, and
the redeploy writer refuses it without changing its contents. Color Tolerance
and both sample intervals apply to the running reader. A tolerance change closes
cached safety evidence until a fresh sample is decoded.

## Auto Potion

| Setting | Default and accepted value | Effect |
| --- | --- | --- |
| Watch Health (Threshold %) | Off, 35%; threshold 0 through 100 | Qualifies when fresh Health is at or below the threshold |
| Watch Magicka (Threshold %) | Off, 35%; threshold 0 through 100 | Qualifies when fresh Magicka is at or below the threshold |
| Watch Stamina (Threshold %) | Off, 35%; threshold 0 through 100 | Qualifies when fresh Stamina is at or below the threshold |
| Watch Ultimate (Threshold %) | Off, 35%; threshold 0 through 100 | Qualifies when exact current Ultimate divided by positive maximum Ultimate is at or below the threshold; unknown or zero-maximum evidence does not qualify |
| Detected Quickslot Binding | Current ESO evidence; read-only | Chord pressed for one eligible attempt; non-valid evidence blocks output |
| Minimum Retry Interval (ms) | 1500; 0 through 600000 | Floor between attempts, independent of observed cooldown |

The enabled watches use OR, not AND. Any one fresh enabled resource at or below
its own threshold can qualify after all earlier safety checks pass.
Health, Magicka, and Stamina use their decoded integer percentages. Ultimate
uses its exact `current / maximum` ratio without truncating an above-threshold
value into eligibility.

## Application Logging

These settings capture ESO Weave troubleshooting events. They do not turn on
encounter recording or ESO's native combat logs. For fight recordings, use
[Automatic Native Processing](../features/encounter-capture.md).

| Setting | Choices and default | Effect |
| --- | --- | --- |
| Log Level | OFF, ERROR, WARN, INFO (default), DEBUG, TRACE | Changes the global captured level immediately and persists it |
| Write Log to File | Off by default | Adds or removes the monthly file sink immediately |

The Application Log level selector controls this same persisted global capture level
for both the in-memory ring and optional file logging.

## Local API and MCP

**Local API and MCP Server** is off by default and starts or stops both
authenticated loopback transports together. While running, Settings shows the
current lifecycle state, HTTP and MCP endpoints, and **Copy Credential** for a
trusted local client. Connected clients can read live player state and query ESO
Weave application data, so enable it only for local clients you trust. See
[Local API and MCP](local-api-and-mcp.md) for discovery, authentication,
schemas, examples, limits, compatibility, and troubleshooting.

## Fragcap

On Windows, **Connect to Fragcap** lets ESO Weave read your position from a
compatible local ESO Play feed. This option defaults to off. Standard Fishing
works without it on Windows and Linux. You can leave the Local API and MCP
Server off.

1. Open **File > Settings > Fragcap** and turn on **Connect to Fragcap**.
   You do not need to enter an address or copy a token.
2. Start an ESO Play feed in Fragcap under the same Windows account.
   If Fragcap started first, ESO Weave finds the running feed. If ESO
   Weave started first, it detects the feed when it appears.
3. Enter the world in ESO with PixelBeacon active. Check **Feed Status**
   in the same settings section. To use the position for Fishing, also
   enable [Stop Recasts on Departure](#fishing).

**Feed Status** shows the current connection state.

- **Off** means ESO Weave does no discovery or subscription work.
- **Waiting** means ESO Weave is looking for a matching run or waiting for
  its first current position.
- **Catching up** means the connection is open while ESO Weave checks which
  observations are current. Retained history cannot trigger actions.
- **Live** means Weave has accepted a current self position for this
  active player. Expiry withdraws the reading even during silence.
- **Unavailable** includes the reason, such as a busy or incompatible host.
  A host can accept the subscription but lack a live declaration, a
  comparable clock or a matching ESO process. PixelBeacon still works.
  Linux currently supports standalone use and reports that local discovery
  is unavailable.

If the feed ends, ESO Weave looks for another run automatically. It checks
each run before accepting new readings. A reconnect cannot replay an old
cast. Turn **Connect to Fragcap** off to disconnect immediately and stop
looking. This leaves Fragcap, other viewers and your Fishing request alone.
For missing readings or connection errors, see
[Fragcap feed is unavailable](../getting-started/troubleshooting.md#fragcap-feed-is-unavailable).

## Keybindings

| Action | Default |
| --- | --- |
| Toggle Suspend | `F1` |
| Toggle Fishing | `F2` |
| Toggle Auto Potion | `F3` |

Supported choices are `1` through `5`, `E`, `R`, `X`, `Q`, Space, `F1`, `F2`,
and `F3`. A binding conflict is rejected and the previous assignment remains.
All bindings remain scoped to the focused ESO window. Combat bindings are
configured only in ESO and consumed from current PixelBeacon evidence. Legacy
combat entries in desktop settings are discarded and never become fallbacks.
Linux advertises every supported application binding and preserves unrelated
events from the selected physical devices.

## Main-window controls

Each Skills row has **Enabled**, **Weave**, **Override**, and **Delay (ms)**.
Enabled, selected weave type, and delay override persist. **Cooldown** is a
read-only observation. The System and State expanded preference, Application Log panel
height, and window geometry also persist. System and State defaults expanded.

The Running suspension, Fishing request, and Auto Potion request persist in
session state. Restored requests remain subject to all current runtime and
telemetry safety gates.

## Application timing

| Change | Saved | Current runtime effect |
| --- | --- | --- |
| Appearance, stale retention, bindings, weaving, Auto Potion, logging, AddOns override, environment | Yes | Applied to the relevant current application component |
| Fishing timing or Stop Recasts on Departure | Yes | Changing either turns Fishing off immediately |
| Connect to Fragcap | Yes | Starts or stops automatic discovery and subscription without changing the Fishing request |
| Detected Interact and Quickslot bindings | No | Read-only current ESO evidence; updates with PixelBeacon observations |
| Color Tolerance or sample intervals | Yes | Applied live at the next reader-worker iteration |
| Block Size | Yes | Managed addon redeploy is attempted; Lua uses it at the next natural addon load and the desktop reader at its next start |
| Window, disclosure, and log height | Yes | Applied immediately as layout state |

A **Settings saved** toast confirms persistence. It does not claim that staged
Block Size geometry is active. See
[Configuration and Session State](configuration.md) for file ownership and
recovery.
