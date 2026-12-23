package com.skyphone.overlay

import com.skyphone.overlay.webrtc.RemoteCommandUpdate
import com.skyphone.overlay.webrtc.RtcEvent
import com.skyphone.overlay.webrtc.SessionReplies
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class SessionRepliesTest {
    private val replies = SessionReplies()

    private fun commands(vararg messages: String) {
        replies.accept(RtcEvent.CommandBatch(null, messages.mapIndexed { index, raw ->
            RemoteCommandUpdate("cmd_$index", "ready", null, JSONObject(raw))
        }, 0L))
    }

    @Test
    fun inkCanSpanBatchesAndTakesPriorityOverStatusLabels() {
        commands("""{"type":"computer.label","text":"正在查询"}""")
        assertEquals("正在查询", replies.text)
        commands("""{"type":"computer.ink","tool":"text1","text":"已找到两条线路。","points":["30,20"]}""")
        commands("""{"type":"computer.ink","tool":"text1","text":"地铁更快。"}""",
            """{"type":"computer.stop"}""")
        replies.accept(RtcEvent.DisplayUpdate(JSONObject("""{"type":"computer.label.updated","label":"完成"}""")))
        assertEquals("已找到两条线路。\n地铁更快。", replies.text)
        replies.accept(RtcEvent.Speaking(true))
        assertEquals("已找到两条线路。\n地铁更快。", replies.text)
        commands("""{"type":"computer.ink","tool":"text1","text":"需要换乘一次。"}""")
        assertEquals("需要换乘一次。", replies.text)
    }

    @Test
    fun statusUpdatesAndExplicitClears() {
        for (field in listOf(""""label":"搜索中"""", """"label":{"text":"搜索中"}""", """"text":"搜索中"""")) {
            replies.accept(RtcEvent.DisplayUpdate(JSONObject("""{"type":"computer.label.updated",$field}""")))
            assertEquals("搜索中", replies.text)
            commands("""{"type":"computer.clear"}""")
            assertEquals("", replies.text)
        }
        commands("""{"type":"computer.ink","tool":"text1","text":"完成"}""")
        replies.accept(RtcEvent.DisplayUpdate(JSONObject("""{"type":"annotations.clear"}""")))
        assertEquals("", replies.text)
    }

    @Test
    fun keyboardInputAndNonTextMarksNeverBecomeReplies() {
        commands(
            """{"type":"computer.text","text":"输入内容"}""",
            """{"type":"computer.type","text":"输入内容"}""",
            """{"type":"computer.ink","tool":"pen","text":"画笔"}""",
            """{"type":"computer.ink","tool":"text1","text":null}""",
            """{"type":"computer.hangup"}""",
            """{"type":"computer.label","text":"会话已结束"}""",
        )
        assertEquals("", replies.text)
    }
}
