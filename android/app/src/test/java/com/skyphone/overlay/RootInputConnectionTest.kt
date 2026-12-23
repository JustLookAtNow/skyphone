package com.skyphone.overlay

import com.skyphone.overlay.input.RootEvent
import com.skyphone.overlay.input.RootInputConnection
import com.skyphone.overlay.input.RootInputException
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class RootInputConnectionTest {
    @Test
    fun `events round trip through fixed binary encoding`() {
        val events = listOf(
            RootEvent.Key(66, 0x1000),
            RootEvent.Touch(0, 1.5f, -2.25f),
            RootEvent.Touch(2, 3f, 4f, 5.5f),
        )
        val sizes = listOf(9, 13, 17)
        events.forEachIndexed { index, event ->
            val buffer = ByteArrayOutputStream()
            event.writeTo(DataOutputStream(buffer))
            val bytes = buffer.toByteArray()
            assertEquals(sizes[index], bytes.size)
            assertEquals(event, RootEvent.readFrom(DataInputStream(ByteArrayInputStream(bytes))))
        }
    }

    @Test
    fun `paste events round trip text`() {
        val texts = listOf(
            "中文",
            "第一行\n第二行",
            "emoji 😀🚀",
            "it's a 'quote'",
            "",
            "\u0000",
        )
        texts.forEach { text ->
            val event = RootEvent.Paste(text)
            val buffer = ByteArrayOutputStream()
            event.writeTo(DataOutputStream(buffer))
            assertEquals(
                event,
                RootEvent.readFrom(DataInputStream(ByteArrayInputStream(buffer.toByteArray()))),
            )
        }
    }

    @Test
    fun oversizedTextDoesNotLeaveAPartialCommandOnThePipe() {
        val bytes = ByteArrayOutputStream()
        val event = RootEvent.Paste("中".repeat(RootEvent.MAX_PASTE_BYTES / 3 + 1))
        assertFalse(event.writeTo(DataOutputStream(bytes)))
        assertEquals(0, bytes.size())
    }

    @Test
    fun `truncated paste events throw IOException`() {
        val buffer = ByteArrayOutputStream()
        RootEvent.Paste("中文\nit's 😀\u0000").writeTo(DataOutputStream(buffer))
        val bytes = buffer.toByteArray()
        assertTrue(bytes.size > 1)
        for (length in 1 until bytes.size) {
            assertThrows(IOException::class.java) {
                RootEvent.readFrom(DataInputStream(ByteArrayInputStream(bytes, 0, length)))
            }
        }
    }

    @Test
    fun `open sends acknowledgements and close destroys process`() = runBlocking {
        val process = FakeProcess(RootEvent.READY, 1, 0)
        val connection = RootInputConnection.open("/apk") { process }
        assertTrue(connection.connected)
        assertTrue(connection.send(RootEvent.Key(3, 1)))
        assertFalse(connection.send(RootEvent.Touch(0, 10f, 20f)))
        connection.close()
        assertTrue(process.destroyed)
        assertFalse(connection.connected)
    }

    @Test
    fun `open rejects unsupported unauthorized and start failure`() = runBlocking {
        assertEquals("系统不支持 Root 输入", failureOf { RootInputConnection.open("/apk") { FakeProcess(RootEvent.UNAVAILABLE) } })
        assertEquals(
            "未获得 Root 权限，请检查授权后重试",
            failureOf { RootInputConnection.open("/apk") { FakeProcess(alive = false) } },
        )
        assertEquals(
            "无法启动 su，请检查手机是否已 Root",
            failureOf { RootInputConnection.open("/apk") { throw IOException("no su") } },
        )
    }

    @Test
    fun `cancelling open releases unresponsive process`() = runBlocking {
        val probed = CompletableDeferred<Unit>()
        val process = FakeProcess(probed = probed)
        val job = launch(Dispatchers.Default) {
            RootInputConnection.open("/apk") { process }
        }
        withTimeout(1_000) { probed.await() }
        withTimeout(1_000) {
            job.cancelAndJoin()
        }
        assertTrue(process.destroyed)
    }

    private suspend fun failureOf(block: suspend () -> Unit): String? =
        try {
            block()
            null
        } catch (e: RootInputException) {
            e.message
        }

    private class FakeProcess(vararg responses: Int, alive: Boolean = true, probed: CompletableDeferred<Unit>? = null) : Process() {
        private val output = ByteArrayOutputStream()
        private val input = ResponseStream(responses, probed)
        @Volatile private var running = alive
        @Volatile var destroyed = false
            private set

        override fun getOutputStream(): OutputStream = output
        override fun getInputStream(): InputStream = input
        override fun getErrorStream(): InputStream = ByteArrayInputStream(ByteArray(0))
        override fun waitFor(): Int = 0
        override fun exitValue(): Int = if (running) throw IllegalThreadStateException() else 0
        override fun isAlive(): Boolean = running
        override fun destroy() {
            destroyed = true
            running = false
        }
    }

    private class ResponseStream(
        responses: IntArray,
        private val probed: CompletableDeferred<Unit>?,
    ) : InputStream() {
        private val pending = ArrayDeque(responses.toList())

        override fun available(): Int {
            probed?.complete(Unit)
            return if (pending.isEmpty()) 0 else 1
        }

        override fun read(): Int = if (pending.isEmpty()) -1 else pending.removeFirst()
    }
}
