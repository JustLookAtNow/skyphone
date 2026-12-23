package com.skyphone.overlay.input

import android.os.Build
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import android.view.InputDevice
import android.view.InputEvent
import android.view.KeyCharacterMap
import android.view.KeyEvent
import android.view.MotionEvent
import java.io.DataInputStream
import java.io.FileDescriptor
import java.io.FileInputStream
import java.io.FileOutputStream

/** Entry point for app_process. The helper has no socket, Android component or shell command interface. */
internal object RootInputMain {
    @JvmStatic
    @Suppress("DEPRECATION")
    fun main(args: Array<String>) {
        if (Process.myUid() != 0) return
        if (Looper.getMainLooper() == null) Looper.prepareMainLooper()
        val input = DataInputStream(FileInputStream(FileDescriptor.`in`).buffered())
        val output = FileOutputStream(FileDescriptor.out)
        val injector = try {
            SystemInjector()
        } catch (_: Exception) {
            output.write(RootEvent.UNAVAILABLE)
            return
        }
        output.write(RootEvent.READY)
        val clipboard = RootClipboard()
        try {
            while (true) {
                val event = RootEvent.readFrom(input) ?: return
                val ok = when (event) {
                    is RootEvent.Key -> injector.press(event)
                    is RootEvent.Touch -> injector.touch(event)
                    is RootEvent.Paste -> clipboard.paste(event.text) {
                        injector.press(RootEvent.Key(KeyEvent.KEYCODE_PASTE))
                    }
                }
                output.write(if (ok) 1 else 0)
            }
        } finally {
            injector.cancelTouch()
        }
    }
}

private class SystemInjector {
    private val type = Class.forName(
        if (Build.VERSION.SDK_INT >= 34) "android.hardware.input.InputManagerGlobal"
        else "android.hardware.input.InputManager",
    )
    private val manager = checkNotNull(type.getMethod("getInstance").invoke(null))
    private val inject = type.getMethod("injectInputEvent", InputEvent::class.java, Int::class.javaPrimitiveType)

    // WAIT_FOR_RESULT returns the input dispatcher's decision for this event.
    private fun send(event: InputEvent) = inject.invoke(manager, event, 1) == true

    fun press(key: RootEvent.Key): Boolean {
        val now = SystemClock.uptimeMillis()
        val down = KeyEvent(now, now, KeyEvent.ACTION_DOWN, key.code, 0, key.meta,
            KeyCharacterMap.VIRTUAL_KEYBOARD, 0, 0, InputDevice.SOURCE_KEYBOARD)
        return send(down) && send(KeyEvent.changeAction(down, KeyEvent.ACTION_UP))
    }

    private var downTime = 0L
    private var active: RootEvent.Touch? = null
    private val properties = Array(2) { index ->
        MotionEvent.PointerProperties().apply {
            id = index
            toolType = MotionEvent.TOOL_TYPE_FINGER
        }
    }
    private val coords = Array(2) { MotionEvent.PointerCoords().apply { size = 1f } }

    fun touch(frame: RootEvent.Touch): Boolean {
        val now = SystemClock.uptimeMillis()
        val action = frame.action and MotionEvent.ACTION_MASK
        if (action == MotionEvent.ACTION_DOWN) downTime = now
        val count = if (frame.secondX == null) 1 else 2
        for (i in 0 until count) {
            coords[i].apply {
                x = if (i == 0) frame.x else requireNotNull(frame.secondX)
                y = frame.y
                pressure = if (action == MotionEvent.ACTION_UP ||
                    (i == 1 && action == MotionEvent.ACTION_POINTER_UP)) 0f else 1f
            }
        }
        val event = MotionEvent.obtain(downTime, now, frame.action, count, properties, coords,
            0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0)
        val ok = try { send(event) } finally { event.recycle() }
        if (ok) {
            active = when (action) {
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> null
                MotionEvent.ACTION_POINTER_UP -> frame.copy(secondX = null)
                else -> frame
            }
        }
        return ok
    }

    fun cancelTouch() {
        active?.let { touch(it.copy(action = MotionEvent.ACTION_CANCEL)) }
    }
}
