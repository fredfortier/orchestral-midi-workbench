# Realize written trills with sampled articulations

Use the [music21 intake inventory](../../score-intake/references/source-markings.md)
to locate every trill, including those under slurs, on ties or near grace notes.
Match its exact source occurrence to the performed track, clip and arranger
start/end. List the principal, intended starting pitch, upper auxiliary, interval
in sounding semitones, preparation, termination and release. Read the surrounding
harmony and accidentals. A generic MusicXML trill sign does not mean a whole
step. Keep written preparations and endings distinct from the repeating body.

## Find the receiver by instrument family

Resolve the installed library and exact instrument in its `INSTRUMENT.md`.
Search the exact NKI or articulation inventory against the vendor patch list and
playing instructions. Update missing evidence through Instrument Intake before
assignment. Check both playable range and interval availability at the actual pitch.

Search the installed library's relative NKI paths first. Use terms such as
`trill`, `shake`, `HT-WT`, `semitone`, `whole tone`, and `hook`.
Then search the manual for any trill mode exposed inside a broader patch.
Confirm each candidate against the actual family, section, direction,
interval and playback instructions before choosing a receiver.

| Family | What to locate and verify |
| --- | --- |
| Bowed strings | Search the actual desk or section for Trills Orchestrator, HT/WT, half/whole step, hook, measured or accented/sforzando trills. Check whether the patch expects two held notes, an interval-specific held note, or another documented trigger. Confirm bow attack, duration and upper-note entry. |
| Woodwinds and brass | Search the exact instrument and ensemble for semitone/whole-tone trills, a combined interval selector or a dedicated trill mode. Verify the register, chromatic coverage, starting note and trigger type. Flutter tongue, tremolo and pitch bend are distinct effects. |
| Voice and choir | Search the exact register, vowel/syllable, library patch list and manual for a sampled trill or shake. Confirm the same syllable can be carried through the trill and its termination. A plain legato, vibrato toggle or another library's shake is insufficient evidence. |
| Keyboard, plucked and other instruments | Search for an instrument-specific trill or shake and establish whether its interval is fixed, playable or keyswitch-controlled. A tremolo or repetition on a single pitch has a different function. |

Use the exact appropriate patch when sampled realization is required. If the
instrument has no verified eligible patch, record the affected occurrences as
blocked. Preserve them while resolving the dependency. Do not count explicit
alternations on a regular patch as a completed sampled trill.

## Let the patch play the alternation

Allocate and verify a dedicated native articulation slot and note route. Retain
any documented shared CC handling. Replace only the repeating body of that
written occurrence with the trigger notes the exact patch requires.

- **One-note, fixed or selected interval.** Remove the generated alternating
  notes and extend the documented trigger pitch as one sustained gate across
  the trill body. Set any documented interval selector first. Preserve written
  preparations and terminations, clear the selector as required, and verify the
  transition back to the ordinary receiver.
- **Two-note triggered interval.** Use two held gates on the trill's channel.
  Enter the documented starting pitch first and introduce the other pitch at a
  verified offset. Use the release sequence and overlap the exact receiver
  requires. For Berlin Strings HT-WT Trills Orchestrator, the Capsule playing
  instructions require staggered note-ons and two held interval pitches.
  Simultaneous note-ons do not trigger the intended roll. Read the library's
  guide for its distinction between plain, measured and Hook variants.
- **Phrase or release-dependent articulation.** Use the exact trigger gesture
  published for that patch. Verify the consequence of note-off and any required
  tempo mode. Keep the next scored note clear of an unintended retrigger.

Compare the intended score occurrence, exact NKI, note channel, pitch sequence,
stagger and releases against native readback. Check every occurrence for stray
legato-channel alternation or missing triggers. Audition representative
occurrences for each exact patch, interval, entry and release, including the
shortest studied gesture and the return to the main articulation. Record
source location, arranger coordinates, trigger gates, receiver and evidence in
PERFORMANCE.md or its linked event map.
