package com.skyphone.overlay.service

import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Color
import android.hardware.display.DisplayManager
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.provider.Settings
import android.view.Display
import com.skyphone.overlay.marks.MarkWindow
import com.skyphone.overlay.MainActivity
import com.skyphone.overlay.OverlayLog
import com.skyphone.overlay.capture.Geometry
import com.skyphone.overlay.capture.ProjectionCapturer
import com.skyphone.overlay.input.CommandExecutor
import com.skyphone.overlay.input.ROOT_MODE
import com.skyphone.overlay.input.RootInputBackend
import com.skyphone.overlay.input.RootInputConnection
import com.skyphone.overlay.input.RootInputException
import com.skyphone.overlay.input.SkyAccessibilityService
import com.skyphone.overlay.net.AuthManager
import com.skyphone.overlay.net.Credentials
import com.skyphone.overlay.net.FastestAccess
import com.skyphone.overlay.net.RefreshOutcome
import com.skyphone.overlay.net.SignIn
import com.skyphone.overlay.net.SkydiveApi
import com.skyphone.overlay.net.SkydiveHttpException
import com.skyphone.overlay.ui.SessionOverlay
import com.skyphone.overlay.ui.SessionStatus
import com.skyphone.overlay.ui.active
import com.skyphone.overlay.R
import com.skyphone.overlay.webrtc.RemoteCommandUpdate
import com.skyphone.overlay.webrtc.RtcEvent
import com.skyphone.overlay.webrtc.SkydiveRtcClient
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.io.File

class OverlayService : Service() {

    companion object {
        const val ACTION_START_SESSION = "com.skyphone.overlay.START_SESSION"
        private const val STOP = "voice.stop"
        private const val MUTE = "voice.mute"

        const val EXTRA_RESULT_CODE = "result_code"
        const val EXTRA_RESULT_DATA = "result_data"
        private const val CHANNEL_ID = "skyphone_voice"

        fun notificationsVisible(context: Context): Boolean {
            val nm = context.getSystemService(NotificationManager::class.java)
            return nm.areNotificationsEnabled() &&
                nm.getNotificationChannel(CHANNEL_ID)?.importance != NotificationManager.IMPORTANCE_NONE
        }

        var failure = ""
            private set

        var lastStopReason = ""
            private set

        private const val NOTIF_ID = 1001

        @Volatile
        var instance: OverlayService? = null
            private set

        private val session = MutableStateFlow(SessionStatus.DISCONNECTED)
        val changes = session.asStateFlow()
        var status: SessionStatus
            get() = session.value
            private set(value) { session.value = value }

        fun accountReplaced() {
            accountRejected = false
        }

        fun markAccountRejected() {
            accountRejected = true
        }

        var accountRejected = false
            private set
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val handler = Handler(Looper.getMainLooper())
    private var audio: VoiceAudio? = null
    private var sampled = false
    private var created = false
    private var opened = 0L
    private var overlay: SessionOverlay? = null
    val overlayVisible get() = overlay?.attached == true
    private var permissions = 0L
    private var recovery = ReconnectPolicy()
    private var watchdog: Job? = null
    var muted = false
        private set
    private var mediaProjection: MediaProjection? = null
    private var capturer: ProjectionCapturer? = null
    private var rtcClient: SkydiveRtcClient? = null
    private var marks: MarkWindow? = null
    private var executor: CommandExecutor? = null
    private var rootInput: RootInputConnection? = null
    private var startupJob: Job? = null
    private var sessionJob: Job? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private var displayListener: DisplayManager.DisplayListener? = null
    private var currentRotation: Int = -1

    private sealed interface CommandWork {
        data class Execute(val updates: List<RemoteCommandUpdate>, val receivedAtMs: Long) : CommandWork
        data class Reject(val updates: List<RemoteCommandUpdate>, val code: String) : CommandWork
    }

    private val healthGuard = SessionHealthGuard()
    private var commandJob: Job? = null
    private val commandChannel = Channel<CommandWork>(Channel.UNLIMITED)
    private var resetStatus: Runnable? = null

    override fun onCreate() {
        super.onCreate()
        AuthManager.migrateNetwork(this)
        instance = this
        createNotificationChannel()
        scope.launch {
            for (work in commandChannel) {
                val job = launch {
                    when (work) {
                        is CommandWork.Execute -> processBatch(work.updates, work.receivedAtMs)
                        is CommandWork.Reject -> rejectBatch(work.updates, work.code)
                    }
                }
                commandJob = job
                job.join()
            }
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            STOP -> stopSession("user_stop")
            MUTE -> if (status.active) toggleMute() else stopSelf()
            ACTION_START_SESSION -> if (!status.active) {
                opened = intent.getLongExtra("opened", SystemClock.elapsedRealtime())
                permissions = intent.getLongExtra("permissions", 0)
                startupJob = scope.launch {
                    try {
                        val data = requireNotNull(intent.getParcelableExtra(EXTRA_RESULT_DATA, Intent::class.java))
                        val code = intent.getIntExtra(EXTRA_RESULT_CODE, Activity.RESULT_CANCELED)
                        require(code == Activity.RESULT_OK)
                        startForeground(NOTIF_ID, buildNotification("连接中"),
                            ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION or
                                ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE)
                        setStatus(SessionStatus.CONNECTING)
                        startSession(code, data, intent.getStringExtra(FastestAccess.RECEIPT))
                    } catch (e: kotlinx.coroutines.CancellationException) {
                        throw e
                    } catch (e: RootInputException) {
                        fail(e.message.orEmpty(), "root_unavailable")
                    } catch (e: Exception) {
                        OverlayLog.e("Voice start failed", e)
                        fail("请检查麦克风、音频占用和共享权限")
                    }
                }
            }
            else -> stopSelf()
        }
        return START_NOT_STICKY
    }

    fun toggleMute() {
        if (!status.active || status == SessionStatus.CONNECTING) return
        muted = !muted
        overlay?.setMuted(muted)
        rtcClient?.setMuted(muted)
        if (muted) rtcClient?.duck(false)
        setStatus(status)
    }

    fun refreshOverlay() {
        val allowed = status.active && Settings.canDrawOverlays(this)
        val prefs = getSharedPreferences("skyphone_prefs", MODE_PRIVATE)
        val annotate = allowed && (prefs.getBoolean("marks_text", true) || prefs.getBoolean("marks_shapes", true))
        if (!annotate || marks?.attached == false) {
            marks?.close()
            marks = null
        }
        if (annotate && marks == null) marks = MarkWindow.open(this) { overlay?.bounds() }

        val controls = allowed && prefs.getBoolean(SessionOverlay.ENABLED, true)
        if (!controls || overlay?.attached == false) dismissOverlay()
        if (controls && overlay == null) {
            overlay = SessionOverlay.show(this) { stopSession("user_stop") }
            overlay?.setMuted(muted)
            recovery.firstReadyAt?.let { overlay?.startTimer(it) }
        }
    }

    private fun dismissOverlay() {
        runCatching { overlay?.dismiss() }.onFailure { OverlayLog.e("移除会话控制条失败", it) }
        overlay = null
    }

    private fun fail(message: String, reason: String = "interrupted") {
        failure = message
        stopSession(reason)
        status = SessionStatus.ERROR
    }

    private fun setStatus(next: SessionStatus) {
        status = next
        val nm = getSystemService(NotificationManager::class.java)
        runCatching { nm.notify(NOTIF_ID, buildNotification(if (muted) "已静音" else next.label)) }
    }

    private suspend fun startSession(resultCode: Int, data: Intent, receipt: String?) {
        recovery = ReconnectPolicy()
        accountRejected = false
        failure = ""
        lastStopReason = ""
        muted = false
        created = false
        sampled = false
        if (MarkWindow.current != null) return fail("请先结束电脑标注会话")
        val loaded = AuthManager.load(this)
        if (loaded == null || (loaded.isExpired() && loaded.refreshToken.isNullOrBlank())) {
            return fail("请重新连接账号")
        }
        var creds: Credentials = loaded
        val prefs = getSharedPreferences("skyphone_prefs", Context.MODE_PRIVATE)
        val model = SkydiveApi.resolveModel(prefs.getString("speed_tier", "default"))
        if (model == SkydiveApi.ULTRAFAST_MODEL) {
            if (!FastestAccess.handoff.consume(creds, receipt, prefs.getString(FastestAccess.ACK, null))) {
                return fail("Fastest 资格已失效，请重新检查或切回 Default")
            }
        } else if (receipt != null) return fail("档位已变更，请重新开始")
        val root = if (prefs.getBoolean(ROOT_MODE, false)) {
            val connection = RootInputConnection.open(packageCodePath)
            rootInput = connection
            RootInputBackend(this, connection)
        } else {
            if (SkyAccessibilityService.instance == null) return fail("请开启无障碍服务")
            null
        }
        audio = VoiceAudio(this) { fail("音频被占用，请结束通话后重试") }
        audio?.start()
        val proxyUrl = prefs.getString("http_proxy", "").orEmpty()

        OverlayLog.i("Starting session model=$model input=${if (root != null) "root" else "accessibility"}")

        val mpm = getSystemService(Context.MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        val projection = runCatching { mpm.getMediaProjection(resultCode, data) }
            .onFailure { OverlayLog.e("getMediaProjection 失败", it) }
            .getOrNull()
        if (projection == null) {
            fail("屏幕共享失败，请重试")
            return
        }
        mediaProjection = projection

        projection.registerCallback(object : MediaProjection.Callback() {
            override fun onStop() {
                OverlayLog.w("MediaProjection.Callback.onStop() triggered by system/user")
                handler.post { if (projection === mediaProjection) fail("屏幕共享已结束", "projection_stopped") }
            }
        }, handler)

        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "skyphone:overlay").apply {
            acquire(30 * 60 * 1000L)
        }

        lateinit var rtc: SkydiveRtcClient
        rtc = SkydiveRtcClient(this) { event ->
            if (Looper.myLooper() == Looper.getMainLooper()) {
                if (rtcClient === rtc) onRtcEvent(event)
            } else handler.post { if (rtcClient === rtc) onRtcEvent(event) }
        }
        rtcClient = rtc
        val (helper, observer) = rtc.createCapturerObserver()
        val densityDpi = resources.displayMetrics.densityDpi
        val cap = ProjectionCapturer(projection, densityDpi, rootMode = root != null)
        cap.initialize(helper, applicationContext, observer)
        capturer = cap

        val geo = Geometry.current(this)
        currentRotation = geo.rotation
        OverlayLog.i("Initial geometry: physical=${geo.physW}x${geo.physH} video=${geo.videoW}x${geo.videoH} rotation=${geo.rotation}")
        cap.startCapture(geo.videoW, geo.videoH, 15)
        registerRotationMonitor()

        healthGuard.reset()
        if (root == null) SkyAccessibilityService.onConnectionChanged = {
            handler.post { if (rtcClient === rtc) checkAccessibilityHealth(SystemClock.elapsedRealtime()) }
        }
        executor = CommandExecutor(
            context = this,
            overlayBoundsProvider = { overlay?.bounds() },
            backendProvider = { root ?: SkyAccessibilityService.instance },
            onAfterAction = { cap.nudgeFrame() },
            onStopCommand = {
                OverlayLog.i("Received computer.stop from model")
                resetStatus?.let { handler.removeCallbacks(it) }
                resetStatus = null
                if (rtcClient === rtc && created && sampled) setStatus(SessionStatus.CONNECTED)
            },
            canDispatchPhysical = { healthGuard.canDispatchPhysical },
            renderMark = { id, command -> marks?.ready(id, command) },
        )

        fun connect() {
            refreshOverlay()
            sessionJob = scope.launch {
                try {
                    if (creds.isExpired()) {
                        if (creds.refreshToken.isNullOrBlank()) {
                            accountRejected = true
                            return@launch fail("登录已失效，请重新登录")
                        }
                        val outcome = SignIn.get(this@OverlayService).awaitFreshSession()
                        if (rtcClient !== rtc) return@launch
                        when (outcome) {
                            is RefreshOutcome.Fresh -> creds = outcome.creds
                            is RefreshOutcome.Refreshed -> creds = outcome.creds
                            is RefreshOutcome.ReauthRequired -> {
                                accountRejected = true
                                return@launch fail("登录已失效，请重新登录")
                            }
                            is RefreshOutcome.TransientFailure -> {
                                OverlayLog.w("刷新登录凭据遇到网络问题，进入重连策略")
                                return@launch retry()
                            }
                        }
                    }
                    if (creds.isExpired()) {
                        accountRejected = true
                        return@launch fail("登录已失效，请重新登录")
                    }
                    rtc.connect(creds, proxyUrl, model, marks = marks != null)
                } catch (e: Exception) {
                    if (rtcClient !== rtc || e is kotlinx.coroutines.CancellationException) return@launch
                    OverlayLog.e("Skydive 建联失败", e)
                    val code = (e as? SkydiveHttpException)?.status
                    accountRejected = code == 401
                    when {
                        ReconnectPolicy.transient(e) -> retry()
                        accountRejected -> fail("登录已失效，请重新登录")
                        code == 429 -> fail("额度或请求频率受限，请稍后重试")
                        else -> fail("连接失败，请检查网络和账号")
                    }
                }
            }
        }
        recovery.connecting(SystemClock.elapsedRealtime())
        val network = getSystemService(android.net.ConnectivityManager::class.java)
        watchdog = scope.launch {
            while (rtcClient === rtc) {
                delay(200)
                if (rtcClient !== rtc) return@launch
                if (getSystemService(android.media.AudioManager::class.java).isMicrophoneMute) {
                    return@launch fail("麦克风已被系统关闭，请开启后重试", "mic_muted")
                }
                if (root == null) {
                    checkAccessibilityHealth(SystemClock.elapsedRealtime())
                } else if (rootInput?.connected != true) {
                    return@launch fail("Root 输入已断开，请检查授权后重试", "root_disconnected")
                }
                if (rtcClient !== rtc) return@launch
                when (recovery.tick(SystemClock.elapsedRealtime(), network.activeNetwork != null)) {
                    ReconnectPolicy.Action.CONNECT -> connect()
                    ReconnectPolicy.Action.REPLACE -> detachPeer()
                    ReconnectPolicy.Action.GIVE_UP -> return@launch fail("重连超时，请检查网络后重新共享")
                    ReconnectPolicy.Action.WAIT -> Unit
                }
            }
        }
        connect()
    }

    private fun retry() {
        when (recovery.failed(SystemClock.elapsedRealtime())) {
            ReconnectPolicy.Action.REPLACE -> detachPeer()
            ReconnectPolicy.Action.GIVE_UP -> fail("多次重连失败，请稍后重试")
            else -> Unit
        }
    }

    private fun detachPeer() {
        OverlayLog.i("Network interrupted; retaining projection for reconnect")
        created = false
        sessionJob?.cancel()
        sessionJob = null
        commandJob?.cancel()
        while (commandChannel.tryReceive().isSuccess) { /* Never replay old gestures. */ }
        resetStatus?.let { handler.removeCallbacks(it) }
        resetStatus = null
        marks?.clear()
        rtcClient?.disconnectPeerOnly()
        setStatus(SessionStatus.CONNECTING)
        val label = if (muted) "正在重连 · 已静音" else "正在重连"
        runCatching { getSystemService(NotificationManager::class.java).notify(NOTIF_ID, buildNotification(label)) }
    }

    private fun ready() {
        if (!created || !sampled || status != SessionStatus.CONNECTING) return
        val now = SystemClock.elapsedRealtime()
        val firstReadyAt = recovery.ready(now)
        overlay?.startTimer(firstReadyAt)
        val elapsed = now - opened
        OverlayLog.i("voice readyMs=$elapsed permissionsMs=$permissions netStartMs=${elapsed - permissions}")
        setStatus(SessionStatus.CONNECTED)
    }

    private fun checkAccessibilityHealth(nowMs: Long) {
        val rtc = rtcClient ?: return
        val connected = SkyAccessibilityService.instance != null
        val enabled = SkyAccessibilityService.isEnabledInSettings(this)
        val previous = healthGuard.health
        when (healthGuard.observe(connected, enabled, nowMs)) {
            AccessibilityHealth.REVOKED -> fail("操作助手权限已关闭，请重新开启", "accessibility_revoked")
            AccessibilityHealth.TIMED_OUT -> fail("操作助手连接超时，请重新开启", "accessibility_timeout")
            AccessibilityHealth.REBINDING -> if (previous != AccessibilityHealth.REBINDING) {
                var dropped = 0
                while (true) {
                    val pending = commandChannel.tryReceive().getOrNull() ?: break
                    if (pending is CommandWork.Execute) {
                        commandChannel.trySend(
                            CommandWork.Reject(pending.updates, SessionHealthGuard.ACCESSIBILITY_NOT_CONNECTED),
                        )
                        dropped += pending.updates.size
                    }
                }
                OverlayLog.w("AccessibilityService rebinding; pausing physical actions (dropped=$dropped)")
            }
            AccessibilityHealth.CONNECTED -> if (previous == AccessibilityHealth.REBINDING) {
                resumeAfterRebind(rtc)
            }
            AccessibilityHealth.STOPPED -> Unit
        }
    }

    private fun resumeAfterRebind(rtc: SkydiveRtcClient) {
        if (rtcClient !== rtc || !status.active) return
        val cap = capturer
        if (mediaProjection == null || cap == null || !cap.isCapturing) {
            fail("屏幕共享已结束", "projection_stopped")
            return
        }
        val geo = Geometry.current(this)
        if (geo.rotation != currentRotation) {
            currentRotation = geo.rotation
            cap.changeCaptureFormat(geo.videoW, geo.videoH, 15)
        }
        cap.nudgeFrame()
        OverlayLog.i("AccessibilityService reconnected; session and capture verified")
    }

    private fun rejectBatch(updates: List<RemoteCommandUpdate>, code: String) {
        val rtc = rtcClient ?: return
        val results = SessionHealthGuard.failedResults(updates, System::currentTimeMillis, code)
        rtc.sendCommandResults(results)
        OverlayLog.w("Rejected ${results.size} commands without execution (code=$code)")
    }

    private fun onRtcEvent(event: RtcEvent) {
        when (event) {
            RtcEvent.ChannelOpen -> Unit
            RtcEvent.AudioFailure -> fail("音频不可用，请检查麦克风和耳机")
            is RtcEvent.Speaking -> rtcClient?.duck(!muted && event.active)
            RtcEvent.FirstSample -> {
                sampled = true
                ready()
            }
            is RtcEvent.SessionCreated -> {
                created = true
                ready()
                capturer?.nudgeFrame()
            }
            is RtcEvent.MarkPreview -> marks?.preview(event.update)
            is RtcEvent.CommandBatch -> {
                val hasSessionTerminal = event.updates.any {
                    val type = it.command.optString("type")
                    type == "computer.hangup" || type == "computer.stop"
                }
                val work = if (healthGuard.canDispatchPhysical || hasSessionTerminal) {
                    CommandWork.Execute(event.updates, event.receivedAtMs)
                } else {
                    CommandWork.Reject(event.updates, SessionHealthGuard.ACCESSIBILITY_NOT_CONNECTED)
                }
                commandChannel.trySend(work)
            }
            is RtcEvent.StateChanged -> when (event.state.substringAfter(": ")) {
                "FAILED" -> retry()
                "DISCONNECTED" -> recovery.network(false, SystemClock.elapsedRealtime())
                "CONNECTED", "COMPLETED" -> recovery.network(true, SystemClock.elapsedRealtime())
            }
            RtcEvent.ChannelLost -> retry()
            is RtcEvent.InputAccepted, is RtcEvent.Info -> Unit
            is RtcEvent.ServerError -> fail(if (event.code == "rate_limit_exceeded")
                "额度不足，请稍后重试" else "服务异常，请重试")
            RtcEvent.ServerClosed -> fail("会话已结束")
        }
    }

    private suspend fun processBatch(updates: List<RemoteCommandUpdate>, receivedAtMs: Long) {
        val ex = executor ?: return
        val rtc = rtcClient ?: return
        resetStatus?.let { handler.removeCallbacks(it) }
        resetStatus = null
        rtc.firstAction()
        val needsStatus = updates.any { CommandExecutor.isPhysicalCommand(it.command) }
        if (needsStatus && sampled && created) setStatus(SessionStatus.EXECUTING)
        val batch = try {
            ex.executeBatch(updates, receivedAtMs)
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: RootInputException) {
            if (rtcClient === rtc) fail(e.message.orEmpty(), "root_disconnected")
            return
        } catch (e: Exception) {
            if (rtcClient === rtc) fail("操作中断，请重试")
            return
        }
        if (rtcClient !== rtc) return
        if (rtc.sendCommandResults(batch.results, batch.heldModifiers)) {
            OverlayLog.i(
                "Acked ${batch.results.size} results (batchAge=${SystemClock.elapsedRealtime() - receivedAtMs}ms, " +
                    "physical=${batch.physicalActions} totalActions=${ex.actionsExecuted.get()}, overlayIgnored=${ex.overlayClicksIgnored.get()})",
            )
        } else {
            OverlayLog.w("Failed to send ${batch.results.size} command results on DataChannel")
        }
        if (batch.hangupRequested) {
            OverlayLog.i("Received computer.hangup from model; ending session gracefully")
            stopSession("computer_hangup")
            return
        }
        if (batch.stopRequested) {
            if (created && sampled && status == SessionStatus.EXECUTING) setStatus(SessionStatus.CONNECTED)
            return
        }
        if (status == SessionStatus.EXECUTING) {
            val runnable = Runnable {
                if (status == SessionStatus.EXECUTING) {
                    setStatus(SessionStatus.CONNECTED)
                }
            }
            resetStatus = runnable
            handler.postDelayed(runnable, 1800L)
        }
    }

    fun saveCaptureSnapshot(tag: String) {
        val cap = capturer
        if (cap == null) {
            OverlayLog.w("采屏尚未启动，无法保存画面")
            return
        }
        val dir = File(getExternalFilesDir("captures"), "").apply { mkdirs() }
        val file = File(dir, "android_overlay_${tag}_${System.currentTimeMillis()}.png")
        OverlayLog.i("Requesting capture snapshot")
        cap.requestSnapshot(file)
    }

    private fun registerRotationMonitor() {
        val dm = getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        val listener = object : DisplayManager.DisplayListener {
            override fun onDisplayAdded(displayId: Int) {}
            override fun onDisplayRemoved(displayId: Int) {}
            override fun onDisplayChanged(displayId: Int) {
                if (displayId != Display.DEFAULT_DISPLAY) return
                val geo = Geometry.current(this@OverlayService)
                if (geo.rotation != currentRotation) {
                    marks?.clear()
                    currentRotation = geo.rotation
                    overlay?.reposition()
                    OverlayLog.i(
                        "Display rotation changed -> ${geo.rotation}; " +
                            "physical=${geo.physW}x${geo.physH} video=${geo.videoW}x${geo.videoH}",
                    )
                    capturer?.changeCaptureFormat(geo.videoW, geo.videoH, 15)
                }
            }
        }
        displayListener = listener
        dm.registerDisplayListener(listener, handler)
    }

    private fun stopCaptureOnly() {
        displayListener?.let {
            val dm = getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
            runCatching { dm.unregisterDisplayListener(it) }
        }
        displayListener = null
        runCatching { capturer?.dispose() }
        capturer = null
        runCatching { rtcClient?.close() }
        rtcClient = null
    }

    fun stopSession(reason: String) {
        OverlayLog.i("Stopping session reason=$reason")
        dismissOverlay()
        recovery.stop()
        lastStopReason = reason
        startupJob?.cancel()
        startupJob = null
        healthGuard.stop()
        if (SkyAccessibilityService.onConnectionChanged != null) {
            SkyAccessibilityService.onConnectionChanged = null
        }
        commandJob?.cancel()
        commandJob = null
        rootInput?.close()
        rootInput = null
        while (commandChannel.tryReceive().isSuccess) { /* Drop commands for the stopped session. */ }
        sessionJob?.cancel()
        sessionJob = null
        resetStatus?.let { handler.removeCallbacks(it) }
        resetStatus = null
        watchdog?.cancel()
        watchdog = null
        runCatching { rtcClient?.setMuted(true, stopping = true) }
        if (reason == "user_stop" || reason == "service_destroyed" || reason == "computer_hangup") {
            runCatching { rtcClient?.sendSessionClose() }
        }
        runCatching { mediaProjection?.stop() }
        mediaProjection = null
        stopCaptureOnly()
        runCatching { audio?.close() }
        audio = null
        executor = null
        marks?.close()
        marks = null
        runCatching { if (wakeLock?.isHeld == true) wakeLock?.release() }
        wakeLock = null
        status = SessionStatus.DISCONNECTED
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        if (status.active) stopSession("service_destroyed") else dismissOverlay()
        scope.cancel()
        if (instance === this) {
            instance = null
        }
        super.onDestroy()
    }

    private fun createNotificationChannel() {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.createNotificationChannel(NotificationChannel(CHANNEL_ID, "语音与屏幕共享", NotificationManager.IMPORTANCE_LOW))
    }

    private fun buildNotification(text: String): Notification {
        val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        val open = PendingIntent.getActivity(this, 0,
            Intent(this, MainActivity::class.java).setAction(Intent.ACTION_VIEW)
                .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP), flags)
        fun control(action: String) = PendingIntent.getService(this, 0,
            Intent(this, OverlayService::class.java).setAction(action), flags)
        return Notification.Builder(this, CHANNEL_ID)
            .setContentTitle("Skyphone · $text")
            .setContentText("正在共享屏幕")
            .setSmallIcon(R.drawable.mark)
            .setOngoing(true)
            .setColor(Color.BLACK)
            .setContentIntent(open)
            .setOnlyAlertOnce(true)
            .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
            .apply {
                if (Build.VERSION.SDK_INT >= 36 &&
                    getSystemService(NotificationManager::class.java).canPostPromotedNotifications()) {
                    setShortCriticalText(text)
                    // NotificationCompat.EXTRA_REQUEST_PROMOTED_ONGOING (platform constant hidden in SDK 36).
                    extras.putBoolean("android.requestPromotedOngoing", true)
                }
                if (status != SessionStatus.CONNECTING && text != "连接中") addAction(Notification.Action.Builder(null,
                    if (muted) "恢复麦克风" else "静音", control(MUTE)).build())
                addAction(Notification.Action.Builder(null, "停止", control(STOP)).build())
            }
            .build()
    }
}
