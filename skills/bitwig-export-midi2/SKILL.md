---
name: bitwig-export-midi2
description: Capture Arranger notes, automation and timing for a Bitwig time range and track set, convert to self-contained MIDI 2.0, and optionally reconstruct and verify an MXL score.
---

# Export Bitwig musical content

Use the running project through the [single-instance preflight](../bitwig-launcher/SKILL.md#single-instance-preflight).
Use a matching Workbench CLI, listener and adapter. Set `score_converter` to the
exact Workbench executable. Export leaves project content and selection intact.

1. Resolve the interval in Arranger quarter-note beats. Use native project layout,
   clip positions and cues when the user gives musical landmarks. Use exact displayed
   track or group names, repeating `--track` as needed. For a duplicate name, pass
   the exact native path JSON file as `--track @path.json`. Omit both time bounds
   for the entire extent. Omit track selectors for the active arrangement.
   Inactive tracks and inactive group descendants are excluded by default.
   Use `--include-inactive` when requested. Mute and solo are separate.

   ```sh
   midi-bridge controller midi capture --from "$first_beat" --to "$last_beat" --track "$group" --output capture.jsonl
   ```

2. Keep the complete capture. Apply an established interpretation only in a
   separate copy. See [interpretation](references/interpretation.md) when the
   requested meaning differs from the captured channel, slot, or parameter.

   ```sh
   "$score_converter" capture.jsonl --to midi2 -o performance.midi2 --report assembly.json
   "$score_converter" performance.midi2 --validate --report validation.json
   jq '{valid,admissible,notes,parts,pitchRange,controllers,diagnostics}' validation.json
   ```

3. For a requested score, require both validity and admission. Convert and check
   the packaged score against the local MusicXML 4.0 schema:

   ```sh
   "$score_converter" performance.midi2 --to mxl -o score.mxl --report notation.json
   unzip -p score.mxl META-INF/container.xml
   unzip -p score.mxl score.musicxml > schema-check.musicxml
   schema_dir=$(dirname "$(realpath "$musicxml_schema")")
   musicxml_catalog=$(mktemp /tmp/musicxml-catalog.XXXXXX.xml)
   cat > "$musicxml_catalog" <<EOF
   <catalog xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog">
     <system systemId="http://www.musicxml.org/xsd/xml.xsd" uri="file://$schema_dir/xml.xsd"/>
     <system systemId="http://www.musicxml.org/xsd/xlink.xsd" uri="file://$schema_dir/xlink.xsd"/>
   </catalog>
   EOF
   XML_CATALOG_FILES="$musicxml_catalog" \
     xmllint --nonet --noout --schema "$musicxml_schema" schema-check.musicxml
   ```

   Use the actual `rootfile` reported by the MXL if it differs. Point
   `musicxml_schema` at the local MusicXML 4.0 XSD. Compare requested interval and
   tracks, notes, CC destinations and timing through the reports and decoded
   observations. For analysis, hand the fresh MXL and reports to
   [Score Analysis](../score-analysis/SKILL.md).

A failed capture requires its actual command, scope and diagnostic. An exact-scope
export uses one completed native capture. A partial read can diagnose the failure.
Archived data and independently gathered partial reads cannot establish that the
requested scope was exported. Report any failed verification, unresolved meaning,
editorial decision or format loss with the affected track or curve.
