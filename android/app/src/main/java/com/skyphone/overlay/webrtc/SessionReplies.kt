package com.skyphone.overlay.webrtc

import org.json.JSONObject

/** Only display commands carry replies. computer.text is input for the foreground app. */
internal class SessionReplies {
    var text = ""
        private set
    private var hasAnswer = false

    fun accept(event: RtcEvent) {
        when (event) {
            is RtcEvent.DisplayUpdate -> display(event.raw)
            is RtcEvent.CommandBatch -> for (update in event.updates) {
                if (update.command.optString("type") == "computer.hangup") break
                display(update.command)
            }
            is RtcEvent.InputAccepted, is RtcEvent.SessionCreated -> hasAnswer = false
            is RtcEvent.Speaking -> if (event.active) hasAnswer = false
            else -> Unit
        }
    }

    private fun display(command: JSONObject) {
        when (val type = command.optString("type")) {
            "computer.ink", "computer.text1" -> {
                if (type == "computer.ink" && command.optString("tool") != "text1") return
                val line = (command.opt("text") as? String)?.trim()?.takeIf { it.isNotEmpty() } ?: return
                // One answer can span multiple ink commands, even across batches.
                text = if (hasAnswer) "$text\n$line" else line
                hasAnswer = true
            }
            "computer.label", "computer.label.updated" -> {
                if (hasAnswer) return
                val label = command.opt("label")
                text = (label as? String ?: (label as? JSONObject)?.opt("text") as? String
                    ?: command.opt("text") as? String ?: return).trim()
            }
            "annotations.clear", "computer.annotations.clear", "computer.clear" -> {
                text = ""
                hasAnswer = false
            }
        }
    }
}
