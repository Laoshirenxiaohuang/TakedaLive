package com.takedalive.app.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import com.takedalive.app.R
import com.takedalive.app.data.AppPrefs
import com.takedalive.app.net.PicartoApi
import com.takedalive.app.net.PicartoStatus
import com.takedalive.app.ui.MainActivity
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

object LiveMonitorRepository {
    private val _status = MutableStateFlow<PicartoStatus?>(null)
    val status: StateFlow<PicartoStatus?> = _status.asStateFlow()

    fun update(status: PicartoStatus) {
        _status.value = status
    }
}

class LiveMonitorService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private lateinit var prefs: AppPrefs
    private var pollJob: Job? = null
    private var lastChannel: String = ""
    private var wasLive: Boolean? = null
    private var lastNotifTitle: String = ""
    private var lastNotifText: String = ""

    override fun onCreate() {
        super.onCreate()
        prefs = AppPrefs(this)
        ensureChannels(this)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_CHECK_NOW -> {
                startMonitorForeground()
                scope.launch { checkOnce() }
            }
            ACTION_TEST_ALERT -> {
                postTestAlert(this, prefs)
                if (!prefs.backgroundMonitor) {
                    stopSelf()
                    return START_NOT_STICKY
                }
            }
            else -> {
                startMonitorForeground()
                ensurePollingLoop()
            }
        }
        return START_STICKY
    }

    private fun startMonitorForeground() {
        val status = LiveMonitorRepository.status.value
        val notif = buildMonitorNotification(status)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIF_ID_MONITOR,
                notif,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
            )
        } else {
            startForeground(NOTIF_ID_MONITOR, notif)
        }
    }

    private fun ensurePollingLoop() {
        if (pollJob?.isActive == true) return
        pollJob = scope.launch {
            while (isActive) {
                val isLiveNow = checkOnce()
                val waitSec = if (isLiveNow) 15 else prefs.monitorIntervalSec
                delay(waitSec * 1000L)
            }
        }
    }

    private suspend fun checkOnce(): Boolean {
        val ch = prefs.picartoChannel
        if (ch != lastChannel) {
            lastChannel = ch
            wasLive = null
        }
        val status = runCatching { PicartoApi.fetchStatus(ch, prefs.preferredEdge) }.getOrNull() ?: return wasLive == true
        val isLive = status.online || status.streaming
        LiveMonitorRepository.update(status)

        val (title, text) = formatMonitorText(status)
        if (title != lastNotifTitle || text != lastNotifText) {
            lastNotifTitle = title
            lastNotifText = text
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.notify(NOTIF_ID_MONITOR, buildMonitorNotification(title, text))
        }

        if (wasLive == false && isLive && prefs.notifyOnLive) {
            postLiveAlert(status)
        }
        wasLive = isLive
        return isLive
    }

    private fun formatMonitorText(status: PicartoStatus?): Pair<String, String> {
        val isEn = prefs.uiLang == "en"
        val ch = prefs.picartoChannel
        val isLive = status?.let { it.online || it.streaming } == true
        val title = if (isLive) {
            if (isEn) "TakedaLive · LIVE: $ch" else "TakedaLive · 直播中: $ch"
        } else {
            if (isEn) "TakedaLive · Watching $ch" else "TakedaLive · 后台蹲播: $ch"
        }
        val intervalSec = prefs.monitorIntervalSec
        val text = if (isLive) {
            val v = status?.viewers ?: 0L
            if (isEn) "$v viewers · ${status?.title.orEmpty()}"
            else "$v 观看 · ${status?.title.orEmpty()}"
        } else {
            if (isEn) "Checking every ${intervalSec}s for live status"
            else "每 $intervalSec 秒自动检测开播状态"
        }
        return title to text
    }

    private fun buildMonitorNotification(status: PicartoStatus?): Notification {
        val (title, text) = formatMonitorText(status)
        return buildMonitorNotification(title, text)
    }

    private fun buildMonitorNotification(title: String, text: String): Notification {
        val openIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        return NotificationCompat.Builder(this, CHANNEL_MONITOR)
            .setSmallIcon(R.drawable.ic_live_dot)
            .setContentTitle(title)
            .setContentText(text)
            .setContentIntent(openIntent)
            .setOngoing(true)
            .setSilent(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .build()
    }

    private fun postLiveAlert(status: PicartoStatus) {
        val isEn = prefs.uiLang == "en"
        val title = if (isEn) "${status.channel} is LIVE!" else "${status.channel} 已开播！"
        val body = if (isEn) {
            "${status.title.ifBlank { "Tap to watch now" }}"
        } else {
            "${status.title.ifBlank { "点击通知立即观看" }}"
        }
        notifyHighPriority(this, NOTIF_ID_ALERT, title, body)
    }

    override fun onDestroy() {
        pollJob?.cancel()
        scope.cancel()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    companion object {
        const val CHANNEL_MONITOR = "takedalive_monitor"
        const val CHANNEL_ALERT = "takedalive_live_alert"
        const val NOTIF_ID_MONITOR = 1001
        const val NOTIF_ID_ALERT = 1002

        const val ACTION_START = "com.takedalive.app.action.START"
        const val ACTION_STOP = "com.takedalive.app.action.STOP"
        const val ACTION_CHECK_NOW = "com.takedalive.app.action.CHECK_NOW"
        const val ACTION_TEST_ALERT = "com.takedalive.app.action.TEST_ALERT"

        fun ensureChannels(context: Context) {
            val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val monitor = NotificationChannel(
                CHANNEL_MONITOR,
                "Background Live Monitor",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Ongoing status notification while watching channel status"
                setShowBadge(false)
            }
            val alert = NotificationChannel(
                CHANNEL_ALERT,
                "Live Start Alerts",
                NotificationManager.IMPORTANCE_HIGH
            ).apply {
                description = "High-priority alerts when the channel goes live"
                enableVibration(true)
            }
            nm.createNotificationChannel(monitor)
            nm.createNotificationChannel(alert)
        }

        fun notifyHighPriority(context: Context, id: Int, title: String, body: String) {
            ensureChannels(context)
            val openIntent = PendingIntent.getActivity(
                context,
                id,
                Intent(context, MainActivity::class.java).apply {
                    flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            val notif = NotificationCompat.Builder(context, CHANNEL_ALERT)
                .setSmallIcon(R.drawable.ic_live_dot)
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(NotificationCompat.BigTextStyle().bigText(body))
                .setContentIntent(openIntent)
                .setAutoCancel(true)
                .setPriority(NotificationCompat.PRIORITY_HIGH)
                .setDefaults(NotificationCompat.DEFAULT_ALL)
                .build()
            val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.notify(id, notif)
        }

        fun postTestAlert(context: Context, prefs: AppPrefs) {
            val isEn = prefs.uiLang == "en"
            val title = if (isEn) "TakedaLive Alerts Ready" else "TakedaLive 开播提醒正常"
            val body = if (isEn) {
                "You will be alerted when ${prefs.picartoChannel} goes live. Tap to open."
            } else {
                "检测到 ${prefs.picartoChannel} 开播时将弹出提醒，点击可快速打开"
            }
            notifyHighPriority(context, NOTIF_ID_ALERT + 1, title, body)
        }

        fun start(context: Context) {
            runCatching {
                val intent = Intent(context, LiveMonitorService::class.java).apply { action = ACTION_START }
                ContextCompat.startForegroundService(context, intent)
            }
        }

        fun checkNow(context: Context) {
            runCatching {
                val intent = Intent(context, LiveMonitorService::class.java).apply { action = ACTION_CHECK_NOW }
                ContextCompat.startForegroundService(context, intent)
            }
        }

        fun stop(context: Context) {
            runCatching {
                context.stopService(Intent(context, LiveMonitorService::class.java))
            }
        }
    }
}
