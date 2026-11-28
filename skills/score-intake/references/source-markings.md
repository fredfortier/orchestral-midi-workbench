# Inventory written markings with music21

Use the byte-preserved MusicXML or MXL and the [music21 loading recipe](../../score-analysis/references/loading.md).
Parse the complete score, record the version and verify part and measure
coverage. Reuse an existing inventory only when its source bytes and scope match.

For each part and voice, inspect these music21 objects:

- `notesAndRests`: `articulations`, `expressions`, `tie`, lyrics and grace notes.
  In chords, check tied pitches individually. Count a trill mark once even when
  accompanied by an extension. Retain auxiliary accidentals and extension bounds.
- `spannerBundle`: slurs, trill extensions, wedges and other spans, with endpoints.
- Directions and state: dynamics, tempo, meter, playing-technique and instrument
  changes. Inspect raw MusicXML for these and for nested markings that music21
  may normalize or omit, including lyric extenders, ornament modifiers,
  fermata placement and start/stop notation.

Report explicit zeros for the main marking families. Count slur spans separately
from endpoints and tie starts separately from continuation segments. Keep part,
staff or voice when relevant, movement, printed measure, sequential measure
ordinal, beat and note identity. Repeated numbering and pickups can make a printed
measure ambiguous. Include syllable text, onset, extender or shared-syllable
evidence and span boundaries where available. Keep ambiguous underlay explicit.

Put concise per-part counts and the occurrence list or its link immediately
after provenance in PERFORMANCE.md. Preserve the inventory as evidence of
written notation. At intake, performed beats and patch mappings await realization.
Once a rendition exists, link the corresponding performed occurrence, actual
native gate or control behavior, exact receiver and verification status under
the same heading. A source count alone does not show where a marking sounds.
