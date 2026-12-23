package com.skyphone.overlay.marks

import org.junit.Assert.*
import org.junit.Test

class BoardMetricsTest {
    @Test fun videoCoordinatesMapToDisplayAndRespectInsets() {
        val sx = BoardMetrics.scale(1140f, 460f)
        val sy = BoardMetrics.scale(2616f, 1056f)
        assertTrue(BoardMetrics.sameOrientation(sx, sy))
        assertFalse(BoardMetrics.sameOrientation(2616f / 460, 1140f / 1056))
        assertEquals(570f, BoardMetrics.labelPosition(230f, sx, 20f, 920f), .01f)
        assertEquals(1308f, BoardMetrics.labelPosition(528f, sy, 72f, 2310f), .01f)
        assertEquals(72f, BoardMetrics.labelPosition(-1f, sy, 72f, 2310f), .01f)
        assertEquals(920f, BoardMetrics.labelPosition(460f, sx, 20f, 920f), .01f)
    }

    @Test fun replyTransparencyScalesTheExistingFadeAndKeepsTextVisible() {
        assertEquals(1f, BoardMetrics.labelAlpha(1f, 0), 0f)
        assertEquals(.6f, BoardMetrics.labelAlpha(1f, 40), 0f)
        assertEquals(.15f, BoardMetrics.labelAlpha(.5f, 70), 0f)
        assertEquals(.3f, BoardMetrics.labelAlpha(1f, 100), 0f)
    }

    @Test fun expiryUsesBirthTimeLabelLengthAndUserOverride() {
        assertEquals(13_500L, BoardMetrics.expiresAt(1000, 0, false, 22))
        assertEquals(14_800L, BoardMetrics.expiresAt(1000, 0, true, 10))
        assertEquals(46_000L, BoardMetrics.expiresAt(1000, 0, true, 4096))
        assertEquals(6_000L, BoardMetrics.expiresAt(1000, 5, true, 4096))
    }
}
