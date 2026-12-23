package com.skyphone.overlay.marks;

import java.util.Collection;
import java.util.LinkedHashMap;
import java.util.StringJoiner;
import org.json.JSONObject;

/** The same live drawings back both the screen annotations and the session captions. */
final class MarkStore {
    private final LinkedHashMap<String, Mark> marks = new LinkedHashMap<>();

    static final class Mark {
        final JSONObject data;
        final String kind;
        final float w, h;
        final long expires;

        Mark(JSONObject msg, long now, int duration) {
            data = msg.optJSONObject("cmd");
            kind = data.optString("type").replaceFirst("^computer[.]", "");
            w = (float) msg.optDouble("w", 0);
            h = (float) msg.optDouble("h", 0);
            if (!(w > 0 && h > 0 && w <= 8192 && h <= 8192)) throw new IllegalArgumentException();
            expires = BoardMetrics.expiresAt(now, duration, "label".equals(kind), data.optString("text").length());
        }

        String text() {
            String text = data.optString("text", "").trim();
            return text.length() > 2048 ? text.substring(0, 2048) : text;
        }
    }

    void accept(JSONObject msg, long now, int duration) {
        if (msg.has("remove")) marks.remove(msg.optString("remove"));
        if (!msg.has("cmd")) return;
        Mark mark = new Mark(msg, now, duration);
        if (mark.kind.equals("annotations.clear") || mark.kind.equals("clear")) {
            String target = mark.data.optString("drawing_id", "");
            if (target.isEmpty()) clear(); else marks.remove(target);
            return;
        }
        marks.put(msg.optString("id", ""), mark);
        if (marks.size() > 64) marks.remove(marks.keySet().iterator().next());
    }

    String caption() {
        StringJoiner lines = new StringJoiner("\n");
        for (Mark mark : marks.values()) {
            if (!"label".equals(mark.kind)) continue;
            String text = mark.text();
            if (!text.isEmpty()) lines.add(text);
        }
        return lines.toString();
    }

    boolean expire(long now) { return marks.values().removeIf(mark -> mark.expires <= now); }
    Collection<Mark> values() { return marks.values(); }
    boolean isEmpty() { return marks.isEmpty(); }
    void clear() { marks.clear(); }
}
