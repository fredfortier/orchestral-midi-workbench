# Interpret a captured export

Read the capture as newline-delimited JSON records, in order. A `header`
identifies the project revision, requested scope and actual interval. A `track`
carries receiver slots and observed stock Filter/Map settings. Its `note`
records use `data: [onset, end, channel, key, velocity, releaseVelocity]` in
rebased quarter-note beats with zero-based MIDI channels. A `curve` identifies
its track, lane, target and active bounds. Its following `point` records use
`data: [beat, value, linear, curvature?, spread?]`. Control curves may carry
neighboring source points to evaluate cut boundaries. `timing` records carry
native beat, relative seconds and meter. A matching `end` closes the observation.

Use capture unchanged for ordinary conversion. MIDI CC tracks, channels and
native target addresses govern conversion. The shared-control channel is
displayed as 1. Receiver-specific controls retain independent routes and the
converter groups those routes under the captured musical track. Review the
assembly report for the channel-to-route map and approximations. Track
automation applies outside clip coverage. Clip automation applies within its
placement and restores the underlying curve when that placement ends.

A parameter curve needs explicit evidence of its musical function, units,
polarity and receiver assignment before translating it to MIDI CC. For an
established mapping, edit the relevant `curve.target` and following points in a
copy, preserve record order, and keep a concise decision with the export
evidence. CC values use 0–1 normalized units. Interpreting native cube-root gain
as M2-113 squared MIDI Volume requires `x^(3/2)`. An unresolved parameter
travels as a musical residual. Equal labels do not establish identical control.

Articulation labels use the Workbench vocabulary. A slot label beginning with
`[lyrics lang=la reset=20] et in ter-ra pax` describes a phrase with an
optional command key. An established label can be edited in an editorial
copy. Retain the capture with native labels and state the change in the
evidence. Lyrics without alignment remain timed remarks.

A documented patch switch can be declared with a nonempty `command` description
on its exact note record in the editorial copy. The converter retains its
key, timing, source channel and velocities as a timed command outside engraved
pitch. Use the receiver map and exact track/channel/key to establish the meaning.
