package com.skyphone.overlay

import com.skyphone.overlay.capture.ScreenGeometry
import com.skyphone.overlay.input.CommandExecutor
import com.skyphone.overlay.marks.MarkProtocol
import com.skyphone.overlay.marks.MarkStream
import com.skyphone.overlay.net.SkydiveApi
import com.skyphone.overlay.webrtc.RemoteCommandUpdate
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class ScreenAnnotationsTest {
    private fun item(op: String, id: String = "a") = JSONObject().put("op", op).put("command_id", id)

    @Test fun drawingNegotiationRequiresAnAvailableWindow() {
        val off = SkydiveApi.buildHandshakeBody("sdp").getJSONObject("session")
        assertEquals(0, off.getJSONObject("computer").getJSONArray("previews").length())
        assertEquals(SkydiveApi.ANDROID_SESSION_CONTEXT, off.getString("context"))
        val on = SkydiveApi.buildHandshakeBody("sdp", marks = true).getJSONObject("session")
        assertTrue(on.getString("context").startsWith(SkydiveApi.ANDROID_SESSION_CONTEXT + " "))
        assertEquals("relative", on.getJSONObject("computer").getJSONObject("timing").getString("sleep_mode"))
        val computer = on.getJSONObject("computer")
        assertEquals("label_text", computer.getJSONArray("previews").getString(0))
        val advertised = computer.getJSONObject("drawing").getJSONArray("supported")
        for (i in 0 until advertised.length()) {
            assertTrue(MarkProtocol.supports("computer." + advertised.getString(i)))
        }
        assertFalse(MarkProtocol.supports("computer.text"))
        assertFalse(MarkProtocol.supports("computer.click"))
        assertTrue(MarkProtocol.supports("computer.annotations.clear"))
        assertTrue("annotations.clear" in MarkProtocol.types)
        assertTrue("clear" in MarkProtocol.types)
    }

    @Test fun previewIsReplacedByFinalLabelAndClearedById() {
        val stream = MarkStream()
        val preview = JSONObject("""{"at":[10,20]}""")
        assertNull(stream.preview(item("begin").put("command_type", "computer.label").put("preview", preview)))
        val first = stream.preview(item("delta").put("append", "长"))!!
        val last = stream.preview(item("delta").put("field", "text").put("append", "度"))!!
        assertEquals("长", first.getJSONObject("cmd").getString("text"))
        assertEquals("长度", last.getJSONObject("cmd").getString("text"))
        assertEquals(20, last.getJSONObject("cmd").getJSONArray("at").getInt(1))
        val mark = stream.ready("a", JSONObject("""{"type":"computer.label","drawing_id":"d","text":"长度"}"""))!!
        assertEquals("draft:a", mark.getString("remove"))
        assertEquals("d", mark.getString("id"))
        assertNull(stream.preview(item("delta").put("append", "late")))
        val clear = stream.ready("b", JSONObject("""{"type":"computer.annotations.clear","drawing_id":"d"}"""))!!
        assertEquals("d", clear.getJSONObject("cmd").getString("drawing_id"))
    }

    @Test fun typingPreviewsAreNeverDrawnAndCancelDropsDrafts() {
        val stream = MarkStream()
        assertNull(stream.preview(item("begin").put("command_type", "computer.text")))
        assertNull(stream.preview(item("delta").put("append", "private")))
        assertNull(stream.ready("a", JSONObject("""{"type":"computer.text","text":"input"}""")))
        stream.preview(item("begin").put("command_type", "computer.label"))
        assertEquals("draft:a", stream.preview(item("cancelled"))!!.getString("remove"))
        assertNull(stream.preview(item("delta").put("append", "late")))
        stream.preview(item("begin").put("command_type", "computer.label"))
        stream.ready("b", JSONObject("""{"type":"computer.clear"}"""))
        assertNull(stream.preview(item("delta").put("append", "late")))
    }

    @Test fun unsupportedDrawingsFailWithoutInputOrFalseSuccess() = runBlocking {
        val executor = CommandExecutor(
            geometryProvider = { ScreenGeometry(1140, 2616, 460, 1056, 0) },
            overlayBoundsProvider = { null },
            backendProvider = { error("unexpected physical input") },
            elapsedClock = { 1L },
            wallClock = { 1000L },
        )
        val commands = listOf("ink", "drawing.stroke", "annotations.unknown", "label", "clear").map {
            RemoteCommandUpdate(it, "ready", null, JSONObject().put("type", "computer.$it"))
        }
        val batch = executor.executeBatch(commands, 0L)
        assertEquals(0, batch.physicalActions)
        for (result in batch.results) {
            assertEquals("failed", result.getString("status"))
            assertEquals("unsupported_drawing", result.getString("code"))
        }
    }

    @Test fun drawingAcksDoNotInvokeInput() = runBlocking {
        val rendered = mutableListOf<String>()
        val executor = CommandExecutor(
            geometryProvider = { ScreenGeometry(1140, 2616, 460, 1056, 0) },
            overlayBoundsProvider = { null },
            backendProvider = { error("annotation attempted input") },
            elapsedClock = { 1L },
            wallClock = { 1000L },
            renderMark = { id, _ -> rendered.add(id); id != "bad" },
        )
        fun command(id: String, kind: String) =
            RemoteCommandUpdate(id, "ready", null, JSONObject().put("type", "computer.$kind"))
        val result = executor.executeBatch(listOf(command("a","circle"), command("b","label"), command("bad","box"), command("ink","ink"), command("clear","annotations.clear")), 0)
        assertEquals(listOf("a","b","bad","clear"), rendered)
        assertEquals(listOf("succeeded","succeeded","failed","failed","succeeded"), result.results.map { it.getString("status") })
        assertEquals(0, result.physicalActions)
    }
}
