package com.skyphone.overlay.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
import android.graphics.Rect
import android.graphics.Region
import android.text.format.DateUtils
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowInsets
import android.widget.FrameLayout
import android.widget.ScrollView
import android.widget.Chronometer
import androidx.core.view.isVisible
import kotlin.math.abs
import kotlin.math.roundToInt

/** The interactive part of the shared annotation window. */
internal class SessionOverlay(context: Context, stop: () -> Unit) : FrameLayout(context) {
    companion object {
        const val ENABLED = "session_controls"
    }

    private val screenBounds = Rect()
    private val touchRegion = Region()
    private var endOffset = context.dp(12)
    private var topOffset = context.dp(56)
    private var collapsed = false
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
    private val caption = context.label("", 16, Color.WHITE).apply {
        gravity = Gravity.START
        maxWidth = context.dp(308)
        setPadding(context.dp(16), context.dp(10), context.dp(16), context.dp(14))
        setLineSpacing(context.dp(2).toFloat(), 1f)
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }
    private val body = object : ScrollView(context) {
        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val maxHeight = minOf(context.dp(176), resources.displayMetrics.heightPixels / 3)
            super.onMeasure(widthMeasureSpec, MeasureSpec.makeMeasureSpec(maxHeight, MeasureSpec.AT_MOST))
        }
    }.apply {
        setBackgroundColor(0xff101829.toInt())
        addView(caption)
        visibility = View.GONE
    }
    private val arrow = context.icon(Glyph.NEXT).apply { rotation = -90f }
    private val handle = context.stack(false).apply {
        gravity = Gravity.START or Gravity.CENTER_VERTICAL
        setPadding(context.dp(10), 0, context.dp(4), 0)
        put(Brand(context), w = context.dp(24), h = context.dp(24))
        put(timer, w = WRAP_CONTENT)
        put(muted, w = WRAP_CONTENT)
        put(arrow, w = context.dp(20), h = context.dp(20))
        action {
            collapsed = !collapsed
            updatePanel()
        }
    }
    private val panel = context.stack().apply {
        background = context.shape(Color.TRANSPARENT, 24)
        clipToOutline = true
        foreground = context.shape(Color.TRANSPARENT, 24, border = true)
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
        addView(panel, LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        enableDragging()
        updatePanel()
    }

    fun setCaption(text: String) {
        if (caption.text == text) return
        val first = caption.text.isEmpty()
        val follow = !body.canScrollVertically(1)
        caption.text = text
        if (first && text.isNotEmpty()) collapsed = false
        updatePanel()
        if (body.isVisible && follow) body.post { body.fullScroll(FOCUS_DOWN) }
    }

    fun setCaptionStyle(size: Int, alpha: Float) {
        caption.textSize = size.toFloat()
        body.alpha = alpha
    }

    private fun updatePanel() {
        val hasText = caption.text.isNotEmpty()
        body.isVisible = hasText && !collapsed
        timer.isVisible = hasText || !collapsed
        arrow.isVisible = hasText
        arrow.rotation = if (collapsed) 90f else -90f
        handle.contentDescription = when {
            hasText -> if (collapsed) "展开字幕" else "收起字幕"
            else -> if (collapsed) "展开计时" else "收起计时"
        }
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
                    startX = endOffset
                    startY = topOffset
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

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        position(endOffset, topOffset)
    }

    private fun position(x: Int, y: Int) {
        val bars = rootWindowInsets?.getInsetsIgnoringVisibility(
            WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()) ?: return
        val maxX = (width - bars.left - bars.right - panel.width).coerceAtLeast(0)
        val maxY = (height - bars.top - bars.bottom - panel.height).coerceAtLeast(0)
        endOffset = x.coerceIn(0, maxX)
        topOffset = y.coerceIn(0, maxY)
        val left = bars.left + if (layoutDirection == LAYOUT_DIRECTION_RTL) endOffset else maxX - endOffset
        val top = bars.top + topOffset
        panel.x = left.toFloat()
        panel.y = top.toFloat()
        // Only the panel handles input. The rest of the window is a pass-through drawing surface.
        touchRegion.set(left, top, left + panel.width, top + panel.height)
        rootSurfaceControl?.setTouchableRegion(touchRegion)
    }

    fun bounds(): Rect? = if (panel.isShown && panel.getGlobalVisibleRect(screenBounds)) screenBounds else null

    override fun onDetachedFromWindow() {
        timer.stop()
        super.onDetachedFromWindow()
    }
}
