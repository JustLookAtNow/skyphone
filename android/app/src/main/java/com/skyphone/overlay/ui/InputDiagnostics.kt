package com.skyphone.overlay.ui

import android.annotation.SuppressLint
import android.graphics.Rect
import android.view.MotionEvent
import android.widget.EditText
import com.skyphone.overlay.MainActivity
import com.skyphone.overlay.OverlayLog
import com.skyphone.overlay.input.InputStatus
import com.skyphone.overlay.input.RootInputBackend
import com.skyphone.overlay.input.RootInputConnection
import com.skyphone.overlay.input.RootInputException
import com.skyphone.overlay.input.SkyAccessibilityService
import kotlinx.coroutines.delay
import kotlin.math.abs

internal suspend fun MainActivity.checkInput(input: EditText, gestures: Boolean) {
    val text = "你好，Skyphone"
    if (!rootMode) {
        input.requestFocus()
        delay(250)
        if (!input.hasFocus() || !input.hasWindowFocus()) return
        val service = SkyAccessibilityService.instance ?: return toast("请先开启无障碍服务")
        service.typeText(text)
        return
    }
    try {
        RootInputConnection.open(packageCodePath).use { connection ->
            val visible = Rect()
            if (!input.hasWindowFocus() || !input.getLocalVisibleRect(visible)) return
            val location = IntArray(2)
            input.getLocationOnScreen(location)
            visible.offset(location[0], location[1])
            val backend = RootInputBackend(this, connection)
            if (gestures) {
                val result = checkGestures(input, visible, backend)
                OverlayLog.i(result)
                toast(result)
                return
            }
            val tapped = backend.tap(visible.exactCenterX(), visible.exactCenterY())
            delay(250)
            if (!input.hasWindowFocus()) return
            if (!tapped || !input.hasFocus()) return toast("Root 点按失败")
            if (backend.typeText(text) == InputStatus.UNHANDLED) toast("Root 输入失败")
        }
    } catch (e: RootInputException) {
        toast(e.message.orEmpty())
    }
}

// Consume only the test gestures so a long press doesn't open the editor's selection menu.
@SuppressLint("ClickableViewAccessibility")
private suspend fun checkGestures(input: EditText, area: Rect, root: RootInputBackend): String {
    val x = area.exactCenterX()
    val y = area.exactCenterY()
    val radius = area.width() / 4f
    var held = false
    var moved = false
    var zoomed = false
    input.setOnTouchListener { _, event ->
        when (event.actionMasked) {
            MotionEvent.ACTION_UP -> if (event.eventTime - event.downTime >= 500) held = true
            MotionEvent.ACTION_MOVE -> if (event.pointerCount == 2) {
                if (abs(event.getX(1) - event.getX(0)) > radius * 1.5f) zoomed = true
            } else if (event.rawX > x + radius / 2) moved = true
        }
        true
    }
    try {
        if (!root.tap(x, y, 600)) return "Root 长按失败"
        delay(80)
        if (!held || !input.hasWindowFocus()) return "Root 长按未收到"
        if (!root.swipe(listOf(x - radius to y, x + radius to y), 220)) return "Root 滑动失败"
        delay(80)
        if (!moved || !input.hasWindowFocus()) return "Root 滑动未收到"
        if (!root.pinch(x, y, radius / 2, radius)) return "Root 双指缩放失败"
        delay(80)
        return if (zoomed) "Root 长按、滑动和双指缩放通过" else "Root 双指缩放未收到"
    } finally {
        input.setOnTouchListener(null)
    }
}
