# Worker state

One active game identity scopes facts and pending requests. Each source has a run
and ordered cursor. Retain current evidence per fact and source, never a backlog
of executable events. A reading has an observation time on the worker clock and
confidence. A rule chooses equivalent providers and lifetime for one meaning.
Unavailability is explicit. Replacing the session clears previous evidence.

An event is consumed once with the view at its position. A feature owns settings
and private state. Its request identifies a controller operation, a validity
window and the evidence it depends on. Discard expired work. Existing controllers
retain cooldown, retry, deadline and output ownership.
