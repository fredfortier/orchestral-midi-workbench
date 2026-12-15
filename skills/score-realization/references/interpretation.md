# Interpret before encoding

Read the complete musical texture, not only the opening or a note-count summary.
Use the score rendering/edition when notation is ambiguous. Preserve provenance
for part, voice, source note and performed repeat occurrence.

```text
SOURCE: authored notation / text / pitch / articulation / dynamics
INTENT: chosen attack / connection / release / contour, with musical reason
RECIPE: documented patch + required controls that can realize that intent
```

Unmarked notation does not mean sustain sampling; short values do not prove
staccato/spiccato. Do not impose a minimum patch count or apply one gate percentage
to all parts. Identify connected line, separate attacks, repeated pulse, held
harmony, entrances and cadences. Slurs, ties, sampled legato and portamento are
different. Phrases cross barlines; do not reset legato, lyrics or dynamics there.

## Diagnose and repair a motif in the movement

Use a reported timestamp, measure or note to locate an example of the defect.
Identify the motif, phrase or supporting figure by its musical function and by
the features that make it recognizable, such as rhythm, contour, interval
pattern or imitation. Describe how its attack, body, connection, release,
dynamic direction or handoff fails in the texture. Read the neighboring voices
and the approach to and exit from the gesture.

Trace the motif through the movement before proposing the repair. Group literal
repeats, transpositions, rhythmic or interval variants, octave and unison
doublings, and returns in a different register or harmonic role. Give each
group an explicit lead, counterline and support relationship. Check the actual
recurrences and account for each group as affected, differently treated,
already serving its role, or pending evidence. Follow written and performed
repeats separately when comparing them. For a unique gesture, explain its
function in the phrase and its relation to the surrounding material.

Revise the motivic and phrase direction in `PERFORMANCE.md` before changing
notes, controllers, receiver bindings or mixer values. Update the existing
motivic entry or structural map linked from that document. State what the gesture
should sound like, how its dynamic contour serves the section's arrival, which
occurrences share a treatment, and what changes for each variant. Use the
score, work-specific scholarship when applicable, and a score-aligned reference
to ground the decision. Record the user's stated articulation or body default
as a project direction and justify departures by notation and function. Give
the score and performed locations for each group and an audible criterion for
the change. Keep the shared musical instruction under one motif or phrase entry
and attach each variant's treatment there. Link bounded edits and auditions back
to that entry. If a change applies at only one occurrence, record the musical
reason for the exception and the decision or open question for every related
group. A diagnosis-only request can return the same structural findings without
changing the project.

Test a representative gesture and the voices that affect it. Verify a handoff
or altered return where the role changes. Transfer the verified treatment only
to the equivalent group, preserving the written markings and independent
curves in each occurrence. When the group has separated entries, verify their
[controller values between passages](../../bitwig-edit/references/automation-edits.md)
before transfer. Verify the repair at the reported instance, representative
recurrences and any changed-role boundary. Record the outcome for every
occurrence group and verify section contrast against the full-movement hierarchy.
If the audition changes the diagnosis, update the shared direction and the
affected variants before another trial. A failed check at one return can reveal
a different orchestral role or a limit in the shared treatment.

## Research and map articulations

For a written trill, follow the [sampled trill procedure](trills.md) for
instrument-family discovery, exact note-trigger encoding, and playback checks.

Complete this review before recommending an articulation patch or encoding its
routing or note changes. For revisions, start with the [motivic diagnosis and
repair](#diagnose-and-repair-a-motif-in-the-movement).

For MusicXML or MXL, require the [music21 intake inventory](../../score-intake/references/source-markings.md)
near the top of PERFORMANCE.md. For an older project, fill it from the original
source before a new articulation plan. Link each written marking family to its
performed locations and receiver behavior. Infer unmarked bowing, breaths and
sung melismas from melodic motion, rhythm, harmony, text and comparative
evidence. Record those inferences as editorial decisions. Where the receiver
lacks a notation-specific control, specify the note, timing or curve changes
that produce the effect and how to verify them.

1. **Resolve the occurrences.** Identify the edition or score source, part and
   voice, and complete requested range. For native material, identify the actual
   track and clip owner and reconcile written locations with performed
   occurrences. Distinguish an Arranger clip from a Launcher clip, a selected
   subset from a whole clip, and shared-staff lines from doublings or export
   duplicates. Read slurs, ties, rests, ornament and articulation marks, and
   repeated attacks in the complete gesture, including neighboring notes.
   Check directions that continue beyond their first example.
   Where a parsed marking or voice assignment is uncertain, inspect the original
   notation or a suitable edition and identify the source used. When the score
   is unavailable, report what the native notes establish and leave score
   markings unverified.
2. **Research the consequential choices.** Use the [musicology research
   procedure](../../performance-cues/references/musicology-research.md) to seek
   work- and passage-specific analysis or critical commentary. If it leaves the
   technique open, check applicable period, instrument or vocal practice.
   Cite the source and exact location and state the inference it supports. When
   an available recording is specified as a reference, align its performed
   form to the score and cite timestamps for the relevant contrasts. Describe
   the audible attack, connection and release. Attribute a physical technique
   only if the evidence can identify it. Record gaps or conflicting evidence
   and make a reasoned provisional choice when the sources leave room.
3. **Choose the sound, then the receiver.** Describe the intended attack,
   connection, body and release in playing terms. Use [instrument
   selection](instrument-selection.md) to compare eligible installed variants
   against that intent. Read their exact entries in `INSTRUMENT.md` and the
   applicable manual sections when the choice depends on a specific behavior.
   Check register, retriggering, transitions, release, dynamics control and
   other behavior relevant to the passage. Cite what distinguishes the chosen
   variant from plausible alternatives. Qualify a filename-only candidate as
   unverified. If acoustic checking is in scope, use the [matched audition
   procedure](../../bitwig-compose/references/audition.md) at the passage's
   register and pulse, including the relevant transition or release.
4. **Return the articulation map.** For each gesture, give the score location
   and performed occurrence, observed notation, cited evidence or its limit,
   intended sound, exact relative NKI, displayed Bitwig note channel and
   Kontakt input, and verification status. Label proposed routing, measured
   behavior and editorial gate or control targets explicitly. Group equivalent
   occurrences where they share the rationale and binding. For a complete
   rendition or full-clip review, account for every performed note and
   intentional omission. Return the map for a proposal or record it in the
   realization evidence linked from `PERFORMANCE.md`. Use the owning edit
   and setup workflows when implementation is requested.

Keep attack weight, sustained timbre, dynamics, expression, vibrato, tuning
and release distinct. Patch changes may change the dynamics control law.
Select documented stock behavior that fits the rendition. Setup assigns and
loads the exact patch with its stock settings. Apply the [audition
procedure](../../bitwig-compose/references/audition.md) for acoustic
verification. Measurements establish only the tested acoustic properties.
Requested listening requires separate listening evidence.

## Check the performed mapping

Review register/transposition, simultaneous lines, same-key overlap, tied notes,
articulation transitions, tails and final cutoff. Never shorten ties to accommodate
a monophonic patch. Preserve independent control histories; channel sharing must
agree over the complete overlap, not only at attacks. For continuo, figures and
voice-leading require actual harmonic interpretation; sounding pitch classes do
not constitute a continuo realization. Do not add unrequested notes or doubles.

When compiling, use the supported `passages` assertions to check the map's
track, instrument and note coverage independently of the routing rules.
Source prefixes use actual converter identities. Inspect adjacent notes
and every receiver switch on both sides of its boundary. Verify the exact
channel and slot even where multiple slots share a patch. See
[rendition inputs](conversion.md#rendition-inputs).

Authored dynamic curves need explicit supported rendering rules. The converter
does not invent smoothing, breaths, bowing or phrase contours. Store unsupported
requirements and accepted losses in PERFORMANCE.md. A conversion pass establishes
encoding, not musical taste. Requested [audition
comparisons](../../bitwig-compose/references/audition.md) use exact owners
resolved through exploration. Research of the global performance arc
belongs to performance-cues.

For revisions, compare the actual project with the last rendition before replacing
anything. Preserve intentional native changes in pitch, timing, articulation,
dynamics, tempo and mix; reconcile their relation to score and executable inputs.

## Translate an expressive direction into receiver behavior

Use the cue's score event, occurrence, named lines and audible criterion where a
researched direction exists. For a score before native placement, take the
equivalent anchors from the score and intended performed form. Return ambiguous
musical meaning to its owner. Resolve feasibility through the exact patch and
articulation, informed by the documented control law and any applicable patch
tests.

For each affected binding, specify the attack or within-note change, the parts
that need independent shaping, and the initial state, anchors and release that
will make the gesture audible. Name the supported control, its units and the
applicable note or control-channel route. Follow the shared
[dynamics and expression procedure](../../bitwig-edit/references/dynamics-and-expression.md#apply-the-distinction)
for velocity, sampled intensity and independent expression. Receiver capability
governs the choice of control. Mark numeric targets as editorial unless they
describe documented bounds or measured response. Group equivalent gestures when
they share a purpose, binding and intended behavior. Keep different occurrences
distinct when the return calls for a different treatment.

Record this translation in the existing binding and curve-anchor sections of
`PERFORMANCE.md` for a rendition. A proposal can describe the same choices
without encoding them. When applying to the generated rendition, verify the
decoded and native values, alignment and routing against the intended gesture.
For an authorized native-only revision, hand the scoped plan to
[Bitwig Edit](../../bitwig-edit/SKILL.md) and use its readback checks. If the
scope includes acoustic verification, carry the cue's criterion into a
representative ensemble comparison. A matched stem can establish a receiver's
response, while hearing the intended hierarchy requires the relevant parts
together. Keep unsupported effects pending and report the acoustic evidence
actually obtained.
