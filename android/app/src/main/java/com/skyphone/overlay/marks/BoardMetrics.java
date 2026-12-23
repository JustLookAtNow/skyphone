package com.skyphone.overlay.marks;

/** Pure geometry and timing used by the overlay and JVM tests. */
final class BoardMetrics {
    private BoardMetrics() {}

    static final String REPLY_TRANSPARENCY = "reply_transparency";
    static final int MAX_TRANSPARENCY = 70;

    static float labelAlpha(float fade, int transparency) {
        return fade * (100 - Math.max(0, Math.min(MAX_TRANSPARENCY, transparency))) / 100f;
    }

    static float scale(float pixels, float wire) {
        return pixels / wire;
    }

    static boolean sameOrientation(float sx, float sy) {
        return sy > 0 && Math.abs(sx / sy - 1) <= 0.12f;
    }

    static float labelPosition(float wirePosition, float scale, float min, float max) {
        return Math.max(min, Math.min(max, wirePosition * scale));
    }

    static long expiresAt(long born, int seconds, boolean label, int length) {
        if (seconds > 0) return born + seconds * 1000L;
        return born + (label ? Math.min(45_000L, 12_000L + length * 180L) : 12_500L);
    }
}
