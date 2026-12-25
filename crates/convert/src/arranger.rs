//! Compile a scoped native musical observation using the portable performance encoder.
use crate as convert;
use crate::{
    model::{Event, Note, Performance, Rational, Route},
    remarks, rules, wire,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::BufRead,
};

type Error = Box<dyn std::error::Error>;
const TPQ: f64 = 61_440.0;
const EXPRESSION: &str = "urn:midi2workbench:expression";

#[derive(Deserialize, PartialEq)]
struct Revision {
    document: String,
    revision: String,
}

#[derive(Deserialize)]
struct Header {
    version: u8,
    #[serde(flatten)]
    revision: Revision,
    from: f64,
    to: f64,
    request: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Slot {
    name: String,
    channel: Option<i8>,
    channel_filter: Option<[bool; 16]>,
    channel_map: Option<[u8; 16]>,
    #[serde(default)]
    channel_filter_active: bool,
    #[serde(default)]
    channel_map_active: bool,
}

#[derive(Deserialize)]
struct Track {
    id: String,
    name: String,
    path: Value,
    slots: Vec<Slot>,
    #[serde(skip)]
    notes: Vec<CapturedNote>,
    #[serde(skip)]
    curves: Vec<Curve>,
}

#[derive(Deserialize)]
struct CapturedNote {
    track: String,
    data: (f64, f64, u8, u8, f64, f64),
    #[serde(default)]
    muted: bool,
    #[serde(default)]
    clipped: bool,
    command: Option<String>,
    #[serde(default)]
    spread: f64,
    #[serde(default)]
    behavior: serde_json::Map<String, Value>,
    #[serde(default)]
    expression: BTreeMap<String, Vec<Point>>,
}

#[derive(Clone, Deserialize)]
struct Point {
    time: f64,
    value: f64,
    linear: bool,
    #[serde(default)]
    curvature: f64,
    #[serde(default)]
    spread: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    kind: String,
    name: String,
    channel: Option<u8>,
    controller: Option<u8>,
    unit: Option<Value>,
    fallback_value: Option<f64>,
}

#[derive(Deserialize)]
struct Curve {
    track: String,
    lane: String,
    start: f64,
    end: f64,
    arranger: bool,
    target: Target,
    #[serde(skip)]
    points: Vec<Point>,
}

struct Context {
    beat: f64,
    seconds: f64,
    numerator: u8,
    denominator: u16,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Record {
    Header(Header),
    Track(Track),
    Note(CapturedNote),
    Curve(Curve),
    Point { data: Point },
    Timing { data: (f64, f64, u8, u16) },
    Excluded { path: Value },
    End(Revision),
}

struct Capture {
    header: Header,
    tracks: Vec<Track>,
    globals: Vec<Context>,
    excluded: Vec<Value>,
}

impl Capture {
    #[allow(clippy::too_many_lines)] // Ordered records share one receipt and owner state.
    fn read(input: impl BufRead) -> Result<Self, Error> {
        let mut records = input.lines().enumerate().map(|(index, line)| {
            serde_json::from_str::<Record>(&line?).map_err(|error| {
                std::io::Error::other(format!("Capture line {}: {error}", index + 1))
            })
        });
        let Some(Record::Header(header)) = records.next().transpose()? else {
            return Err("Capture header missing".into());
        };
        if header.version != 3
            || header.from < 0.0
            || header.to < header.from
            || header.revision.document.is_empty()
            || header.revision.revision.is_empty()
        {
            return Err("Unsupported capture version, interval or revision".into());
        }
        let mut capture = Self {
            header,
            tracks: Vec::new(),
            globals: Vec::new(),
            excluded: Vec::new(),
        };
        let mut ids = BTreeSet::new();
        let extent = capture.header.to - capture.header.from;
        let mut reading_curve = false;
        for record in records.by_ref() {
            match record? {
                Record::Track(track) if ids.insert(track.id.clone()) => {
                    capture.tracks.push(track);
                    reading_curve = false;
                }
                Record::Note(note) => {
                    let track = capture
                        .tracks
                        .last_mut()
                        .filter(|t| t.id == note.track)
                        .ok_or("Note owner mismatch")?;
                    let (a, b, channel, key, v, rel) = note.data;
                    if a < 0.0
                        || b <= a
                        || b > extent
                        || channel > 15
                        || key > 127
                        || !(0.0..=1.0).contains(&v)
                        || !(0.0..=1.0).contains(&rel)
                    {
                        return Err("Invalid captured note".into());
                    }
                    track.notes.push(note);
                    reading_curve = false;
                }
                Record::Curve(curve) => {
                    let track = capture
                        .tracks
                        .last_mut()
                        .filter(|t| t.id == curve.track)
                        .ok_or("Curve owner mismatch")?;
                    if curve.start < 0.0 || curve.end < curve.start || curve.end > extent + 1e-9 {
                        return Err("Invalid captured curve interval".into());
                    }
                    track.curves.push(curve);
                    reading_curve = true;
                }
                Record::Point { data } if reading_curve => {
                    let curve = capture
                        .tracks
                        .last_mut()
                        .and_then(|t| t.curves.last_mut())
                        .ok_or("Point owner missing")?;
                    if curve.points.last().is_some_and(|p| p.time > data.time) {
                        return Err("Out of order curve points".into());
                    }
                    curve.points.push(data);
                }
                Record::Timing {
                    data: (beat, seconds, numerator, denominator),
                } => {
                    if numerator == 0
                        || !denominator.is_power_of_two()
                        || beat < 0.0
                        || seconds < 0.0
                        || capture
                            .globals
                            .last()
                            .is_some_and(|p| p.beat >= beat || p.seconds >= seconds)
                    {
                        return Err("Invalid or nonmonotonic capture timing".into());
                    }
                    capture.globals.push(Context {
                        beat,
                        seconds,
                        numerator,
                        denominator,
                    });
                    reading_curve = false;
                }
                Record::Excluded { path } => {
                    capture.excluded.push(path);
                    reading_curve = false;
                }
                Record::End(revision) if revision == capture.header.revision => {
                    if records.next().is_some()
                        || capture
                            .globals
                            .first()
                            .is_none_or(|p| p.beat != 0.0 || p.seconds != 0.0)
                        || capture
                            .globals
                            .last()
                            .is_none_or(|p| p.beat.to_bits() != extent.to_bits())
                    {
                        return Err("Capture has trailing data or incomplete timing".into());
                    }
                    return Ok(capture);
                }
                _ => return Err("Unexpected or inconsistent capture record".into()),
            }
        }
        Err("Capture completion is missing".into())
    }
}

fn beat(value: f64) -> Result<Rational, Error> {
    let ticks = (value * TPQ).round();
    // i64::MAX rounds up to 2^63 as f64. The range is half-open at that end.
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&ticks) {
        return Err("Musical coordinate exceeds MIDI clock arithmetic".into());
    }
    #[allow(clippy::cast_possible_truncation)]
    let ticks = ticks as i64;
    Ok(Rational::new(ticks, 61_440))
}
fn level(value: f64, bits: u32) -> Result<u32, Error> {
    Ok(rules::level(
        convert::model::decimal(&(value * 127.0).to_string())?,
        bits,
    )?)
}
fn event(time: Rational, words: Vec<u32>) -> Event {
    Event {
        time,
        words,
        order: 0,
    }
}

struct TrackRoutes {
    base: Route,
    receivers: BTreeMap<u8, Route>,
}

impl TrackRoutes {
    fn note_route(&self, channel: u8) -> Route {
        self.receivers.get(&channel).copied().unwrap_or(self.base)
    }

    fn part_routes(&self) -> BTreeSet<Route> {
        std::iter::once(self.base)
            .chain(self.receivers.values().copied())
            .collect()
    }

    fn control_routes(&self, channel: u8) -> BTreeSet<Route> {
        if channel == 0 {
            self.part_routes()
        } else {
            BTreeSet::from([self.note_route(channel)])
        }
    }
}

fn next_route(next: &mut u16) -> Result<Route, Error> {
    if *next >= 256 {
        return Err("MIDI 2.0 Clip File has exhausted its independent UMP addresses (16 groups × 16 channels)".into());
    }
    let index = *next;
    *next += 1;
    Ok(Route {
        group: u8::try_from(index / 16)?,
        channel: u8::try_from(index % 16)?,
    })
}

fn slot_channels(slots: Vec<Slot>) -> Result<BTreeMap<u8, Vec<String>>, Error> {
    let mut channels = BTreeMap::<u8, Vec<String>>::new();
    for slot in slots {
        if let Some(filter) = slot.channel_filter {
            if !slot.channel_filter_active
                || !slot.channel_map_active
                || slot.channel_map != Some([1; 16])
            {
                return Err(format!("Unresolved Filter/Map routing for {}", slot.name).into());
            }
            let shared_only = !filter[1..].iter().any(|&enabled| enabled);
            for (channel, enabled) in filter.into_iter().enumerate() {
                if enabled && (channel != 0 || shared_only) {
                    channels
                        .entry(u8::try_from(channel)?)
                        .or_default()
                        .push(slot.name.clone());
                }
            }
        } else if let Some(channel) = slot.channel.filter(|c| *c >= 0) {
            channels
                .entry(u8::try_from(channel)?)
                .or_default()
                .push(slot.name);
        }
    }
    for labels in channels.values_mut() {
        labels.sort();
        labels.dedup();
    }
    Ok(channels)
}

/// Assemble one self-contained MIDI 2.0 Clip File from a complete capture.
/// # Errors
/// Returns malformed capture, route, clock, or MIDI semantic errors.
pub fn assemble(input: impl BufRead) -> convert::Result<(Vec<u8>, Value)> {
    compile(input).map_err(|error| convert::Diagnostic::new("E_ARRANGER", error.to_string()))
}

#[allow(clippy::too_many_lines)] // Scope, route ownership and publication report derive together.
fn compile(input: impl BufRead) -> Result<(Vec<u8>, Value), Error> {
    let mut capture = Capture::read(input)?;
    let mut score = Performance {
        duration: beat(capture.header.to - capture.header.from)?,
        ..Performance::default()
    };
    let mut next = 0;
    let mut parts = Vec::new();
    let mut losses = BTreeSet::new();
    let mut routing = Vec::new();
    let mut max_rounding = 0.0_f64;
    let mut selectors = 0;
    let whole = capture.header.request["to"].is_null();
    let all_silent = capture
        .tracks
        .iter()
        .all(|t| t.notes.is_empty() && t.curves.is_empty());
    for track in std::mem::take(&mut capture.tracks) {
        if !all_silent && track.notes.is_empty() && track.curves.is_empty() {
            continue;
        }
        let mut channels = BTreeSet::new();
        for curve in &track.curves {
            if curve.target.kind == "midiCc" {
                if let Some(channel) = curve.target.channel.filter(|c| *c != 0) {
                    if channel > 15 {
                        return Err("Invalid native CC channel".into());
                    }
                    channels.insert(channel);
                }
            }
        }
        let base = next_route(&mut next)?;
        let needs_separate_base = track.notes.iter().any(|n| !channels.contains(&n.data.2));
        let mut available_base = (!needs_separate_base).then_some(base);
        let receivers = channels
            .into_iter()
            .map(|channel| {
                let route = match available_base.take() {
                    Some(route) => route,
                    None => next_route(&mut next)?,
                };
                Ok((channel, route))
            })
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
        let routes = TrackRoutes { base, receivers };
        let slots = slot_channels(track.slots)?;
        let (commands, rounding) = assemble_notes(
            track.notes,
            &routes,
            &slots,
            &track.name,
            &mut score,
            &mut losses,
        )?;
        selectors += commands;
        max_rounding = max_rounding.max(rounding);
        assemble_automation(&track.curves, &routes, whole, &mut score, &mut losses)?;
        routing.push(
            serde_json::json!({"track":track.path, "base":base, "independent":routes.receivers}),
        );
        parts.push(convert::arrangement::Part {
            name: track.name,
            routes: routes.part_routes().into_iter().collect(),
        });
    }
    if parts.is_empty() {
        return Err("Capture has no portable musical parts".into());
    }
    add_globals(&capture, &mut score)?;
    coalesce_remarks(&mut score);
    let expressions = encode_expression(&mut score, &mut losses)?;
    let decisions = losses.into_iter().collect::<Vec<_>>();
    let reserved_routes = parts
        .iter()
        .flat_map(|part| part.routes.iter().copied())
        .collect();
    let bytes = convert::clip::encode_with_bindings(&score, &reserved_routes, |notes| {
        let mut events = Vec::new();
        let mut added = BTreeMap::<Route, BTreeSet<Route>>::new();
        for (index, note) in notes {
            added
                .entry(note.source_route)
                .or_default()
                .insert(note.encoded_route);
            if let Some(bound) = expressions.get(index) {
                for e in bound {
                    events.push(Event {
                        words: wire::reroute(&e.words, note.encoded_route)?,
                        ..e.clone()
                    });
                }
            }
        }
        for part in &mut parts {
            let routes: BTreeSet<_> = part
                .routes
                .iter()
                .copied()
                .flat_map(|r| {
                    std::iter::once(r).chain(added.get(&r).into_iter().flatten().copied())
                })
                .collect();
            part.routes = routes.into_iter().collect();
        }
        let arrangement = convert::arrangement::Arrangement {
            version: 1,
            parts,
            decisions: decisions.clone(),
        };
        Ok((
            events,
            vec![event(Rational::from_integer(0), arrangement.words()?)],
        ))
    })?
    .bytes;
    let validation = convert::validation::inspect(&bytes);
    if !validation.valid {
        return Err(format!("Assembled invalid MIDI 2.0: {:?}", validation.diagnostics).into());
    }
    let report = serde_json::json!({"from":capture.header.from, "to":capture.header.to, "routing":routing,
        "notes":score.notes.len(),"selectorCommands":selectors,"maxRoundingBeats":max_rounding,
        "excluded":capture.excluded,"decisions":decisions,"validation":validation});
    Ok((bytes, report))
}

fn onset_q_to_f64(value: Rational) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let result = *value.numer() as f64 / *value.denom() as f64;
    result
}

fn add_globals(capture: &Capture, score: &mut Performance) -> Result<(), Error> {
    let mut last_tempo = None;
    let mut last_meter = None;
    for (i, c) in capture.globals.iter().enumerate() {
        let time = beat(c.beat)?;
        let meter = (c.numerator, c.denominator);
        if (i + 1 < capture.globals.len() || i == 0) && last_meter != Some(meter) {
            let words = wire::meter(c.numerator, u8::try_from(c.denominator.ilog2())?);
            score.events.push(event(time, words.clone()));
            if i == 0 {
                score.configuration.push(event(time, words));
            }
            last_meter = Some(meter);
        }
        if let Some(next) = capture.globals.get(i + 1) {
            let bpm = 60.0 * (next.beat - c.beat) / (next.seconds - c.seconds);
            let words = wire::tempo_from_bpm(convert::model::decimal(&format!("{bpm:.8}"))?)?;
            if last_tempo.as_ref() != Some(&words) {
                score.events.push(event(time, words.clone()));
                if i == 0 {
                    score.configuration.push(event(time, words.clone()));
                }
                last_tempo = Some(words);
            }
        }
    }
    // Tempo/meter precede descriptive metadata in the configuration header.
    score.configuration.sort_by_key(|e| {
        if e.words[0].trailing_zeros() >= 16 {
            0
        } else if e.words[0] & 0xffff == 1 {
            1
        } else {
            2
        }
    });
    Ok(())
}

fn encode_expression(
    score: &mut Performance,
    losses: &mut BTreeSet<String>,
) -> Result<BTreeMap<usize, Vec<Event>>, Error> {
    let mut bindings = BTreeMap::new();
    for (index, n) in score.notes.iter_mut().enumerate() {
        let Some(d) = n.descriptor.as_mut() else {
            continue;
        };
        let Some(curves) = d
            .qualifiers
            .get_mut(EXPRESSION)
            .and_then(serde_json::Value::as_object_mut)
        else {
            continue;
        };
        for kind in ["pressure", "pitch", "pan", "gain"] {
            let Some(points) = curves.remove(kind) else {
                continue;
            };
            let points = points.as_array().ok_or("Malformed expression points")?;
            if kind == "gain"
                && points.iter().any(|p| {
                    p["value"]
                        .as_f64()
                        .is_none_or(|v| !(0.0..=1.0).contains(&v))
                })
            {
                curves.insert(kind.into(), serde_json::Value::Array(points.clone()));
                losses.insert("Per-note gain above unity retained as a musical residual".into());
                continue;
            }
            for (i, p) in points.iter().enumerate() {
                let offset = p["time"].as_f64().ok_or("Missing expression time")?;
                let value = p["value"].as_f64().ok_or("Missing expression value")?;
                let mut samples = vec![(offset, value)];
                if let Some(next) = points.get(i + 1).filter(|_| p["interpolation"] == "LINEAR") {
                    let to = next["time"].as_f64().ok_or("Missing expression end")?;
                    let v = next["value"]
                        .as_f64()
                        .ok_or("Missing expression end value")?;
                    let scale = if kind == "pitch" {
                        128.0
                    } else if kind == "pan" {
                        2.0
                    } else {
                        1.0
                    };
                    let count = ((v - value).abs() / scale * 1024.0).ceil().max(1.0);
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let count = count as u32;
                    for step in 1..count {
                        let f = f64::from(step) / f64::from(count);
                        samples.push((offset + (to - offset) * f, value + (v - value) * f));
                    }
                }
                for (offset, value) in samples {
                    let time = (n.onset + beat(offset)?).max(n.onset);
                    if time >= n.end {
                        continue;
                    }
                    if p["curvature"] != 0.0 || p["spread"] != 0.0 {
                        losses.insert(format!(
                            "{kind}: expression curvature/spread approximated by straight segments"
                        ));
                    }
                    let words = expression_message(kind, n.route, n.key, value)?;
                    bindings
                        .entry(index)
                        .or_insert_with(Vec::new)
                        .push(event(time, words));
                }
            }
        }
        if curves.is_empty() {
            d.qualifiers.remove(EXPRESSION);
        } else {
            losses.insert("Expression without a documented standard equivalent retained as a musical residual".into());
        }
    }
    Ok(bindings)
}

fn coalesce_remarks(score: &mut Performance) {
    score.events.sort_by_key(|e| e.time);
    let mut last = BTreeMap::new();
    score.events.retain(|e| {
        let Some((Some(route), text)) = remarks::performance(&e.words) else {
            return true;
        };
        if text.starts_with(convert::arrangement::COMMAND) {
            last.remove(&route);
            return true;
        }
        if last.get(&route) == Some(&text) {
            return false;
        }
        last.insert(route, text);
        true
    });
}

fn assemble_notes(
    notes: Vec<CapturedNote>,
    routes: &TrackRoutes,
    slots: &BTreeMap<u8, Vec<String>>,
    name: &str,
    score: &mut Performance,
    losses: &mut BTreeSet<String>,
) -> Result<(usize, f64), Error> {
    let mut selectors = 0;
    let mut max_rounding = 0.0_f64;
    for n in notes {
        let (onset, end, channel, key, velocity, release_velocity) = n.data;
        if n.muted {
            losses.insert(format!("{name}: muted note omitted"));
            continue;
        }
        let route = routes.note_route(channel);
        let labels = slots.get(&channel).map_or(&[][..], Vec::as_slice);
        let mut articulation = rules::Articulation::default();
        let mut descriptor = None;
        let mut lyric = None;
        for label in labels {
            if let Some(phrase) = label.strip_prefix("[lyrics") {
                let (options, text) = phrase.split_once(']').ok_or("Unclosed lyric slot prefix")?;
                let text = options
                    .split_whitespace()
                    .find_map(|v| v.strip_prefix("lang="))
                    .map_or_else(
                        || text.trim().to_owned(),
                        |lang| format!("[{lang}] {}", text.trim()),
                    );
                let reset = options
                    .split_whitespace()
                    .find_map(|v| v.strip_prefix("reset="));
                if let Some(reset_key) = reset {
                    if reset_key.parse::<u8>()? == key {
                        lyric = Some((true, text.trim().to_owned()));
                        break;
                    }
                }
                lyric = Some((false, text.trim().to_owned()));
            } else if let Some((art, desc)) = rules::term(label) {
                (articulation, descriptor) = rules::combine(articulation, descriptor, art, desc)?;
            } else {
                losses.insert(format!("{name}: slot '{label}' retained as a remark"));
            }
        }
        if n.clipped {
            losses.insert(format!(
                "{name}: note clipped at arranger, loop or segment boundary"
            ));
        }
        let onset_q = beat(onset)?;
        let mut end_q = beat(end)?;
        max_rounding = max_rounding
            .max((onset_q_to_f64(onset_q) - onset).abs())
            .max((onset_q_to_f64(end_q) - end).abs());
        if end_q <= onset_q {
            end_q = onset_q + Rational::new(1, 61_440);
            losses.insert("Positive note extended to one file tick".into());
        }
        let reset = lyric.as_ref().is_some_and(|(reset, _)| *reset);
        if reset || n.command.is_some() {
            let meaning = n
                .command
                .as_deref()
                .or_else(|| lyric.as_ref().map(|(_, text)| text.as_str()));
            selectors += 1;
            score.events.push(event(
                onset_q,
                remarks::text(Some(route), &format!("{}{}", convert::arrangement::COMMAND,
                    serde_json::json!({"key":key, "sourceChannel":channel, "duration":end_q-onset_q,
                        "velocity":level(velocity,16)?, "releaseVelocity":level(release_velocity,16)?,
                        "meaning":meaning})), false),
            ));
            continue;
        }
        if let Some((_, text)) = &lyric {
            score.events.push(event(
                onset_q,
                remarks::text(Some(route), &format!("Lyrics phrase: {text}"), false),
            ));
        } else {
            for label in labels {
                if rules::term(label).is_none() {
                    score
                        .events
                        .push(event(onset_q, remarks::text(Some(route), label, false)));
                }
            }
        }
        let descriptor = note_descriptor(n, descriptor, losses)?;
        score.notes.push(Note {
            onset: onset_q,
            end: end_q,
            pitch: Rational::from_integer(i64::from(key)),
            velocity: u16::try_from(level(velocity, 16)?)?,
            release_velocity: u16::try_from(level(release_velocity, 16)?)?,
            route,
            key,
            articulation,
            descriptor,
            source: name.into(),
            on_order: 0,
            off_order: 0,
        });
    }
    Ok((selectors, max_rounding))
}
fn note_descriptor(
    n: CapturedNote,
    mut descriptor: Option<convert::model::Descriptor>,
    losses: &mut BTreeSet<String>,
) -> Result<Option<convert::model::Descriptor>, Error> {
    let mut behavior = n.behavior;
    if n.spread != 0.0 {
        behavior.insert("attackVelocitySpread".into(), serde_json::json!(n.spread));
    }
    if !behavior.is_empty() {
        let d = descriptor.get_or_insert_with(|| convert::model::Descriptor {
            technique: "core.normal".into(),
            ..Default::default()
        });
        d.qualifiers
            .insert("urn:midi2workbench:note-behavior".into(), behavior.into());
        losses.insert(
            "Note conditions or attack variation retained; file contains nominal attacks".into(),
        );
    }
    if !n.expression.is_empty() {
        let d = descriptor.get_or_insert_with(|| convert::model::Descriptor {
            technique: "core.normal".into(),
            ..Default::default()
        });
        let curves: BTreeMap<_, _> = n
            .expression
            .into_iter()
            .map(|(kind, points)| {
                let points = points
                    .into_iter()
                    .map(|p| {
                        serde_json::json!({"time":p.time,"value":p.value,
                    "interpolation":if p.linear {"LINEAR"} else {"HOLD"},
                    "curvature":p.curvature,"spread":p.spread})
                    })
                    .collect::<Vec<_>>();
                (kind, points)
            })
            .collect();
        d.qualifiers
            .insert(EXPRESSION.into(), serde_json::to_value(curves)?);
    }
    Ok(descriptor)
}

fn expression_message(kind: &str, route: Route, key: u8, value: f64) -> Result<Vec<u32>, Error> {
    Ok(match kind {
        "pressure" => wire::pressure(route, key, level(value, 32)?),
        "pitch" => {
            let pitch = f64::from(key) + value;
            if !(0.0..128.0).contains(&pitch) {
                return Err("Absolute per-note pitch outside Pitch 7.25".into());
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let value = (pitch * 33_554_432.0).round().min(f64::from(u32::MAX)) as u32;
            wire::controller(route, key, 3, value, true)
        }
        "pan" => {
            if !(-1.0..=1.0).contains(&value) {
                return Err("Per-note pan outside -1..1".into());
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let value = ((value + 1.0) * 2_147_483_648.0)
                .round()
                .min(f64::from(u32::MAX)) as u32;
            wire::controller(route, key, 10, value, true)
        }
        "gain" => {
            // Native cube-root amplitude versus M2-113's squared volume response.
            let control = value.powf(1.5);
            wire::controller(route, key, 7, level(control, 32)?, true)
        }
        _ => return Err("Unknown expression".into()),
    })
}

impl Curve {
    fn value_at(&self, beat: f64) -> Option<f64> {
        let index = self.points.partition_point(|p| p.time <= beat);
        if index == 0 {
            return self.target.fallback_value;
        }
        let prior = &self.points[index - 1];
        Some(match self.points.get(index) {
            Some(next) if prior.linear && next.time > prior.time => {
                let f = (beat - prior.time) / (next.time - prior.time);
                prior.value + (next.value - prior.value) * f
            }
            _ => prior.value,
        })
    }

    fn cc_samples(
        &self,
        from: f64,
        to: f64,
        include_end: bool,
        mut emit: impl FnMut(f64, f64) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let first = self.points.partition_point(|p| p.time < from);
        if self.points.get(first).is_none_or(|p| p.time > from) {
            if let Some(value) = self.value_at(from) {
                emit(from, value)?;
            }
        }
        for (index, point) in self.points.iter().enumerate().skip(first.saturating_sub(1)) {
            if point.time > to {
                break;
            }
            if point.time >= from && (point.time < to || include_end) {
                emit(point.time, point.value)?;
            }
            let Some(next) = self
                .points
                .get(index + 1)
                .filter(|p| point.linear && p.time > point.time)
            else {
                continue;
            };
            let a = from.max(point.time);
            let b = to.min(next.time);
            if a >= b {
                continue;
            }
            let value = |t: f64| {
                point.value
                    + (next.value - point.value) * ((t - point.time) / (next.time - point.time))
            };
            let (va, vb) = (value(a), value(b));
            if !((0.0..=1.0).contains(&va) && (0.0..=1.0).contains(&vb)) {
                return Err("CC values must be normalized before conversion".into());
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let steps = ((vb - va).abs() * 1024.0).ceil().max(1.0) as u32;
            for step in 1..steps {
                let f = f64::from(step) / f64::from(steps);
                emit(a + (b - a) * f, va + (vb - va) * f)?;
            }
        }
        Ok(())
    }
}

#[allow(clippy::too_many_lines)] // Keep lane precedence and its event lifecycle in one pass.
fn assemble_automation(
    curves: &[Curve],
    routes: &TrackRoutes,
    whole: bool,
    score: &mut Performance,
    losses: &mut BTreeSet<String>,
) -> Result<(), Error> {
    let mut lanes = BTreeMap::<(&str, Option<u8>, Option<u8>), Vec<&Curve>>::new();
    for curve in curves {
        lanes
            .entry((&curve.lane, curve.target.channel, curve.target.controller))
            .or_default()
            .push(curve);
    }
    for ((_, channel, controller), lane) in lanes {
        let first = lane[0];
        let Some((channel, cc)) = channel
            .zip(controller)
            .filter(|_| first.target.kind == "midiCc")
        else {
            if first.target.kind == "midiCc" {
                return Err("MIDI CC lane has no channel or controller number".into());
            }
            let name = &first.target.name;
            losses.insert(format!(
                "{name}: no established MIDI equivalent; retained as a musical parameter curve"
            ));
            let points: Vec<_> = lane
                .iter()
                .flat_map(|curve| {
                    curve
                        .points
                        .iter()
                        .filter(|p| p.time >= curve.start && p.time <= curve.end)
                        .map(|p| {
                            serde_json::json!([
                                p.time,
                                p.value,
                                if p.linear { "LINEAR" } else { "HOLD" },
                                p.curvature,
                                p.spread
                            ])
                        })
                })
                .collect();
            score.configuration.push(event(Rational::from_integer(0), remarks::text(Some(routes.base), &format!(
                "urn:midi2workbench:parameter:v1:{}", serde_json::json!({"name":name,"unit":first.target.unit,"points":points,"timeUnit":"quarter-note beats"})
            ), true)));
            continue;
        };
        if channel > 15 || cc > 127 {
            return Err("Invalid MIDI CC destination or controller number".into());
        }
        if lane.iter().any(|c| {
            c.points
                .iter()
                .any(|p| p.spread != 0.0 || p.curvature != 0.0)
        }) {
            losses.insert(format!(
                "CC{cc}: curvature/spread approximated by straight segments"
            ));
        }
        let destinations = routes.control_routes(channel);
        // The Arranger curve supplies gaps; an automation clip supplies its covered
        // interval. Later-starting placements take precedence where they overlap.
        let mut endpoints: Vec<_> = lane.iter().flat_map(|c| [c.start, c.end]).collect();
        endpoints.sort_by(f64::total_cmp);
        endpoints.dedup();
        let mut by_start: Vec<_> = lane.iter().enumerate().collect();
        by_start.sort_by(|(a, left), (b, right)| left.start.total_cmp(&right.start).then(a.cmp(b)));
        let mut by_end: Vec<_> = (0..by_start.len()).collect();
        by_end.sort_by(|&a, &b| by_start[a].1.end.total_cmp(&by_start[b].1.end));
        let mut starts = by_start.iter().enumerate().peekable();
        let mut ends = by_end.into_iter().peekable();
        let mut active = BTreeSet::new();
        for range in endpoints.windows(2) {
            let (from, to) = (range[0], range[1]);
            while let Some((index, (_, curve))) = starts.next_if(|(_, (_, c))| c.start <= from) {
                active.insert((!curve.arranger, index));
            }
            while let Some(index) = ends.next_if(|&i| by_start[i].1.end <= from) {
                active.remove(&(!by_start[index].1.arranger, index));
            }
            let Some(&(_, index)) = active.last() else {
                continue;
            };
            let curve = by_start[index].1;
            curve.cc_samples(
                from,
                to,
                whole && beat(to)? == score.duration,
                |at, value| {
                    if !(0.0..=1.0).contains(&value) {
                        return Err(
                            format!("CC{cc} values must be normalized before conversion").into(),
                        );
                    }
                    let time = beat(at)?;
                    let value = level(value, 32)?;
                    for &route in &destinations {
                        score.events.push(event(time, wire::cc(route, cc, value)));
                    }
                    Ok(())
                },
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // A trim inside a ramp must seed its interpolated value. Independent native
    // controllers using the same CC must survive on distinct UMP addresses.
    #[test]
    fn carried_cc_and_independent_routes_survive_clip_override() {
        let source = br#"
{"type":"header","version":3,"document":"d","revision":"r","from":10,"to":12,"request":{"to":12}}
{"type":"track","id":"t","name":"Bass","path":{"project":"test"},"slots":[]}
{"type":"note","track":"t","data":[0,1,1,36,0.5,0.5],"clipped":true}
{"type":"note","track":"t","data":[1,2,2,38,0.5,0.5]}
{"type":"curve","track":"t","lane":"a","start":0,"end":2,"arranger":true,"target":{"kind":"midiCc","name":"CC11","channel":1,"controller":11}}
{"type":"point","data":[-1,0,true]}
{"type":"point","data":[3,1,false]}
{"type":"curve","track":"t","lane":"a","start":0.5,"end":1,"arranger":false,"target":{"kind":"midiCc","name":"CC11","channel":1,"controller":11}}
{"type":"point","data":[0.5,1,false]}
{"type":"curve","track":"t","lane":"b","start":0,"end":2,"arranger":true,"target":{"kind":"midiCc","name":"CC11","channel":2,"controller":11}}
{"type":"point","data":[0,0.125,false]}
{"type":"timing","data":[0,0,3,4]}
{"type":"timing","data":[2,2,3,4]}
{"type":"end","document":"d","revision":"r"}
"#;
        let (bytes, _) = assemble(&source[1..]).unwrap();
        let score = convert::clip::decode(&bytes, None).unwrap();
        let first = score.notes[0].route;
        let second = score.notes[1].route;
        assert_ne!(first, second);
        assert_eq!(score.notes[0].onset, Rational::from_integer(0));
        let events: Vec<_> = score
            .events
            .iter()
            .filter_map(|event| {
                let (route, cc) = wire::channel_cc(&event.words)?;
                (cc == 11).then_some((route, event.time, event.words[1]))
            })
            .collect();
        for (route, clock, value) in [
            (first, Rational::from_integer(0), 0.25),
            (first, Rational::new(1, 2), 1.0),
            (first, Rational::from_integer(1), 0.5),
            (second, Rational::from_integer(0), 0.125),
        ] {
            assert!(events.contains(&(route, clock, level(value, 32).unwrap())));
        }
        assert!(
            !events
                .iter()
                .any(|(_, beat, _)| *beat >= Rational::from_integer(2))
        );
    }
}
