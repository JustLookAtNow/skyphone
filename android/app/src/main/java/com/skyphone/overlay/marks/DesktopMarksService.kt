package com.skyphone.overlay.marks

import android.app.*
import android.content.Intent
import android.net.LocalServerSocket
import android.net.LocalSocket
import android.os.*
import com.skyphone.overlay.MainActivity
import com.skyphone.overlay.R
import com.skyphone.overlay.service.OverlayService
import com.skyphone.overlay.ui.active
import kotlinx.coroutines.*
import org.json.JSONObject

/** ADB-only drawing transport. It accepts no input commands, credentials or media. */
class DesktopMarksService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    @Volatile private var server: LocalServerSocket? = null
    @Volatile private var client: LocalSocket? = null
    private var window: MarkWindow? = null
    private var running = false
    override fun onBind(intent: Intent?) = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (running) return START_NOT_STICKY
        val channel = intent?.getStringExtra("channel").orEmpty()
        if (!channel.matches(Regex("[0-9a-f]{32}")) || OverlayService.status.active) {
            stopSelf()
            return START_NOT_STICKY
        }
        val name = "skyphone_marks"
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(name, "电脑标注", NotificationManager.IMPORTANCE_LOW))
        val notification = Notification.Builder(this, name)
            .setSmallIcon(R.drawable.mark).setContentTitle("正在显示电脑标注")
            .setContentIntent(PendingIntent.getActivity(this, 4881, Intent(this, MainActivity::class.java),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
            .setOngoing(true).setOnlyAlertOnce(true).build()
        startForeground(4881, notification)
        running = true
        val deadline = scope.launch { delay(12000); stopSelf() }
        scope.launch {
            try {
                withContext(Dispatchers.IO) {
                    LocalServerSocket("marks_$channel").use { listener ->
                        server = listener
                        while (isActive) {
                            val socket = listener.accept()
                            client = socket
                            socket.use peer@{
                                if (it.peerCredentials.uid !in setOf(0, 2000)) return@peer
                                it.soTimeout = 10000
                                val input = it.inputStream.bufferedReader(Charsets.UTF_8)
                                val output = it.outputStream.bufferedWriter(Charsets.UTF_8)
                                fun reply(line: String) { output.write(line); output.newLine(); output.flush() }
                                if (input.readLine() != channel) return@peer
                                deadline.cancel()
                                val display = withContext(Dispatchers.Main) {
                                    val prefs = getSharedPreferences("skyphone_prefs", MODE_PRIVATE)
                                    val enabled = prefs.getBoolean("marks_text", true) || prefs.getBoolean("marks_shapes", true)
                                    if (!enabled || OverlayService.status.active) null else MarkWindow.open(this@DesktopMarksService)
                                        ?.also { w -> window = w }
                                }
                                if (display == null) {
                                    reply("DISABLED")
                                    return@withContext
                                }
                                val dimensions = withContext(Dispatchers.Main) {
                                    withTimeout(1400) {
                                        while (display.size().startsWith("0 ")) delay(15)
                                        display.size()
                                    }
                                }
                                reply("READY $dimensions")
                                while (isActive) {
                                    val line = input.readLine() ?: break
                                    if (line == "ping") { reply("pong"); continue }
                                    if (line.length > 65536) { reply("INVALID"); continue }
                                    val data = runCatching { JSONObject(line) }.getOrNull()
                                    val ok = data != null && withContext(Dispatchers.Main) { display.accept(data) }
                                    reply(if (ok) "OK" else "INVALID")
                                }
                                return@withContext
                            }
                        }
                    }
                }
            } catch (_: java.io.IOException) {
                // ADB goes away with the USB cable or the desktop owner.
            } finally {
                deadline.cancel()
                stopSelf()
            }
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        scope.cancel()
        runCatching { client?.close() }
        runCatching { server?.close() }
        window?.close()
        window = null
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }
}
