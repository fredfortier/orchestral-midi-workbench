package com.midiworkbench.notes.internal;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.midiworkbench.notes.Wire;
import java.io.BufferedWriter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;

/** A scoped observation produced on the document thread and transferred after it completes. */
final class MidiCapture61 {
    private final Object document;
    private final EditorAdapter61 editor;
    private final AutomationAdapter61 automation;
    private final ClassLoader loader;

    MidiCapture61(Object document, EditorAdapter61 editor, Object proxy) {
        this.document = document;
        this.editor = editor;
        this.automation = new AutomationAdapter61(proxy);
        this.loader = proxy.getClass().getClassLoader();
    }

    private static Object call(Object owner, String method) throws Exception { return Reflection.call(owner, method); }
    private static Object value(Object owner, String key) throws Exception { return ProjectAdapter61.value(owner, key); }
    private static double number(Object value) { return ((Number)value).doubleValue(); }
    private static ArrayNode array() { return Wire.JSON.createArrayNode(); }
    private static ObjectNode record(String type) { return Wire.object().put("type", type); }

    private record Owner(JsonNode entity, Object track, boolean active, List<?> clips, ArrayNode curves) {}
    private record Window(double start, double end, double sourceStart, double sourceEnd,
                          double loopStart, double loopLength, boolean looped) {
        static Window clip(Object clip) throws Exception {
            double start = number(call(clip, "T1L"));
            Object loop = call(clip, "fvB");
            return new Window(start, start + number(call(clip, "GaO")), number(call(clip, "dD_")),
                    number(call(clip, "Fgm")), number(value(loop, "time")), number(value(loop, "duration")),
                    (boolean)call(clip, "YeF"));
        }
        static Window curve(JsonNode m) {
            double start = m.required("startBeats").asDouble();
            return new Window(start, start + m.required("durationBeats").asDouble(),
                    m.required("sourceStartBeats").asDouble(), m.required("sourceEndBeats").asDouble(),
                    m.required("loopStart").asDouble(), m.required("loopLength").asDouble(),
                    m.required("loopEnabled").asBoolean());
        }
        void intersect(double from, double to, SpanConsumer accept) throws Exception {
            double position = start;
            double source = sourceStart;
            double limit = Math.min(to, end);
            while (position < limit) {
                double length = Math.min(limit-position, (looped ? loopStart+loopLength : sourceEnd)-source);
                if (!Double.isFinite(length) || length <= 0 || position+length <= position)
                    throw new IllegalStateException("Unsupported clip source/loop mapping");
                double first = Math.max(position, from);
                if (first < position+length)
                    accept.span(first, source+first-position, source+length, source);
                position += length;
                if (!looped) break;
                source = loopStart;
                if (position+loopLength <= from) {
                    if (!Double.isFinite(loopLength) || loopLength <= 0)
                        throw new IllegalStateException("Unsupported clip loop length");
                    position += Math.floor((from-position)/loopLength)*loopLength;
                }
            }
        }
    }
    @FunctionalInterface
    private interface SpanConsumer {
        void span(double position, double from, double to, double occurrenceStart) throws Exception;
    }

    private static void line(BufferedWriter writer, ObjectNode node) throws Exception {
        writer.write(node.toString());
        writer.newLine();
    }

    Path read(JsonNode request, String generation) throws Exception {
        String revision = editor.nativeRevision(document);
        JsonNode entities = new Entity61(document).observe(com.fasterxml.jackson.databind.node.NullNode.instance, false);
        Map<JsonNode, Boolean> candidates = new LinkedHashMap<>();
        collect(entities, true, candidates);
        Map<JsonNode, Boolean> scope = new LinkedHashMap<>();
        JsonNode selectors = request.required("tracks");
        if (selectors.isEmpty()) scope.putAll(candidates);
        for (JsonNode selector : selectors) {
            List<JsonNode> matches = candidates.keySet().stream().filter(e -> matches(selector, e)).toList();
            if (matches.size() != 1)
                throw new IllegalArgumentException("Capture track/group selector must resolve uniquely: " + selector);
            JsonNode selected = matches.getFirst();
            List<JsonNode> prefix = elements(selected.required("path"));
            candidates.forEach((entity, active) -> {
                List<JsonNode> path = elements(entity.required("path"));
                if (path.size() >= prefix.size() && path.subList(0, prefix.size()).equals(prefix))
                    scope.put(entity, active);
            });
        }
        boolean includeInactive = request.required("includeInactive").asBoolean();
        double from = request.required("from").isNull() ? 0 : request.required("from").asDouble();
        boolean bounded = !request.required("to").isNull();
        double to = bounded ? request.required("to").asDouble() : 0;
        List<Owner> owners = new ArrayList<>();
        for (var entry : scope.entrySet()) {
            JsonNode entity = entry.getKey();
            if (!includeInactive && !entry.getValue()) {
                owners.add(new Owner(entity, null, false, List.of(), array()));
                continue;
            }
            Object nativeOwner = ProjectAddress61.resolveNative(entity.required("path"), document, loader);
            Object track = entity.required("kind").asText().equals("group") ? call(nativeOwner, "DQP") : nativeOwner;
            List<?> clips = editor.arrangerClips(track, from, bounded ? to : Double.POSITIVE_INFINITY);
            ArrayNode curves = automation.readArrangerForExport(document, track, from, bounded ? to : Double.POSITIVE_INFINITY);
            owners.add(new Owner(entity, track, entry.getValue(), clips, curves));
            if (!bounded) {
                for (Object clip : clips) to = Math.max(to, Window.clip(clip).end());
                for (JsonNode curve : curves) {
                    if (curve.required("placement").asText().equals("clip")) to = Math.max(to, Window.curve(curve.required("mapping")).end());
                    else for (JsonNode point : curve.required("points")) to = Math.max(to, point.required("time").asDouble());
                }
            }
        }
        Path result = Files.createTempFile("workbench-midi-capture-", ".jsonl");
        boolean complete = false;
        try {
            try (BufferedWriter writer = Files.newBufferedWriter(result)) {
                line(writer, record("header").put("version", 3).put("document", generation)
                        .put("revision", revision).put("from", from).put("to", to).set("request", request));
                for (Owner owner : owners) {
                    JsonNode metadata = owner.entity().required("metadata");
                    if (owner.track() == null) {
                        line(writer, record("excluded").set("path", owner.entity().required("path")));
                        continue;
                    }
                    String id = metadata.required("id").asText();
                    ObjectNode track = record("track").put("id", id).put("name", metadata.required("name").asText());
                    track.set("path", owner.entity().required("path"));
                    ArrayNode slots = track.putArray("slots");
                    collectSlots(owner.entity(), slots);
                    line(writer, track);
                    for (Object clip : owner.clips()) {
                        Window window = Window.clip(clip);
                        window.intersect(from, to, (position, a, b, origin) ->
                                editor.writeExportNotes(clip, id, position-from, a, b, origin, writer));
                    }
                    for (JsonNode curve : owner.curves()) {
                        if (curve.required("placement").asText().equals("arranger"))
                            writeCurve(writer, id, curve, 0, from, to, true);
                        else Window.curve(curve.required("mapping")).intersect(from, to, (position, a, b, origin) ->
                                writeCurve(writer, id, curve, position-from, a, b, false));
                    }
                }
                globals(writer, from, to);
                if (!revision.equals(editor.nativeRevision(document)) || !generation.equals(editor.currentProjectGeneration()))
                    throw new IllegalStateException("Document changed during capture");
                line(writer, record("end").put("document", generation).put("revision", revision));
            }
            complete = true;
            return result;
        } finally {
            if (!complete) Files.deleteIfExists(result);
        }
    }

    private static void collect(JsonNode entity, boolean active, Map<JsonNode, Boolean> owners) {
        String kind = entity.required("kind").asText();
        if (kind.equals("track") || kind.equals("group")) {
            active &= entity.required("metadata").required("active").asBoolean();
            owners.put(entity, active);
        }
        for (JsonNode child : entity.required("children")) {
            String childKind = child.required("kind").asText();
            if (childKind.equals("track") || childKind.equals("group")) collect(child, active, owners);
        }
    }

    private static List<JsonNode> elements(JsonNode path) {
        List<JsonNode> nodes = new ArrayList<>();
        path.required("elements").forEach(nodes::add);
        return nodes;
    }

    private static boolean matches(JsonNode selector, JsonNode entity) {
        if (selector.isTextual()) return entity.required("metadata").required("name").asText().equals(selector.textValue());
        JsonNode actual = entity.required("path");
        if (!selector.required("project").equals(actual.required("project"))) return false;
        List<JsonNode> expected = elements(selector), observed = elements(actual);
        if (expected.size() != observed.size()) return false;
        for (int i=0; i<expected.size(); i++) {
            JsonNode a=expected.get(i), b=observed.get(i);
            if (!a.required("kind").equals(b.required("kind")) || !a.required("name").equals(b.required("name"))
                    || (a.hasNonNull("nativeId") && !a.get("nativeId").equals(b.get("nativeId")))) return false;
        }
        return true;
    }

    private static void collectSlots(JsonNode entity, ArrayNode slots) {
        String kind = entity.required("kind").asText();
        if (kind.equals("layerChain") || kind.equals("choice")) {
            JsonNode metadata = entity.required("metadata");
            ObjectNode slot = slots.addObject().put("name", metadata.required("name").asText());
            if (metadata.has("channel")) slot.set("channel", metadata.get("channel"));
            for (JsonNode child : entity.required("children")) {
                JsonNode device = child.required("metadata");
                for (String field : List.of("channelFilter", "channelMap"))
                    if (device.has(field) && !slot.has(field)) {
                        slot.set(field, device.get(field));
                        slot.put(field+"Active", device.path("routingEnabled").asBoolean() && device.path("routingActive").asBoolean());
                    }
            }
        }
        for (JsonNode child : entity.required("children")) {
            String childKind=child.required("kind").asText();
            if (!List.of("group","track","clip","launcherClip","automationLane").contains(childKind))
                collectSlots(child, slots);
        }
    }

    private static void writeCurve(BufferedWriter writer, String track, JsonNode curve, double at,
                                   double from, double to, boolean arranger) throws Exception {
        JsonNode points = curve.required("points");
        if (points.isEmpty()) return;
        ObjectNode target = ((ObjectNode)curve.required("target")).deepCopy();
        target.remove(List.of("nativeParameterId", "pointType", "domain", "min", "max"));
        ObjectNode out=record("curve").put("track",track).put("lane",curve.required("lane").asText())
                .put("start",at).put("end",at+to-from).put("arranger",arranger);
        out.set("target",target);
        line(writer,out);
        int first=0;
        while (first+1<points.size() && points.get(first+1).required("time").asDouble()<from) first++;
        for (int i=first; i<points.size(); i++) {
            JsonNode p=points.get(i);
            line(writer,record("point").set("data", compactPoint(p, at+p.required("time").asDouble()-from)));
            if (p.required("time").asDouble()>to) break;
        }
    }

    static ArrayNode compactPoint(JsonNode point, double time) {
        ArrayNode data=array().add(time).add(point.required("value")).add(point.required("interpolation").asText().equals("LINEAR"));
        if (point.required("curvature").asDouble()!=0 || point.required("spread").asDouble()!=0)
            data.add(point.required("curvature")).add(point.required("spread"));
        return data;
    }

    private void globals(BufferedWriter writer, double from, double to) throws Exception {
        Object transport=call(document,"Nh"), signature=call(transport,"IFc");
        Class<?> helper=Class.forName("RYK",true,document.getClass().getClassLoader());
        var num=Reflection.method(helper,"tGW",int.class);var den=Reflection.method(helper,"ncc",int.class);
        TreeSet<Double> changes=new TreeSet<>();
        changes.add(from);changes.add(to);
        for(Object point:(List<?>)call(call(transport,"qYu"),"v33")) {
            double beat=number(value(point,"time"));
            if(beat>from && beat<to) changes.add(beat);
        }
        double secondsAtStart=number(Reflection.call(transport,"EwU",new Class<?>[]{double.class},from));
        TimingOutput output = new TimingOutput(writer);
        double next=from;
        for(double boundary:changes) {
            while(next<boundary) {
                output.accept(timing(transport,signature,num,den,from,secondsAtStart,next));
                next+=0.0625;
            }
            output.accept(timing(transport,signature,num,den,from,secondsAtStart,boundary));
            if(next==boundary) next+=0.0625;
        }
        output.finish();
    }

    private record Clock(double beat, double seconds, int numerator, int denominator) {}

    /** Emit endpoints of a constant clock run, retaining meter boundaries. */
    private static final class TimingOutput {
        private final BufferedWriter writer;
        private Clock anchor;
        private Clock previous;

        TimingOutput(BufferedWriter writer) { this.writer=writer; }

        void accept(Clock current) throws Exception {
            if (anchor == null) {
                emit(current);
            } else if (previous.beat() > anchor.beat()) {
                double predicted = anchor.seconds() + (previous.seconds()-anchor.seconds())
                        * (current.beat()-anchor.beat())/(previous.beat()-anchor.beat());
                if (Math.abs(current.seconds()-predicted) > 1e-9) emit(previous);
            }
            if (current.numerator()!=anchor.numerator() || current.denominator()!=anchor.denominator()) emit(current);
            previous=current;
        }

        void finish() throws Exception { if (previous != anchor) emit(previous); }

        private void emit(Clock sample) throws Exception {
            line(writer,record("timing").set("data",array().add(sample.beat()).add(sample.seconds())
                    .add(sample.numerator()).add(sample.denominator())));
            anchor=sample;
        }
    }

    private static Clock timing(Object transport,Object signature,java.lang.reflect.Method num,
            java.lang.reflect.Method den,double from,double secondsAtStart,double beat) throws Exception {
        Object point=Reflection.call(signature,"j_",new Class<?>[]{double.class},beat);
        int packed=((Number)call(point==null?signature:point,point==null?"tGW":"v33")).intValue();
        double seconds=number(Reflection.call(transport,"EwU",new Class<?>[]{double.class},beat))-secondsAtStart;
        return new Clock(beat-from,seconds,((Number)num.invoke(null,packed)).intValue(),
                ((Number)den.invoke(null,packed)).intValue());
    }
}
