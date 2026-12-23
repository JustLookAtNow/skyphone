package com.skyphone.overlay.input

import android.content.Context
import android.os.SystemClock
import android.view.KeyCharacterMap
import android.view.KeyEvent
import android.view.MotionEvent
import com.skyphone.overlay.capture.Geometry
import com.skyphone.overlay.input.RootEvent.Key
import com.skyphone.overlay.input.RootEvent.Touch
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlin.math.ceil
import kotlin.math.min

internal class RootInputBackend(
    private val send: suspend (RootEvent) -> Boolean,
    private val screenWidth: () -> Int,
    private val keyMap: (String) -> List<Key>? = ::mapText,
    private val now: () -> Long = { SystemClock.uptimeMillis() },
    private val sleep: suspend (Long) -> Unit = { delay(it) },
) : InputBackend {
    constructor(context: Context, connection: RootInputConnection) : this(
        send = connection::send,
        screenWidth = { Geometry.current(context).physW },
    )

    override suspend fun tap(x: Float, y: Float, durationMs: Long) =
        gesture(listOf(Touch(MotionEvent.ACTION_DOWN, x, y)), durationMs)

    override suspend fun swipe(points: List<Pair<Float, Float>>, durationMs: Long) =
        gesture(points.map { (x, y) -> Touch(MotionEvent.ACTION_MOVE, x, y) }, durationMs)

    override suspend fun pinch(cx: Float, cy: Float, startHalfSpan: Float, endHalfSpan: Float, durationMs: Long): Boolean {
        val limit = min(cx, screenWidth() - 1f - cx)
        if (limit < 1f || !startHalfSpan.isFinite() || !endHalfSpan.isFinite()) return false
        fun fingers(span: Float): Touch {
            val half = span.coerceIn(1f, limit)
            return Touch(MotionEvent.ACTION_MOVE, cx - half, cy, cx + half)
        }
        val start = fingers(startHalfSpan)
        val end = fingers(endHalfSpan)
        return start != end && gesture(listOf(start, end), durationMs)
    }

    private suspend fun gesture(path: List<Touch>, duration: Long): Boolean {
        val start = path.firstOrNull() ?: return false
        val began = now()
        var last = start.copy(action = MotionEvent.ACTION_DOWN, secondX = null)
        if (!send(last)) return false
        var released = false
        suspend fun move(frame: Touch): Boolean {
            if (!send(frame)) return false
            last = frame
            return true
        }
        try {
            val second = 1 shl MotionEvent.ACTION_POINTER_INDEX_SHIFT
            if (start.secondX != null && !move(start.copy(action = MotionEvent.ACTION_POINTER_DOWN or second))) {
                return false
            }
            // Keep every waypoint, subdividing long segments to avoid jumping across the display.
            val segments = path.lastIndex
            if (segments == 0) {
                sleep((began + duration - now()).coerceAtLeast(0))
            } else {
                val steps = ceil(duration.toDouble() / (segments * 16.0)).toInt().coerceAtLeast(1)
                for (i in 0 until segments) {
                    val a = path[i]
                    val b = path[i + 1]
                    for (j in 1..steps) {
                        val due = began + duration * (i * steps + j) / (segments * steps)
                        sleep((due - now()).coerceAtLeast(0))
                        currentCoroutineContext().ensureActive()
                        fun lerp(from: Float, to: Float) = from + (to - from) * j / steps
                        val other = a.secondX?.let { lerp(it, requireNotNull(b.secondX)) }
                        if (!move(Touch(MotionEvent.ACTION_MOVE, lerp(a.x, b.x), lerp(a.y, b.y), other))) return false
                    }
                }
            }
            if (last.secondX != null) {
                if (!move(last.copy(action = MotionEvent.ACTION_POINTER_UP or second))) return false
                last = last.copy(secondX = null)
            }
            released = send(last.copy(action = MotionEvent.ACTION_UP))
            return released
        } finally {
            if (!released) send(last.copy(action = MotionEvent.ACTION_CANCEL))
        }
    }

    override suspend fun globalBack() = pressKeyCode(KeyEvent.KEYCODE_BACK)
    override suspend fun globalHome() = pressKeyCode(KeyEvent.KEYCODE_HOME)
    override suspend fun globalRecents() = pressKeyCode(KeyEvent.KEYCODE_APP_SWITCH)
    override suspend fun globalNotifications() = pressKeyCode(KeyEvent.KEYCODE_NOTIFICATION)
    override suspend fun pressKeyCode(keyCode: Int) = send(Key(keyCode))
    override suspend fun pressEnter() = result(pressKeyCode(KeyEvent.KEYCODE_ENTER))
    override suspend fun backspace() = result(pressKeyCode(KeyEvent.KEYCODE_DEL))

    override suspend fun performHotkey(chord: String): String {
        val key = when (chord) {
            "ctrl+a" -> KeyEvent.KEYCODE_A
            "ctrl+c" -> KeyEvent.KEYCODE_C
            "ctrl+x" -> KeyEvent.KEYCODE_X
            "ctrl+v" -> KeyEvent.KEYCODE_V
            "ctrl+z", "ctrl+shift+z" -> KeyEvent.KEYCODE_Z
            else -> return InputStatus.UNHANDLED
        }
        val shift = if (chord == "ctrl+shift+z") KeyEvent.META_SHIFT_ON else 0
        return result(send(Key(key, KeyEvent.META_CTRL_ON or shift)))
    }

    override suspend fun typeText(text: String): String {
        if (text.isEmpty()) return InputStatus.EMPTY
        val keys = keyMap(text)
        if (keys == null) {
            return if (send(RootEvent.Paste(text))) InputStatus.CLIPBOARD_PASTE else InputStatus.UNHANDLED
        }
        return result(keys.isNotEmpty() && keys.all { send(it) })
    }

    private fun result(ok: Boolean) = if (ok) "root_keyevent" else InputStatus.UNHANDLED
}

private fun mapText(text: String): List<Key>? =
    KeyCharacterMap.load(KeyCharacterMap.VIRTUAL_KEYBOARD).getEvents(text.toCharArray())
        ?.filter { it.action == KeyEvent.ACTION_DOWN && !KeyEvent.isModifierKey(it.keyCode) }
        ?.map { Key(it.keyCode, it.metaState) }
