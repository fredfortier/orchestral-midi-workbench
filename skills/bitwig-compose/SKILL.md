---
name: bitwig-compose
description: Develop an orchestral piece across Bitwig workflows. Use for score-to-playable delivery, cue-led direction and mixing, sung phrases, composing a part in context, auditioning and applying a repair, appending a passage, or reading back a revised arrangement for analysis.
---

# Compose in Bitwig

Use the [workflow stories](references/workflow-stories.md) for cross-skill
handoffs, artifact ownership and readiness. For an isolated operation, go
directly to its owning skill.

| Requested result | Procedure |
| --- | --- |
| Convert and import a score with default playback, or place an existing Workbench rendition | [Default score import](../score-realization/references/default-import.md) |
| Admit and orchestrate a score, propose or apply cue-led expression, or realize sung phrases | [Score and performance](references/score-and-performance.md), including the orchestration checklist for a new rendition |
| Propose or revise articulations for a score, part or selected clip | [Score realization](../score-realization/SKILL.md), starting with articulation research and mapping |
| Compose a part against the arrangement or extend the piece | [Compose and revise](references/compose-and-revise.md) |
| Hear a passage, compare candidates, or audition and apply a repair | [Audition in context](references/audition.md) |
| Verify render delivery, make a waveform measurement, or diagnose a failed audio handoff | [Render and waveform verification](references/render-verification.md), within the [audition flow](references/audition.md) |
| Analyze the current native performance | [Read back the arrangement](references/readback.md) |

Start from the requested musical result and the intended saved project (or
the supplied score for new work). For a contextual request, resolve the
selected object and its owner through [exploration](../bitwig-explore/SKILL.md).
Carry the project path, qualified native paths, relevant arranger beat/range,
musical occurrence and preservation scope into the next owner. Refresh
operation-specific authority immediately before mutation. Resolve again if
the project, ownership, name, or placement changed.

For a musical defect reported at one location, identify and group its motif
through the movement. Revise the structural decision in `PERFORMANCE.md` before
applying a repair. Use [motivic diagnosis and repair](../score-realization/references/interpretation.md#diagnose-and-repair-a-motif-in-the-movement)
to establish recurrence, variant scope and verification.

Run only the stages needed for the result. Resume at the first missing proof.
For score-to-playable delivery, account for each required musical effect using
the [score and performance checks](references/score-and-performance.md#turn-the-score-into-a-playable-ensemble)
before calling the arrangement complete.
When an owner returns a refusal or an unknown outcome, use its readback and
reconciliation procedure before dependent edits. Continue independent work.
Use the [shared session actions](../bitwig-explore/references/session-actions.md)
for seek, audition, visibility, and Save. State which results have fresh native
readback, saved persistence, listening evidence and, where requested, actual
approval.
