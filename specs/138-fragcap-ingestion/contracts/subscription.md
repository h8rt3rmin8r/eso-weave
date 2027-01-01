# Consumer boundary

Discover one active ESO Play descriptor v1. Accept only the documented numeric
loopback endpoint, owner and token reference. Never write to producer storage.
Authenticate a v2 subscription with context version 1, health, gaps, game
events and transactions. Do not request raw frames, feed or direction filters.

Use the first context on every join. Exclude rows below its next sequence
from current facts. Advance only by validated delivery cursors. A filtered
progress record consumes positions without indicating loss. Rejoining must
not resurrect evidence older than a known gap. Expiry requires a new baseline.
Reject wrong identities, malformed shapes and obsolete callbacks.

Waiting means no active handoff or a pending declaration. Catching up means
retained positions remain. Live requires eligible evidence. Show an unavailable
reason for incompatible, ambiguous, busy or unqualified sources. Do not show
tokens, coordinates or private identifiers. Opt-out is effective immediately.
