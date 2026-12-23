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
import android.widget.ScrollView
import com.skyphone.overlay.OverlayLog
import com.skyphone.overlay.webrtc.RtcEvent
import com.skyphone.overlay.webrtc.SessionReplies
import kotlin.math.abs
import kotlin.math.roundToInt

internal class SessionOverlay private constructor(context: Context, stop: () -> Unit) {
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
    private val replies = SessionReplies()
    private val timer = Chronometer(context).apply {
        text = DateUtils.formatElapsedTime(0L)
        textSize = 16f
        fontFeatureSettings = "tnum"
        setTextColor(context.ink)
        setSingleLine()
        setPadding(context.dp(10), 0, context.dp(10), 0)
    }
    private val arrow = context.icon(Glyph.NEXT).apply { visibility = View.GONE }
    private val reply = context.label("", 16).apply {
        gravity = Gravity.START
        maxWidth = context.dp(304)
        setLineSpacing(context.dp(3).toFloat(), 1f)
        setPadding(context.dp(16), context.dp(4), context.dp(16), context.dp(16))
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }
    private val body = object : ScrollView(context) {
        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val limit = minOf(context.dp(168), windows.currentWindowMetrics.bounds.height() / 3)
            super.onMeasure(widthMeasureSpec, MeasureSpec.makeMeasureSpec(limit, MeasureSpec.AT_MOST))
        }
    }.apply {
        setBackgroundColor(context.paper)
        isVerticalFadingEdgeEnabled = true
        setFadingEdgeLength(context.dp(10))
        addView(reply)
        visibility = View.GONE
    }
    private val handle = context.stack(false).apply {
        gravity = Gravity.START or Gravity.CENTER_VERTICAL
        setPadding(context.dp(10), 0, context.dp(4), 0)
        put(Brand(context), w = context.dp(24), h = context.dp(24))
        put(timer, w = WRAP_CONTENT)
        put(arrow, w = context.dp(24), h = context.dp(24))
        action { if (replies.text.isNotEmpty()) expand(body.visibility != View.VISIBLE) }
    }
    private val root = context.stack().apply {
        // The header and the scrolling reply paint independently so only the latter fades.
        background = context.shape(Color.TRANSPARENT, 28)
        clipToOutline = true
        foreground = context.shape(Color.TRANSPARENT, 28, border = true)
        put(context.stack(false).apply {
            setBackgroundColor(context.paper)
            val padding = context.dp(4)
            setPadding(padding, padding, padding, padding)
            put(handle, w = WRAP_CONTENT, weight = 1f)
            put(context.label("停止", 15, Color.WHITE, true).apply {
                contentDescription = "停止会话"
                action(0xffc8322b.toInt(), click = stop)
                setPadding(context.dp(14), 0, context.dp(14), 0)
            }, w = WRAP_CONTENT)
        })
        put(body)
    }

    init {
        enableDragging()
        root.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> reposition() }
        windows.addView(root, params)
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

    fun onEvent(event: RtcEvent) {
        val previous = replies.text
        replies.accept(event)
        if (previous == replies.text) return
        reply.text = replies.text
        body.scrollTo(0, 0)
        expand(replies.text.isNotEmpty())
    }

    fun setReplyTransparency(percent: Int) {
        body.alpha = replyAlpha(percent)
    }

    private fun expand(show: Boolean) {
        body.visibility = if (show) View.VISIBLE else View.GONE
        arrow.visibility = if (replies.text.isEmpty()) View.GONE else View.VISIBLE
        arrow.rotation = if (show) -90f else 90f
        handle.stateDescription = when {
            replies.text.isEmpty() -> null
            show -> "收起回复"
            else -> "展开回复"
        }
    }

    fun reposition() = position(params.x, params.y)

    private fun position(x: Int, y: Int) {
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
        val (x, y) = IntArray(2).also(root::getLocationOnScreen)
        return Rect(x, y, x + root.width, y + root.height)
    }

    fun dismiss() {
        timer.stop()
        windows.removeViewImmediate(root)
    }

    companion object {
        const val REPLY_TRANSPARENCY = "reply_transparency"
        const val MAX_TRANSPARENCY = 70

        fun replyAlpha(percent: Int) = (100 - percent.coerceIn(0, MAX_TRANSPARENCY)) / 100f

        fun show(context: Context, stop: () -> Unit): SessionOverlay? = runCatching {
            val display = context.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
            val window = context.createWindowContext(display, LayoutParams.TYPE_APPLICATION_OVERLAY, null)
            SessionOverlay(window, stop)
        }.onFailure { OverlayLog.e("无法显示会话悬浮窗", it) }.getOrNull()
    }
}
