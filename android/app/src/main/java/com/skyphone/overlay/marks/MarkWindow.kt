package com.skyphone.overlay.marks

import android.content.Context
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.hardware.input.InputManager
import android.provider.Settings
import android.view.Display
import android.view.Gravity
import android.view.WindowManager
import android.view.WindowManager.LayoutParams
import com.skyphone.overlay.capture.Geometry
import com.skyphone.overlay.ui.SessionOverlay
import org.json.JSONObject
import java.lang.ref.WeakReference
import java.util.function.Consumer

/** One window for annotations and optional phone session controls. Main thread only. */
internal class MarkWindow private constructor(private val app: Context, stop: (() -> Unit)?) : AutoCloseable {
    companion object {
        const val REPLY_TRANSPARENCY = BoardMetrics.REPLY_TRANSPARENCY
        const val MAX_TRANSPARENCY = BoardMetrics.MAX_TRANSPARENCY
        private var active: WeakReference<MarkWindow>? = null
        val current: MarkWindow? get() = active?.get()
        fun open(context: Context, stop: (() -> Unit)? = null): MarkWindow? {
            if (current != null || !Settings.canDrawOverlays(context)) return null
            return runCatching { MarkWindow(context.applicationContext, stop) }.getOrNull()?.also { active = WeakReference(it) }
        }
    }
    private val prefs = app.getSharedPreferences("skyphone_prefs", Context.MODE_PRIVATE)
    private val display = app.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
    private val ctx = app.createDisplayContext(display).createWindowContext(LayoutParams.TYPE_APPLICATION_OVERLAY, null)
    private val wm = ctx.getSystemService(WindowManager::class.java)
    val controls = stop?.let { SessionOverlay(ctx, it) }
    val annotationsEnabled get() = prefs.getBoolean("marks_text", true) || prefs.getBoolean("marks_shapes", true)
    private val board = Board(ctx)
    private val root = controls ?: board
    private val stream = MarkStream()
    init {
        if (controls != null) {
            controls.addView(board, 0)
            board.captions = Consumer(controls::setCaption)
            redraw()
        }
        val params = LayoutParams(-1, -1, LayoutParams.TYPE_APPLICATION_OVERLAY,
            LayoutParams.FLAG_NOT_FOCUSABLE or
            LayoutParams.FLAG_LAYOUT_IN_SCREEN or LayoutParams.FLAG_HARDWARE_ACCELERATED,
            PixelFormat.TRANSLUCENT).apply {
            setFitInsetsTypes(0)
            layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            gravity = Gravity.TOP or Gravity.START
            alpha = minOf(.79f, ctx.getSystemService(InputManager::class.java).maximumObscuringOpacityForTouch)
            if (controls == null) flags = flags or LayoutParams.FLAG_NOT_TOUCHABLE
            title = if (controls == null) "Skyphone Marks" else "Skyphone"
        }
        wm.addView(root, params)
    }
    val attached get() = root.isAttachedToWindow
    fun redraw() {
        val alpha = BoardMetrics.labelAlpha(1f, prefs.getInt(REPLY_TRANSPARENCY, 0))
        controls?.setCaptionStyle(prefs.getInt("marks_size", 16), alpha)
        board.invalidate()
    }
    fun size() = "${board.width} ${board.height}"
    fun accept(msg: JSONObject): Boolean {
        if (current !== this || !attached) return false
        val kind = msg.optJSONObject("cmd")?.optString("type").orEmpty()
        if (kind.isNotBlank() && !MarkProtocol.supports(kind)) return false
        if (kind.isNotBlank() && !kind.endsWith(".clear")) {
            val setting = if (kind == "computer.label") "marks_text" else "marks_shapes"
            if (!prefs.getBoolean(setting, true)) return true
        }
        return runCatching { board.accept(msg); true }.getOrDefault(false)
    }
    private fun local(packet: JSONObject): Boolean {
        val geo = Geometry.current(app)
        return accept(packet.put("w", geo.videoW).put("h", geo.videoH))
    }
    fun preview(item: JSONObject) { stream.preview(item)?.let { local(it) } }
    fun ready(id: String, command: JSONObject) = stream.ready(id, command)?.let(::local) == true
    fun clear() {
        stream.reset()
        board.clearMarks()
    }
    override fun close() {
        if (current !== this) return
        active = null
        clear()
        if (root.parent != null) runCatching { wm.removeViewImmediate(root) }
    }
}
