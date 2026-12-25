# Verify a rendered performance

Use this procedure for evidence about an Arranger render. An export-only
request ends at WAV verification. A measurement request ends when the
requested criteria have results. An audition request also requires listening
evidence. Establish the evidence needed before choosing how to analyze it.

## 1. Define the test

Record the project and revision, exact owner and receiver, Arranger bounds
in quarter-note beats, processing tap, and musical claim. For score
realization, identify the written measure and performed occurrence. Use
[native MIDI and timing capture](../../bitwig-export-midi2/SKILL.md) for the
expected performed events. Use [score analysis](../../score-analysis/SKILL.md)
when the written score, including ties or rests, determines the target.

For each measurable claim, specify its expected value, range, or direction,
the unit, comparison window, and acceptance tolerance before inspecting the
result. Obtain them from the user, the score, a reference recording, the
receiver's documented behavior, or a stated editorial decision. Explain
material allowances for timing resolution, noise, bleed or sample variation.
If the evidence only supports a direction, report that direction and the
measured size. An unsupported exact target remains unresolved.

For example, a quiet rebound before a rest needs two distinct attack
windows, a signed rebound-minus-lead level difference, and a bound on
residual energy in the intervening rest. A successful file export satisfies
none of those three criteria on its own.

## 2. Export and independently verify the WAV

Use [native audio export](../../bitwig-export-audio/SKILL.md) and its completed
owner-to-file receipt. Match the qualified owner, range, tap, sample rate and
encoding. Preserve the native WAV. Declare how many channels are expected
from the render configuration and the justified maximum duration discrepancy
in frames. For a positive-signal claim, measure the relevant windows, even
when the file contains valid audio elsewhere.

Run all Python audio analysis using isolated `uv run --no-project --with`
dependencies. Declare each package used, add `--with music21` only when the
run reads notation, and retain package versions for reproducible measurement.
The verification below takes the WAV, expected seconds from the receipt,
sample rate, expected channel count, subtype and tolerance in sample frames
as arguments. Use `FLOAT`, `PCM_16`, or `PCM_24` for the corresponding export.

```sh
uv run --no-project --with numpy --with soundfile python - \
  "$wav_path" "$expected_seconds" "$sample_rate" "$channels" "$subtype" "$tolerance_frames" <<'PY'
import json
import math
import sys

import numpy as np
import soundfile as sf

path, seconds, rate, channel_count, subtype, tolerance = sys.argv[1:]
info = sf.info(path)
samples, actual_rate = sf.read(path, dtype="float64", always_2d=True)
expected_frames = float(seconds) * int(rate)
if (not math.isfinite(expected_frames) or expected_frames <= 0
        or int(tolerance) < 0):
    raise SystemExit("Invalid expected duration or frame tolerance")
if (info.format not in {"WAV", "WAVEX"} or info.subtype != subtype
        or info.samplerate != actual_rate or actual_rate != int(rate)
        or info.channels != int(channel_count)):
    raise SystemExit(f"Unexpected WAV format: {info}")
if (not info.frames or samples.shape != (info.frames, info.channels)
        or abs(info.frames - expected_frames) > int(tolerance)
        or not np.isfinite(samples).all()):
    raise SystemExit(f"Unexpected frames or sample data: {info}")
peak = float(np.max(np.abs(samples)))
print(json.dumps({
    "path": path,
    "format": info.format,
    "subtype": info.subtype,
    "channels": info.channels,
    "sample_rate_hz": info.samplerate,
    "frames": info.frames,
    "duration_seconds": info.duration,
    "duration_error_frames": info.frames - expected_frames,
    "peak_dbfs": 20 * math.log10(peak) if peak else None,
    "full_scale_or_higher_samples": int(np.count_nonzero(np.abs(samples) >= 1)),
    "exactly_silent": not bool(peak),
    "numpy_version": np.__version__,
    "soundfile_version": sf.__version__,
}))
PY
```

`full_scale_or_higher_samples` is a sample-level observation. A clipping claim
needs evidence of clipping at the intended tap. Silence can be correct for an
expected rest or inactive part. Investigate an unexpectedly silent stem before
relying on it.

## 3. Compare expected events with the audio

Map each measured beat to seconds from the native timing observations.
Subtract the mapped time of the export start, then round to the nearest
sample frame. Include
tempo boundaries, held notes at the start, looped occurrences and score
extensions where relevant. If native timing does not resolve a window to
the stated tolerance, obtain a finer observation or mark timing inconclusive.
Keep the native note time and observed audio time separately.

For numerical analysis use
`uv run --no-project --with numpy --with scipy --with soundfile python`
with the analysis script and exact receipts. Measure the following only when
they answer the claim. Record method settings and the measured time windows.

| Question | Quantitative evidence |
| --- | --- |
| Was the pitch realized? | Use an isolated note window with enough cycles and usable harmonic energy. Estimate fundamental frequency with a periodicity or harmonic method. Compare to the target tuning in cents using `1200 * log2(measured_hz / target_hz)`. An unqualified FFT peak can be a harmonic or a different source. Mark an ambiguous pitch unresolved. |
| Did the attacks, holds and releases occur as intended? | Detect crossings on a documented envelope with frame/window length, hop, onset threshold and sustained release criterion. Report onset and cutoff in seconds and milliseconds from target. Use local noise and release behavior to justify thresholds. Compare the observed gap from cutoff to the next onset with the intended rest. Native Note Off and acoustic cutoff are separate times. |
| Is the lead attack stronger than its rebound? | Compare the same relative attack windows. Compute RMS dBFS as `20 * log10(sqrt(mean(samples**2)))`, treating exact zero as silence. Report the signed difference in dB. Preserve absolute levels for dynamics checks. Use separately level-matched copies to compare spectral shape when required. |
| Did a switch or automation control cause the change? | Confirm the exact received state or route and vary one factor with matched input, timing, gain and tap. Check the expected effect in the relevant windows, such as level, spectral balance, attack envelope or decay. If repeatability is unknown, retain repeated unchanged and changed renders and compare effect size against within-condition spread. If the observed effect cannot be distinguished from that spread, report inconclusive. A documented or visible assignment establishes the mapping, not its audible effect. An unassigned UI slot does not exclude internal script behavior. |
| Is every required note accounted for? | Compare each expected performed event and intentional omission against the independent native capture. For each required acoustic property, report tested, failed or inconclusive events by owner and location. Do not extrapolate from a representative subset. Use an ensemble render for balance and isolated channels for individual attribution. |

A no-effect result needs a defined upper bound over named controls, states,
and passages and adequate repeated evidence to establish that bound.
Overlapping samples establish uncertainty, not exact equivalence. Measurements
can establish acoustic conformance to the defined criteria. They do not
establish perceived quality or identify a physical technique without
additional evidence.

## 4. Deliver audio and report the result

For audition, submit the verified WAV through an audio-bearing input surface
supported by the current session, or use a supported playback path to the
identified listener. Confirm audio reached that listener before attributing a
listening judgment. Playback dispatch, a hyperlink, waveform data, and a tool
receipt without delivered audio establish their respective steps only. A
listener's feedback must identify the render or excerpt and the feature heard.
If encoding conversion is required, preserve the WAV and identify the
audition copy and conversion. Never attribute the user's listening to the agent.

When a required stage fails, promptly report the file or owner, exact command
or interface, encoding as applicable, diagnostic and blocked claim. Inspect
available supported routes for that stage. Try an applicable supported route
when it can deliver the same evidence within scope. For a repository-owned
failure, diagnose and repair through the owning workflow, then repeat the
original operation. An output surface's rejection does not establish what a
different input surface can accept. Do not switch silently to a measurement
and describe the result as listening.

Return independent results for native export, quantitative criteria and
listening when requested. Report `verified`, `failed`, or `incomplete` for
export, with the artifact or reason. For each metric give expected, observed,
units, tolerance, window, and `pass`, `fail`, or `inconclusive`. For listening
give the listener, exact artifact or live passage, concrete audible finding,
and `completed` or `incomplete` with the failed handoff if applicable. Use
`not requested` where a stage is outside scope. Verify restoration of
temporary changes separately from the listening and measurement results.
