package com.skyphone.overlay

import com.skyphone.overlay.input.verifiedPaste
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class RootClipboardTest {
    @Test
    fun silentRejectionCannotPasteThePreviousWrite() {
        var current: String? = null
        var pastes = 0
        fun press(): Boolean { pastes++; return true }
        assertTrue(verifiedPaste({ current = it }, { current }, ::press))
        assertFalse(verifiedPaste({}, { current }, ::press))
        assertEquals(1, pastes)
    }

    @Test
    fun missingMetadataAndExceptionsPreventTheKeyEvent() {
        fun unexpected(): Boolean = throw AssertionError("paste must not run")
        assertFalse(verifiedPaste({}, { null }, ::unexpected))
        assertFalse(verifiedPaste({ throw SecurityException() }, { null }, ::unexpected))
        assertFalse(verifiedPaste({}, { throw SecurityException() }, ::unexpected))
    }

    @Test
    fun rejectedKeyIsNotReportedAsSuccessful() {
        var current: String? = null
        assertFalse(verifiedPaste({ current = it }, { current }, { false }))
    }
}
