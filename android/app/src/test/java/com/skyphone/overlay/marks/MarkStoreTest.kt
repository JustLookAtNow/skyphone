package com.skyphone.overlay.marks

import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class MarkStoreTest {
    private val stream = MarkStream()
    private val store = MarkStore()

    private fun deliver(message: JSONObject?, at: Long = 0) {
        if (message != null) store.accept(message.put("w", 480).put("h", 1056), at, 5)
    }

    private fun preview(op: String, append: String = "") {
        deliver(stream.preview(JSONObject().put("command_id", "a")
            .put("command_type", "computer.label").put("op", op).put("append", append)))
    }

    @Test fun finalReplacesTheDraftAndUpdatesReuseTheSameDrawing() {
        preview("begin")
        preview("delta", "你")
        preview("delta", "好")
        assertEquals("你好", store.caption())
        deliver(stream.ready("a", JSONObject("""{"type":"computer.label","drawing_id":"d","text":"你好！"}""")))
        assertEquals("你好！", store.caption())
        deliver(stream.ready("b", JSONObject("""{"type":"computer.label","drawing_id":"d","text":"更新"}""")))
        assertEquals("更新", store.caption())
        assertEquals(1, store.values().size)
    }

    @Test fun onlyVisibleLabelsBecomeCaptionsAndClearingOnePreservesShapes() {
        deliver(stream.ready("a", JSONObject("""{"type":"computer.label","text":"第一行"}""")))
        deliver(stream.ready("c", JSONObject("""{"type":"computer.circle","radius":10}""")))
        deliver(stream.ready("b", JSONObject("""{"type":"computer.label","text":"第二行"}""")))
        deliver(stream.ready("input", JSONObject("""{"type":"computer.text","text":"私密输入"}""")))
        assertEquals("第一行\n第二行", store.caption())
        deliver(stream.ready("x", JSONObject("""{"type":"computer.annotations.clear","drawing_id":"a"}""")))
        assertEquals("第二行", store.caption())
        assertEquals(2, store.values().size)
        deliver(stream.ready("y", JSONObject("""{"type":"computer.clear"}""")))
        assertTrue(store.isEmpty())
        assertEquals("", store.caption())
    }

    @Test fun cancellationAndExpiryRemoveOnlyTheirOwnCaption() {
        deliver(stream.ready("label", JSONObject("""{"type":"computer.label","text":"已完成"}""")), 100)
        preview("begin")
        preview("delta", "预览")
        assertEquals("已完成\n预览", store.caption())
        preview("cancelled")
        assertEquals("已完成", store.caption())
        assertFalse(store.expire(5099))
        assertTrue(store.expire(5100))
        assertEquals("", store.caption())
    }
}
