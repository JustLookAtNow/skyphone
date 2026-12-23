package com.skyphone.overlay

import android.view.KeyEvent
import android.view.MotionEvent
import com.skyphone.overlay.capture.ScreenGeometry
import com.skyphone.overlay.input.CommandExecutor
import com.skyphone.overlay.input.InputStatus
import com.skyphone.overlay.input.RootEvent
import com.skyphone.overlay.input.RootEvent.Key
import com.skyphone.overlay.input.RootEvent.Touch
import com.skyphone.overlay.input.RootInputBackend
import com.skyphone.overlay.input.RootInputException
import com.skyphone.overlay.webrtc.RemoteCommandUpdate
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class RootInputBackendTest {
    private val events = mutableListOf<RootEvent>()
    private var clock = 0L
    private var accept: (RootEvent) -> Boolean = { true }
    private var wait: (Long) -> Unit = { clock += it }
    private val backend = RootInputBackend(
        send = { events.add(it); accept(it) },
        screenWidth = { 1080 },
        keyMap = { if (it == "A") listOf(Key(KeyEvent.KEYCODE_A, KeyEvent.META_SHIFT_ON)) else null },
        now = { clock },
        sleep = { wait(it) },
    )
    private val executor = CommandExecutor(
        geometryProvider = { ScreenGeometry(1080, 2400, 540, 1200, 0) },
        overlayBoundsProvider = { null },
        backendProvider = { backend },
        elapsedClock = { clock },
    )

    private suspend fun batch(vararg commands: String) = executor.executeBatch(
        commands.mapIndexed { i, json -> RemoteCommandUpdate("id$i", "ready", null, JSONObject(json)) }, clock,
    )

    @Test
    fun clicksAndLongPressUsePhysicalCoordinatesAndRespectDuration() = runBlocking {
        val result = batch(
            """{"type":"computer.click","x":50,"y":120}""",
            """{"type":"computer.click","button":"right"}""",
            """{"type":"computer.long_press","ms":1234}""",
            """{"type":"computer.click","button":"middle"}""",
        )
        assertEquals(4, result.physicalActions)
        assertEquals(60L + 600 + 1234, clock)
        val click = listOf(Touch(MotionEvent.ACTION_DOWN, 100f, 240f), Touch(MotionEvent.ACTION_UP, 100f, 240f))
        assertEquals(click + click + click + Key(KeyEvent.KEYCODE_BACK), events)
    }

    @Test
    fun dragKeepsCornersAndInterpolatesBetweenWaypoints() = runBlocking {
        val result = batch(
            """{"type":"computer.hold","button":"left","x":10,"y":20}""",
            """{"type":"computer.move","x":90,"y":20}""",
            """{"type":"computer.move","x":90,"y":100}""",
            """{"type":"computer.release"}""",
        )
        assertEquals(1, result.physicalActions)
        assertEquals(180L, clock)
        assertEquals(Touch(MotionEvent.ACTION_DOWN, 20f, 40f), events.first())
        assertTrue(events.contains(Touch(MotionEvent.ACTION_MOVE, 180f, 40f)))
        assertTrue(events.filterIsInstance<Touch>().any { it.x == 180f && it.y > 40f && it.y < 200f })
        assertEquals(Touch(MotionEvent.ACTION_UP, 180f, 200f), events.last())
    }

    @Test
    fun pinchAddsAndLiftsTheSecondFingerBeforeTheFirstLifts() = runBlocking {
        assertTrue(backend.pinch(100f, 240f, 30f, 150f))
        val path = events.filterIsInstance<Touch>()
        val second = 1 shl MotionEvent.ACTION_POINTER_INDEX_SHIFT
        assertEquals(Touch(MotionEvent.ACTION_DOWN, 70f, 240f), path.first())
        assertEquals(Touch(MotionEvent.ACTION_POINTER_DOWN or second, 70f, 240f, 130f), path[1])
        assertTrue(path.subList(2, path.size - 2).all { it.action == MotionEvent.ACTION_MOVE && it.secondX != null })
        assertEquals(Touch(MotionEvent.ACTION_POINTER_UP or second, 0f, 240f, 200f), path[path.size - 2])
        assertEquals(Touch(MotionEvent.ACTION_UP, 0f, 240f), path.last())
        assertEquals(260L, clock)
    }

    @Test
    fun rejectedMoveCancelsTouchAndReportsFailureWithoutRetry() = runBlocking {
        accept = { it !is Touch || it.action != MotionEvent.ACTION_MOVE }
        val result = batch("""{"type":"computer.scroll","dy":250}""", """{"type":"computer.home"}""")
        assertEquals("gesture_cancelled", result.results.first().getString("code"))
        assertEquals(1, result.physicalActions)
        assertEquals(listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE, MotionEvent.ACTION_CANCEL),
            events.filterIsInstance<Touch>().map { it.action })
        assertEquals(Key(KeyEvent.KEYCODE_HOME), events.last())
    }

    @Test
    fun interruptionCancelsLongPressInsteadOfTapping() = runBlocking {
        wait = { throw CancellationException() }
        val error = runCatching { backend.tap(5f, 7f, 10_000) }.exceptionOrNull()
        assertTrue(error is CancellationException)
        assertEquals(Touch(MotionEvent.ACTION_CANCEL, 5f, 7f), events.last())
    }

    @Test
    fun disconnectedHelperStopsTheBatch() = runBlocking {
        accept = { throw RootInputException("disconnected") }
        val error = runCatching {
            batch("""{"type":"computer.home"}""", """{"type":"computer.back"}""")
        }.exceptionOrNull()
        assertTrue(error is RootInputException)
        assertEquals(listOf(Key(KeyEvent.KEYCODE_HOME)), events)
    }

    @Test
    fun keyCommandsAndUnicodeTextUseTheSameBackend() = runBlocking {
        val result = batch(
            """{"type":"computer.recents"}""", """{"type":"computer.notifications"}""",
            """{"type":"computer.press","key":"enter"}""", """{"type":"computer.press","key":"backspace"}""",
            """{"type":"computer.hotkey","name":"redo"}""", """{"type":"computer.text","text":"A"}""",
        )
        assertEquals(6, result.physicalActions)
        assertEquals(listOf(
            Key(KeyEvent.KEYCODE_APP_SWITCH), Key(KeyEvent.KEYCODE_NOTIFICATION), Key(KeyEvent.KEYCODE_ENTER),
            Key(KeyEvent.KEYCODE_DEL), Key(KeyEvent.KEYCODE_Z, KeyEvent.META_CTRL_ON or KeyEvent.META_SHIFT_ON),
            Key(KeyEvent.KEYCODE_A, KeyEvent.META_SHIFT_ON),
        ), events)
        events.clear()
        assertEquals(InputStatus.UNHANDLED, backend.performHotkey("unsupported"))
        assertEquals(InputStatus.CLIPBOARD_PASTE, backend.typeText("你好，Skyphone"))
        assertEquals(listOf(RootEvent.Paste("你好，Skyphone")), events)
        accept = { false }
        assertEquals(InputStatus.UNHANDLED, backend.typeText("A"))
    }

    @Test
    fun rejectedPasteOnlySendsPasteAndReportsTextFailure() = runBlocking {
        accept = { it !is RootEvent.Paste }
        assertEquals(InputStatus.UNHANDLED, backend.typeText("你好"))
        assertEquals(listOf(RootEvent.Paste("你好")), events)
        assertTrue(events.none { it is Key && it.code == KeyEvent.KEYCODE_PASTE })

        events.clear()
        val result = batch("""{"type":"computer.text","text":"你好，Skyphone"}""")
        val outcome = result.results.single()
        assertEquals("failed", outcome.getString("status"))
        assertEquals(InputStatus.UNHANDLED, outcome.getString("code"))
        assertEquals(listOf(RootEvent.Paste("你好，Skyphone")), events)
        assertTrue(events.none { it is Key && it.code == KeyEvent.KEYCODE_PASTE })
    }
}
