package com.skyphone.overlay.input

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.os.PersistableBundle
import java.util.UUID

/** Only constructed inside the privileged app_process. */
internal class RootClipboard {
    private val manager by lazy {
        // app_process has no Application. Use the platform ClipboardManager to handle
        // the different clipboard service signatures across Android releases.
        val thread = Class.forName("android.app.ActivityThread")
        val instance = thread.getMethod("systemMain").invoke(null)
        val context = thread.getMethod("getSystemContext").invoke(instance) as Context
        context.getSystemService(ClipboardManager::class.java)
    }

    fun paste(text: String, pressPaste: () -> Boolean): Boolean = verifiedPaste(
        write = { marker ->
            val clip = ClipData.newPlainText("Skyphone", text)
            clip.description.extras = PersistableBundle().apply {
                putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true)
                putString(WRITE_MARKER, marker)
            }
            manager.setPrimaryClip(clip)
        },
        readMarker = { manager.primaryClipDescription?.extras?.getString(WRITE_MARKER) },
        pressPaste = pressPaste,
    )

    private companion object {
        const val WRITE_MARKER = "com.skyphone.overlay.write_id"
    }
}

// Android can silently reject setPrimaryClip. Match this write's marker without
// reading the user's previous clipboard text or sending any clipboard data back.
internal fun verifiedPaste(
    write: (String) -> Unit,
    readMarker: () -> String?,
    pressPaste: () -> Boolean,
): Boolean {
    val marker = UUID.randomUUID().toString()
    try {
        write(marker)
        if (readMarker() != marker) return false
    } catch (_: Exception) {
        return false
    }
    return pressPaste()
}
