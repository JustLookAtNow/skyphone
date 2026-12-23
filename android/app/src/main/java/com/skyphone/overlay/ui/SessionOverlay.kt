package com.skyphone.overlay.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.Rect
import android.hardware.display.DisplayManager
import android.text.format.DateUtils
import android.view.Display
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowInsets
import android.view.WindowManager
import android.view.WindowManager.LayoutParams
import android.widget.Chronometer
import androidx.core.view.isVisible
import com.skyphone.overlay.OverlayLog
import kotlin.math.abs
import kotlin.math.roundToInt

internal class SessionOverlay private constructor(context: Context, stop: () -> Unit) {
    private val location = IntArray(2)
    private val screenBounds = Rect()
    private val windows = context.getSystemService(WindowManager::class.java)
    private val params = LayoutParams(
        WRAP_CONTENT, WRAP_CONTENT, LayoutParams.TYPE_APPLICATION_OVERLAY,
        LayoutParams.FLAG_NOT_FOCUSABLE, PixelFormat.TRANSLUCENT,
    ).apply {
        gravity = Gravity.TOP or Gravity.END
        x = context.dp(12)
        y = context.dp(56)
        title = "Skyphone"
    }
    private val timer = Chronometer(context).apply {
        text = DateUtils.formatElapsedTime(0L)
        textSize = 16f
        fontFeatureSettings = "tnum"
        setTextColor(context.ink)
        setSingleLine()
        setPadding(context.dp(10), 0, context.dp(10), 0)
    }
    private val muted = context.label("已静音", 13, context.alert).apply {
        visibility = View.GONE
        setPadding(context.dp(6), 0, context.dp(6), 0)
    }
    private val handle = context.stack(false).apply {
        setPadding(context.dp(10), 0, context.dp(10), 0)
        put(Brand(context), w = context.dp(24), h = context.dp(24))
        put(timer, w = WRAP_CONTENT)
        put(muted, w = WRAP_CONTENT)
        contentDescription = "收起计时"
        action {
            timer.isVisible = !timer.isVisible
            contentDescription = if (timer.isVisible) "收起计时" else "展开计时"
        }
    }
    private val root = context.stack(false).apply {
        background = context.shape(context.paper, 28, border = true)
        val padding = context.dp(4)
        setPadding(padding, padding, padding, padding)
        put(handle, w = WRAP_CONTENT)
        put(context.label("停止", 15, Color.WHITE, true).apply {
            contentDescription = "停止会话"
            action(0xffc8322b.toInt(), click = stop)
            setPadding(context.dp(14), 0, context.dp(14), 0)
        }, w = WRAP_CONTENT)
    }
    val attached get() = root.isAttachedToWindow

    init {
        enableDragging()
        root.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> reposition() }
        windows.addView(root, params)
    }

    fun setMuted(value: Boolean) {
        muted.isVisible = value
    }

    fun startTimer(firstReadyAt: Long) {
        timer.base = firstReadyAt
        timer.start()
    }

    @SuppressLint("ClickableViewAccessibility") // Taps use performClick, including accessibility actions.
    private fun enableDragging() {
        val slop = ViewConfiguration.get(handle.context).scaledTouchSlop
        var downX = 0f
        var downY = 0f
        var startX = 0
        var startY = 0
        var dragging = false
        handle.setOnTouchListener { view, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    downX = event.rawX
                    downY = event.rawY
                    startX = params.x
                    startY = params.y
                    dragging = false
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = (event.rawX - downX).roundToInt()
                    val dy = (event.rawY - downY).roundToInt()
                    if (abs(dx) > slop || abs(dy) > slop) dragging = true
                    val offsetX = if (view.layoutDirection == View.LAYOUT_DIRECTION_RTL) dx else -dx
                    if (dragging) position(startX + offsetX, startY + dy)
                }
                MotionEvent.ACTION_UP -> if (!dragging) view.performClick()
            }
            true
        }
    }

    fun reposition() = position(params.x, params.y)

    private fun position(x: Int, y: Int) {
        if (!attached) return
        val metrics = windows.currentWindowMetrics
        val bars = metrics.windowInsets.getInsetsIgnoringVisibility(
            WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
        val maxX = metrics.bounds.width() - bars.left - bars.right - root.width
        val maxY = metrics.bounds.height() - bars.top - bars.bottom - root.height
        val nextX = x.coerceIn(0, maxX.coerceAtLeast(0))
        val nextY = y.coerceIn(0, maxY.coerceAtLeast(0))
        if (params.x == nextX && params.y == nextY) return
        params.x = nextX
        params.y = nextY
        windows.updateViewLayout(root, params)
    }

    fun bounds(): Rect? {
        if (!root.isShown) return null
        root.getLocationOnScreen(location)
        val (x, y) = location
        screenBounds.set(x, y, x + root.width, y + root.height)
        return screenBounds
    }

    fun dismiss() {
        timer.stop()
        if (root.parent != null) windows.removeViewImmediate(root)
    }

    companion object {
        const val ENABLED = "session_controls"

        fun show(context: Context, stop: () -> Unit): SessionOverlay? = runCatching {
            val display = context.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
            val window = context.createWindowContext(display, LayoutParams.TYPE_APPLICATION_OVERLAY, null)
            SessionOverlay(window, stop)
        }.onFailure { OverlayLog.e("无法显示会话悬浮窗", it) }.getOrNull()
    }
}
