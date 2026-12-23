package com.skyphone.overlay.marks

import org.json.JSONArray
import org.json.JSONObject

/** Vector commands never enter the Android input path. Drafts have no command result. */
object MarkProtocol {
    val types = listOf("label", "box", "rect", "fill", "platter", "line", "circle", "arc", "polyline", "clear", "annotations.clear")
    fun supports(type: String) = type.startsWith("computer.") && type.removePrefix("computer.") in types

    fun isDrawing(cmd: JSONObject): Boolean {
        val type = cmd.optString("type")
        return supports(type) || type == "computer.ink" || type.startsWith("computer.ink.") ||
            type.startsWith("computer.drawing") || type.startsWith("computer.annotations.") || cmd.has("drawing_id")
    }

    fun enable(session: JSONObject) {
        session.getJSONObject("computer")
            .put("drawing", JSONObject().put("supported", JSONArray(types)))
            .put("previews", JSONArray().put("label_text"))
        session.put("context", session.optString("context") + " Use incoming video pixels for drawings. " +
            "Answer questions in the user's language using short visible computer.label messages. " +
            "When asked for guidance, circle or highlight the target and put a short label in free space. " +
            "Only use computer.text for intentional input into an app. When only explaining or marking, " +
            "do not tap. Clear obsolete annotations when requested or when the screen changes.")
    }
}

class MarkStream {
    private val drafts = linkedMapOf<String, JSONObject>()
    fun reset() = drafts.clear()

    fun preview(item: JSONObject): JSONObject? {
        val id = item.optString("command_id")
        if (id.isBlank()) return null
        return when (item.optString("op")) {
            "begin" -> {
                if (item.optString("command_type") == "computer.label") {
                    if (drafts.size >= 16) drafts.remove(drafts.keys.first())
                    drafts[id] = (item.optJSONObject("preview") ?: JSONObject()).put("type", "computer.label")
                }
                null
            }
            "delta" -> {
                if (item.optString("field", "text") != "text") return null
                val draft = drafts[id] ?: return null
                val text = draft.optString("text") + item.optString("append")
                if (text.length > 4096) return null
                draft.put("text", text)
                JSONObject().put("id", "draft:$id").put("cmd", JSONObject(draft.toString()))
            }
            "cancelled", "cancel" -> drafts.remove(id)?.let { JSONObject().put("remove", "draft:$id") }
            else -> null
        }
    }

    fun ready(id: String, cmd: JSONObject): JSONObject? {
        val type = cmd.optString("type")
        if (!MarkProtocol.supports(type)) return null
        val key = cmd.optString("drawing_id").ifBlank { id }
        val msg = JSONObject().put("cmd", cmd).put("id", key)
        if (drafts.remove(id) != null) msg.put("remove", "draft:$id")
        if (type.endsWith(".clear") && !cmd.has("drawing_id")) reset()
        return msg
    }
}
