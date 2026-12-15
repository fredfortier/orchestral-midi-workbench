---
name: instrument-intake
description: Initialize an installed Kontakt library with verified one-time batch resave and an evidence-backed INSTRUMENT.md from manuals and actual patch inventory. Revalidate receipts to avoid unnecessary resaves. Does not select instruments for a piece or assign receivers in Bitwig.
---

# Instrument intake

Produce INSTRUMENT.md at the
requested sample-library root, usable by realization and setup. A library is the
documentation unit; a patch is an entry, not automatically its own document.

For a documentation-only request, review the requested manuals/patches, preserve
processing eligibility and receipts, and return without invoking batch resave.

Resolve library -> [review processing coverage](references/batch-resave.md) ->
completed: reuse; missing: back up and initialize once;
failed/partial/unknown attempt: reconcile original operation before further writes.
Then document capabilities. Read that reference before any preprocessing command
or readiness claim; it owns supported execution, tool gaps and the INSTRUMENT.md
processing marker.

When called by kontakt-setup, preserve the caller's exact PERFORMANCE.md bindings
and return to that caller after initialization. Do not choose patches, channels
or tracks. Reuse matching documentation and retained sources; research only gaps
affecting the requested patches. Capability review may cover a subset, but the
existing resave operation processes the complete top-level library folder. State
that processing scope before mutation; do not imply a subset resave is available.

Patch identity is solely the NKI relative path beneath `INSTRUMENTS_ROOT_DIR`. Resaving
does not change a patch's identity when its relative path is unchanged.

1. Resolve the actual root under configured INSTRUMENTS_ROOT_DIR and read its local
   instructions and existing documentation. Inventory actual .nki files with
   relative paths; distinguish edition/version, player requirements and resource
   roots. Search the directory for manuals, articulation guides and preset docs
   before searching remotely. Source NKI writes are confined to the verified
   batch-resave procedure; do not edit sample content or customize patches.
2. Find the applicable official vendor manual: search local files, official web
   documentation/downloads, and relevant music forums for links, version clues
   and reported exceptions. Read the manual's actual relevant pages, not just
   snippets. On an already documented matching edition, reuse retained sources;
   research only missing/stale material. Forum claims remain attributed reports,
   not normative patch behavior. Prefer official sources when claims conflict.
3. Use [the template](assets/INSTRUMENT.md). For a whole-library review, reconcile
   the exact installed NKI inventory with the patch families and variants in
   the applicable manual. Keep paths separately identifiable when grouping.
   State any narrower scope. Explain each category in musical terms: how the
   attack, sustained body, connection and release differ, what makes a variant
   useful, and which ranges, layers, trigger rules or time settings constrain
   it. A name alone gives no playback evidence.
   Put the manual section or exact catalogue entry beside each material claim.
   Keep documented behavior, local measurements and attributed user reports
   distinct. When supplementary forum research is requested or can clarify
   an unresolved behavior, read the actual discussion, including corrections,
   and record the edition, reported conditions and limits. Treat forum
   settings as hypotheses until verified on the exact patch.
   For covered Syllabuilder patches, follow [document syllables](../kontakt-syllable-builder/references/document-syllables.md),
   merge each exact patch's vocabulary and sequencing evidence into INSTRUMENT.md,
   then resume here. This documentation route does not load or customize patches.
4. Read the applicable manual's actual relevant pages and actively hunt for
   stock standard MIDI assignments. Check the controller chart, the exact
   articulation's playing instructions, and the sections on dynamics,
   expression, volume, vibrato, pedals and pitch. Follow references to the
   vendor's engine guide or in-patch manual and check which engine, patch and
   mode each statement covers. Record the sources and sections checked for any
   unresolved control. Complete the **Conventional MIDI control map** in
   INSTRUMENT.md before handing it to the caller.
   Include explicit rows for CC1 (MW), CC2 (BC), CC11 (XP), pitch bend and velocity,
   plus every documented pedal, switch and other required MIDI control. Classify
   each as documented-supported, documented-unsupported, observed-supported,
   observed-no-response in a stated test, or unknown. Manual silence alone
   leaves the assignment unknown. Record exact patch scope, stock assignment, musical
   effect, range/units, default/reset, conditions and manual revision/page/section.
   Record stock dynamics and expression baselines separately. Include documented
   load/reset values, neutral or unity level if specified, and the value or
   behavior before the first controller message. Label observed baselines with
   the patch, mode and method. Mark unpublished or unobserved values unknown.
   Project entry values belong in PERFORMANCE.md.
   Distinguish assignable/learned controls from stock defaults. Pitch bend needs
   center, range and bend sensitivity when documented; it is not a CC. Separate
   vendor facts from observed settings and project policy. Do not discover device
   macros/knobs unless explicitly requested for controls beyond conventional MIDI.
   Return the exact control map, baselines and unresolved effects to the caller.
   Required effects with an unknown control function remain unresolved even if
   every table row is filled. Missing/stale mappings trigger documentation-only
   intake, never a resave or speculative live mapping.
   Record material usage details: ensemble/solo identity, articulation, playing
   range and transposition, dynamic crossfade versus attack velocity, expression,
   keyswitches, legato triggering/overlap, release behavior, pedals, scripted
   patterns/text, microphones and required defaults where applicable. Cite manual
   revision/page/section per shared rule or exception. Distinguish musical effect
   from its control encoding and document units/ranges.
   Before handing a patch to selection or realization, identify its default
   dynamics mode per articulation: note velocity, CC1 crossfade, CC11 expression,
   or another documented control. Record CC1 and CC11 effects separately, other
   velocity roles, named sampled layers and numeric controller/velocity bounds
   for named dynamics. Cite the exact manual edition/section; group patches only
   where the evidence supports identical behavior. Portato, for example, must
   not inherit staccato's mode merely because its name includes “short”.
   Preserve stock defaults. When numeric layer thresholds are unpublished,
   record that gap and any separately evidenced calibration; do not present
   approximate project anchors as factory layer boundaries or import another
   patch/engine's control map. The caller
   applies the shared workflow's project policy in PERFORMANCE.md; INSTRUMENT.md
   records library facts.
   Keep controller-function evidence separate from numeric calibration: an
   explicitly documented CC1 crossfade remains documented-supported when layer
   thresholds/defaults are unpublished. Record those numeric gaps in their own
   columns, rather than downgrading the whole control to unknown. A genuinely
   unestablished exact-patch assignment remains unknown; do not infer CC11-only
   behavior from silence about CC1.
   **Vocal admission requires both CC1 dynamics and independent CC11
   expression on every exact singing patch.** Read the complete applicable
   voice-instrument manual, including its controller, playing and patch-list
   sections. Explain when to build or relax vocal intensity with CC1, when to
   shape independent level and releases with CC11, and how velocity, legato,
   vibrato, pitch, breath, syllable, pedal and other supported controls affect
   the sound. Scope builder and fixed-vowel facts separately. For an unresolved
   assignment, use the [audition workflow](../bitwig-compose/references/audition.md)
   for the exact-patch response check when authorized. Compare one controller
   at a time with the other held and
   the same phrase, receiver, route and gain. Distinguish timbre from pure gain.
   Record method, result, limits and evidence in INSTRUMENT.md. A patch with
   either required function missing or unresolved is inadmissible for singing
   realization. Return the failed dependency for that patch.
5. Record required processing eligibility separately from musical capability:
   library/relative patch paths, completed processing records and covered scope.
   Reuse successful path-based coverage.
   ERROR, missing coverage or incomplete outcomes require the applicable branch
   in [the procedure](references/batch-resave.md). Respect the caller's family
   constraints and preserve its musical bindings.
6. Merge into existing INSTRUMENT.md without erasing empirical findings. Library
   AGENTS.md should route to this description; piece-specific taste statements
   must not become universal capability rules. Preserve unrelated instructions.
   Record conflicting old guidance and its actual evidence rather than blindly
   promoting it. Verify paths and inventory coverage; report unknowns affecting
   selection/setup. Return the library root, covered relative patch paths,
   INSTRUMENT.md, processing evidence and actual outcome to the caller.

On failure, retain the original result, logs, backup location, observed partial
progress and owned-process/dialog state exposed by the supported tool. Mark
initialization unverified and return a failed dependency. Reconcile the original
process before further source writes. If reconciliation is unavailable, keep
the affected processing pending and retain the original evidence.

Initialization means documented capability, not an audition, loaded receiver or
configured patch. If no applicable manual can be obtained, record searched scope,
retain an explicitly incomplete document and report which choices remain blocked.
Do not turn this into full-library acoustic qualification or a project orchestration
task. On repeat use, check inventory/edition changes and refresh affected facts only.
