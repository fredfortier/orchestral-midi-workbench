# Audition in context

First determine which results the user asks for: a render, a quantitative
acoustic check, a listening judgment, or a combination. The same passage can
have different completion states for those results. Default to a native
render for an Arranger audition unless the request specifies live playback.

```text
Resolve project, passage, source and musical question
  -> rendered audition, export or waveform check: native export -> verify WAV
  -> live playback explicitly requested: qualified transport -> verify playback
  -> acoustic claim: define criterion -> measure -> report pass/fail/inconclusive
  -> listening claim: deliver audio to listener -> confirm delivery -> report what was heard
       failed handoff: report the attempt -> diagnose -> try an applicable supported route
       no working route: leave listening incomplete -> finish independent measurements
  -> restore temporary state -> verify restoration -> report each result
```

Use [render and waveform verification](render-verification.md) for WAV
validation, measurable acceptance criteria, audio delivery, and failure
handling. Use it when the user asks whether a performance sounds as intended,
including when the intended result can be tested from the waveform.

Resolve the user's listening question, intended subject and comparison scope
through [exploration](../../bitwig-explore/SKILL.md). Read the relevant track,
clip, routing and automation from the current project. Use the score, cues or
PERFORMANCE.md when they explain the musical function. Choose a passage where
the difference matters. A candidate may need both an exposed entrance and a
passage in which it supports another part.

| Context | Audition route |
| --- | --- |
| An existing Arranger passage, track, or mix | Use [native export](../../bitwig-explore/references/audio-export.md) for a rendered audition or measurable comparison. For live audition, use [qualified session actions](../../bitwig-explore/references/session-actions.md) and verify audio delivery separately from transport. A listening-only request needs no new devices or clips. |
| Alternatives already present in the project | Use the existing alternate tracks, clips, or receiver choices that the user has put in scope. Select or switch through qualified session actions. When the comparison uses an existing Instrument Selector, use the [manual choice procedure](../../bitwig-explore/references/session-actions.md#audition-an-existing-manual-selector). |
| A new musical candidate needs a temporary playing surface | Use the destination the user requested or an existing safe surface suited to the layout. For a Launcher prototype, resolve the exact track and scene, use native `launcher read` for an empty slot, and send creation or editing to [bitwig-edit](../../bitwig-edit/SKILL.md). Independently reread it, audition via session actions, then return the track to Arrangement. For an authorized in-place Arranger experiment, [checkpoint the saved project](../../score-intake/references/project-layout.md#experimental-project-backups), retain complete original content, and use the owning edit operation. |

Treat the selector and Launcher as options. When a candidate needs a receiver
assignment or new musical content, invoke its owning skill only within the
authorized scope. If the live layout cannot support the requested comparison,
report the affected candidate and continue with the available ones.

For a comparison, hold source notes, passage, receiver, mixer context, and
export options fixed wherever they are outside the variable under test.
For a proposed musical repair, take the criterion and occurrence group from
the [motivic decision](../../score-realization/references/interpretation.md#diagnose-and-repair-a-motif-in-the-movement)
in `PERFORMANCE.md`. Test the reported passage and a corresponding occurrence
when present, plus a contrasting variant where the motif changes musical role.
Check the ensemble handoff and section contour before transfer. Record which
occurrence groups the evidence supports and which still need comparison under
the same motivic entry. Keep a local trial linked to the whole-movement decision.
Preserve native renders. Use an isolated stem for attack, decay, or a
receiver claim, and the master for ensemble placement. Measure the original
levels when gain is the question. Use separately labeled, level-matched copies
to judge timbre or phrasing when loudness could bias the comparison. Report
what was heard, what was measured, and the scope of each result.

If an attack or transition varies between unchanged renders, repeat the
baseline and the candidate with matched export settings. Compare the spread
within each version before attributing a difference to articulation or
expression. Verify the affected motif in the saved delivery render before
qualifying a repeatability claim from a short audition.

For a temporary comparison, restore the previous playing source and any
temporary changes you made, then verify them. Apply a candidate only when the
user approves or delegates application. When a repair transfers to other
occurrences, qualify them by musical function, score markings and native
notes. Include transpositions or variants that serve the same function.
Preserve adjacent figures and unrelated shared-source aliases. Send exact
Arranger clip paths and approved changes to editing. For a Launcher transfer,
align beat coordinates and compare native readback directly with the approved
candidate, including numeric values. Save and verify when delivery calls for it.
