# Bitwig segment export fails on ordinary orchestral projects

## Reproduction and impact

The active Vivaldi RV 621 project needs an export of movement I for comparison
with the Moros source score. The installed capture accepts a project, group, or
track path. It has no Arranger interval or multi-track selector. A clip request
is refused. Capturing the Score group returns
`java.io.IOException: JSON message exceeds socket limit` before MIDI 2.0 assembly.

The adapter and HTTP service cap a single JSON result at 16 MiB. The offline
pipeline has separate file, timing, loop, sampling, and event caps. The editor
snapshot is verbose because it carries complete editable sources and authority
on every read. A successful read of the two Largo bass clips used 1.78 MB of
compact JSON. Of 2,818 stored notes, 2,178 began outside those placements.
Repeated Operators and empty expression arrays accounted for roughly 62% of
the note JSON. Assembly under the controller CLI also refuses populated
receiver-specific CC and samples carried CC from the preceding sample rather
than evaluating the cut.

## History and intended repair

In the previous `MIDI2.0Workbench` checkout, `9e06281` raised the decoded
transport budget to 512 MiB. The plain JSON refactor `ca4c735` reduced it to
16 MiB by removing compression. The migration inherited that regression.
Initial export `f2387e8` already lacked segment and multi-track requests.
`9f549d9` repaired automation-only export and qualified both shared curves in
a zero-note fixture. Preserve that behavior and the documented Filter → Map
articulation and shared-channel convention.

Capture one Arranger interval and track set with native note, curve, routing,
and timing facts. Transport the scoped result in bounded chunks without a
total musical payload cap. Use one compact versioned capture format and put
offline MIDI 2.0 encoding and score reconstruction under `convert/`.
Independently verify native scope, decoded MIDI and CC, MusicXML schema, and
whole-movement music21 analysis. Record implementation decisions and proof below.

## Implementation

- Native capture resolves an Arranger interval and repeatable track/group
  selectors. It projects note and automation placement before serialization,
  carries held notes, retains neighboring control anchors, and stamps one
  revision receipt. The editor snapshot continues to govern write-back.
- Compact JSONL drops selection scaffolding and repeated disabled Operators,
  stores route and curve metadata once per observed owner/interval, and
  coalesces constant timing. The adapter, service, and CLI transfer bounded
  chunks as one result. Capture has no aggregate byte or event quota.
- `convert` owns MIDI 2.0 assembly. It uses the same portable model and
  encoder as score conversion, binds expression after standard route isolation
  within one encode, and retains shared and independent MIDI CC. At automation
  clip starts and ends, the applicable curve supplies the carried value.
  Embedded arrangement metadata groups playable routes into musical parts.
- The release candidate exposed two separate integration defects. Wire 78 used
  the wrong native accessor for the Arranger note-lane property. Wire 79 reuses
  the established property lookup. The original raw capture also contains four
  Nocturnal key-zero picking switches. The converter now reports pitches below
  MusicXML's octave range at admission and accepts a documented timed command
  on the exact editorial note. The four original events remain in the raw capture.
- The governing controller contract lives in
  [controller/ARCHITECTURE.md](crates/controller/ARCHITECTURE.md). `AGENTS.md`
  assigns ownership for repairs and includes listener and adapter redeployment
  in verification. The active Bitwig application and RV 621 project stayed open.

## Verification evidence

The results below record the original export qualification. Links to raw
evidence refer to files in that qualification workspace.

The original full `Score` group request, which failed above the old 16 MiB
frame limit, completed on wire 79 with **1,569,270 bytes**. The unfiltered
movement I request at **0–161.5** captured **188,135 bytes**, 1,425 note records,
and ten track/group owners. A live two-track cut at **122.625–124.5** began with
the carried cello and electric bass notes. Their native notes and controls came
from one observation per request. [Largo project evidence](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq>)

```sh
midi-bridge controller midi capture --from 0 --to 161.5 --output whole-movement.jsonl
convert interpreted.jsonl --to midi2 -o largo.midi2 --report largo-assembly.json
convert largo.midi2 --validate --report largo-validation.json
convert largo.midi2 --to mxl -o largo.mxl --report largo-notation.json
```

The editorial copy labels four documented Nocturnal Pick Alternate switches on
the recomposed bass, displayed channel 5, key 0. A packet reader independently
matched **1,421 Note Ons and 1,421 Note Offs** to their expected route, key and
tick. It evaluated **4,124 CC messages at 14 destinations** against the projected
linear or HOLD curves. Maximum normalized value error within one file tick of emitted packet clocks
was **0.0000253**. The maximum timing-sample error was **0.000000112 seconds**.
The MXL passed the MusicXML 4.0 XSD and music21 10.5.2 attack counts for all eight
parts. Maximum MXL endpoint difference was **0.010417 quarter-note beats**.
[Packet audit](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq/decoded-audit.json>) · [Music21 audit](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq/music21-audit.json>)

A synthetic adapter streamed **96,528,249 bytes in 369 chunks** through the
actual service and CLI in **1.29 seconds**, with byte-for-byte equality and
a CLI peak RSS of **21,432 KiB**. An interrupted transfer published nothing.
The converter compiled a **96,528,180-byte** fixture with 1,250,001 timing
records in **5.49 seconds**, at **43,804 KiB** peak RSS. These probes exercise
the scale limits at their respective boundaries. The live capture qualifies
the adapter with actual project material. [Service and CLI probe](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq/large-wire-probe.json>) · [Offline conversion probe](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq/large-offline-probe.json>)

**Forward and reverse regression.** The supplied Gino arrangement of
*The Thrill Is Gone* produced a valid, admissible MIDI 2.0 Clip File with
**4,328 performed pitched attacks** over **540 quarter-note beats**. Both
reverse paths passed the MusicXML schema independently. The companion-backed
round trip matched all **5,844 written pitched attacks**, with the same
pitches, onsets and durations by staff, across seven imported staves in music21. Standalone reconstruction carried the five pitched MIDI
routes and all 4,328 performed attacks. [B.B. King regression proof](/mnt/data/thrill-is-gone-conversion.QDiOb0/roundtrip-proof.json)

The segment walkthrough covers the 53 written source bars, includes nine
parser-checked TinyNotation excerpts, and locates the focal octave and phrasing
proposals. [Largo bass analysis](</home/user/Shared/Music/Bitwig/Projects/Vivaldi RV 621 - Stabat Mater/evidence/largo-segment-export.hWgxPq/Largo bass analysis.md>)

The final Rust workspace passed **243 tests**, format and strict Clippy checks.
The production adapter and Maven harness passed verification. The documented
offline XSD command also passed against the final Largo export.

## Format bounds

The standard Clip File has 16 UMP groups by 16 channels. Only actual independent
and isolation routes consume these addresses. The export reports an exhausted
address space rather than dropping or collapsing independent controller streams.
The XML source intake parser retains its separate foreign-archive safeguards.
Curved or randomized controller shapes carry an explicit approximation, and
plug-in parameters without an established MIDI equivalent are retained as
musical residuals.
