package com.takedalive.app.ui

import android.Manifest
import android.app.PictureInPictureParams
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Rational
import android.view.TextureView
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import android.widget.Toast
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.OptIn
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.content.ContextCompat
import androidx.core.os.LocaleListCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.lifecycleScope
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.VideoSize
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.okhttp.OkHttpDataSource
import androidx.media3.exoplayer.DefaultLivePlaybackSpeedControl
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.hls.HlsMediaSource
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.exoplayer.upstream.DefaultLoadErrorHandlingPolicy
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.takedalive.app.BuildConfig
import com.takedalive.app.R
import com.takedalive.app.data.AppPrefs
import com.takedalive.app.databinding.ActivityMainBinding
import com.takedalive.app.net.AppUpdater
import com.takedalive.app.net.Fc2ChatClient
import com.takedalive.app.net.Fc2ChatState
import com.takedalive.app.net.HttpClients
import com.takedalive.app.net.InstallResult
import com.takedalive.app.net.PicartoApi
import com.takedalive.app.net.PicartoStatus
import com.takedalive.app.net.UpdateUiState
import com.takedalive.app.service.LiveMonitorRepository
import com.takedalive.app.service.LiveMonitorService
import com.takedalive.app.storage.ChatLogStore
import com.takedalive.app.storage.SnapshotStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.util.Locale

class MainActivity : AppCompatActivity() {

    private lateinit var binding: ActivityMainBinding
    private lateinit var prefs: AppPrefs
    private lateinit var chatLogStore: ChatLogStore
    private lateinit var chatClient: Fc2ChatClient
    private val chatAdapter = ChatAdapter()

    private var player: ExoPlayer? = null
    private var currentStreamUrl: String? = null
    private var currentPicarto: PicartoStatus? = null
    private var chatAutoScroll = true
    private var isFullscreen = false
    private var updateBannerDismissed = false
    private var noticeExpanded = false
    private var playerRetryCount = 0
    private var chatHistorySeeded = false
    private val seenChatIds = HashSet<String>()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val retryRunnable = Runnable {
        val p = currentPicarto ?: return@Runnable
        if (p.online || p.streaming) {
            currentStreamUrl = null
            playCurrentStream(p)
        }
    }
    private val hudRunnable = object : Runnable {
        override fun run() {
            updateHud()
            mainHandler.postDelayed(this, 1000L)
        }
    }

    private val notifPermLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted && prefs.backgroundMonitor) {
            LiveMonitorService.start(this)
        }
    }

    private val unknownSourcesLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult()
    ) {
        val pending = AppUpdater.pendingInstallFile
        if (pending != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
            packageManager.canRequestPackageInstalls()
        ) {
            AppUpdater.pendingInstallFile = null
            val res = AppUpdater.installApk(this, pending)
            if (res == InstallResult.ERROR) {
                Toast.makeText(this, R.string.update_install_error, Toast.LENGTH_SHORT).show()
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        prefs = AppPrefs(this)
        applySavedAppearance()
        super.onCreate(savedInstanceState)

        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val isLight = prefs.themeMode != "dark"
        WindowCompat.getInsetsController(window, binding.root).apply {
            isAppearanceLightStatusBars = isLight
            isAppearanceLightNavigationBars = isLight
        }

        AppUpdater.cleanupOldApks(this)
        chatLogStore = ChatLogStore(this)
        chatClient = Fc2ChatClient(
            initialDomain = prefs.fc2Domain,
            initialRoomId = prefs.fc2RoomId
        ) { roomId, msg ->
            if (prefs.autoSaveChat) {
                chatLogStore.appendAutoLog(roomId, msg)
            }
        }

        setupPlayer()
        setupUi()
        observeFlows()
        updateLayoutForOrientation(resources.configuration.orientation)

        chatClient.start()
        if (prefs.backgroundMonitor) {
            ensureNotifPermissionAndStartMonitor()
        }
        refreshPicartoNow()

        if (prefs.autoCheckUpdate && prefs.updateUrl.isNotBlank()) {
            lifecycleScope.launch {
                delay(3000L)
                AppUpdater.checkNow(
                    prefs.updateUrl,
                    BuildConfig.VERSION_NAME,
                    BuildConfig.VERSION_CODE
                )
            }
        }
    }

    private fun applySavedAppearance() {
        val targetNight = if (prefs.themeMode == "dark") {
            AppCompatDelegate.MODE_NIGHT_YES
        } else {
            AppCompatDelegate.MODE_NIGHT_NO
        }
        if (AppCompatDelegate.getDefaultNightMode() != targetNight) {
            AppCompatDelegate.setDefaultNightMode(targetNight)
        }
        val targetLocales = LocaleListCompat.forLanguageTags(prefs.uiLang)
        if (AppCompatDelegate.getApplicationLocales() != targetLocales) {
            AppCompatDelegate.setApplicationLocales(targetLocales)
        }
    }

    @OptIn(UnstableApi::class)
    private fun setupPlayer() {
        player?.release()
        val weakNet = prefs.weakNetworkMode
        val loadControl = if (weakNet) {
            DefaultLoadControl.Builder()
                .setBufferDurationsMs(15_000, 60_000, 3_500, 6_000)
                .setPrioritizeTimeOverSizeThresholds(true)
                .build()
        } else {
            DefaultLoadControl.Builder()
                .setBufferDurationsMs(5_000, 20_000, 1_500, 2_500)
                .build()
        }
        val liveSpeed = DefaultLivePlaybackSpeedControl.Builder()
            .setFallbackMaxPlaybackSpeed(if (weakNet) 1.12f else 1.25f)
            .build()
        val dataSourceFactory = OkHttpDataSource.Factory(HttpClients.media)
        val exo = ExoPlayer.Builder(this)
            .setLoadControl(loadControl)
            .setLivePlaybackSpeedControl(liveSpeed)
            .setMediaSourceFactory(
                DefaultMediaSourceFactory(dataSourceFactory)
                    .setLoadErrorHandlingPolicy(DefaultLoadErrorHandlingPolicy(if (weakNet) 6 else 4))
            )
            .build()
        exo.addListener(object : Player.Listener {
            override fun onVideoSizeChanged(videoSize: VideoSize) {
                if (videoSize.width > 0 && videoSize.height > 0) {
                    binding.tvHudRes.text = "${videoSize.width}x${videoSize.height}"
                    binding.tvHudRes.visibility = View.VISIBLE
                }
            }

            override fun onPlaybackStateChanged(playbackState: Int) {
                if (playbackState == Player.STATE_READY) {
                    playerRetryCount = 0
                }
            }

            override fun onPlayerError(error: PlaybackException) {
                val p = currentPicarto ?: return
                if (!(p.online || p.streaming)) return
                playerRetryCount += 1
                if (playerRetryCount >= 4 && prefs.playbackMode == "hls" && !p.mp4Url.isNullOrBlank()) {
                    playerRetryCount = 0
                    prefs.playbackMode = "mp4"
                    renderModeSegmented()
                    Toast.makeText(this@MainActivity, R.string.toast_fallback_mp4, Toast.LENGTH_SHORT).show()
                    currentStreamUrl = null
                    playCurrentStream(p)
                    return
                }
                val delayMs = minOf(8_000L, 2_000L * (1L shl (playerRetryCount - 1).coerceAtMost(2)))
                mainHandler.removeCallbacks(retryRunnable)
                mainHandler.postDelayed(retryRunnable, delayMs)
            }
        })
        binding.playerView.player = exo
        player = exo
    }

    private fun setupUi() {
        renderQuickThemeIcon()
        renderModeSegmented()
        renderWeakNetChip()
        renderHostSoundBtn()
        renderAnonChip()

        binding.etRoomId.setText(prefs.fc2RoomId)
        binding.tvRoomChipText.text = "#${prefs.fc2RoomId}"
        binding.swAutoSaveDrawer.isChecked = prefs.autoSaveChat
        binding.etNick.setText(prefs.chatNick)
        binding.etNick.visibility = if (prefs.chatAnonymous) View.GONE else View.VISIBLE

        binding.etChatInput.setOnFocusChangeListener { _, hasFocus ->
            binding.composerCard.isActivated = hasFocus
        }

        // Top bar quick rail controls
        binding.btnThemeQuick.setOnClickListener {
            val next = if (prefs.themeMode == "dark") "light" else "dark"
            prefs.themeMode = next
            AppCompatDelegate.setDefaultNightMode(
                if (next == "dark") AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO
            )
        }
        binding.btnLangQuick.setOnClickListener {
            val next = if (prefs.uiLang == "en") "zh" else "en"
            prefs.uiLang = next
            AppCompatDelegate.setApplicationLocales(LocaleListCompat.forLanguageTags(next))
        }
        binding.btnVault.setOnClickListener {
            VaultBottomSheet(chatLogStore).show(supportFragmentManager, "vault")
        }
        binding.btnSettings.setOnClickListener {
            SettingsBottomSheet(
                prefs = prefs,
                onChannelChanged = { ch ->
                    prefs.picartoChannel = ch
                    currentStreamUrl = null
                    stopPlayback()
                    refreshPicartoNow()
                    if (prefs.backgroundMonitor) LiveMonitorService.checkNow(this)
                },
                onRoomChanged = { room ->
                    prefs.fc2RoomId = room
                    binding.etRoomId.setText(room)
                    binding.tvRoomChipText.text = "#$room"
                    chatClient.switchRoom(prefs.fc2Domain, room)
                },
                onAutoSaveChanged = { enabled ->
                    prefs.autoSaveChat = enabled
                    binding.swAutoSaveDrawer.isChecked = enabled
                },
                onHostSoundChanged = { enabled ->
                    prefs.hostMsgSound = enabled
                    renderHostSoundBtn()
                },
                onTestHostSound = {
                    HostChimePlayer.play(force = true)
                },
                onWeakNetChanged = { enabled ->
                    prefs.weakNetworkMode = enabled
                    renderWeakNetChip()
                    currentStreamUrl = null
                    setupPlayer()
                    currentPicarto?.let { if (it.online || it.streaming) playCurrentStream(it) }
                },
                onMonitorChanged = { enabled ->
                    prefs.backgroundMonitor = enabled
                    if (enabled) ensureNotifPermissionAndStartMonitor()
                    else LiveMonitorService.stop(this)
                },
                onNotifyChanged = { enabled ->
                    prefs.notifyOnLive = enabled
                    if (enabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                        requestNotificationPermissionIfNeeded()
                    }
                },
                onTestAlert = {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
                        ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
                    ) {
                        requestNotificationPermissionIfNeeded()
                    } else {
                        LiveMonitorService.postTestAlert(this, prefs)
                    }
                },
                onThemeChanged = { mode ->
                    prefs.themeMode = mode
                    AppCompatDelegate.setDefaultNightMode(
                        if (mode == "dark") AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO
                    )
                },
                onLangChanged = { lang ->
                    prefs.uiLang = lang
                    AppCompatDelegate.setApplicationLocales(LocaleListCompat.forLanguageTags(lang))
                },
                onCheckUpdate = { url -> triggerUpdateCheck(url) },
                onDownloadOrInstallUpdate = { handleUpdatePrimaryAction() },
                onCancelUpdate = {
                    AppUpdater.cancelDownload()
                    Toast.makeText(this, R.string.update_toast_cancelled, Toast.LENGTH_SHORT).show()
                }
            ).show(supportFragmentManager, "settings")
        }

        // Update strip buttons
        binding.btnUpdateBannerAction.setOnClickListener { handleUpdatePrimaryAction() }
        binding.btnUpdateBannerDismiss.setOnClickListener {
            updateBannerDismissed = true
            binding.updateStrip.visibility = View.GONE
        }

        // Player & Streamer Bar controls
        binding.btnCheckNow.setOnClickListener { refreshPicartoNow() }
        binding.btnOpenWeb.setOnClickListener {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://picarto.tv/${prefs.picartoChannel}")))
        }
        binding.btnWeakNetChip.setOnClickListener {
            val next = !prefs.weakNetworkMode
            prefs.weakNetworkMode = next
            renderWeakNetChip()
            currentStreamUrl = null
            setupPlayer()
            currentPicarto?.let { if (it.online || it.streaming) playCurrentStream(it) }
        }
        binding.btnSegHls.setOnClickListener { switchPlaybackMode("hls") }
        binding.btnSegMp4.setOnClickListener { switchPlaybackMode("mp4") }
        binding.btnQuickShot.setOnClickListener { takeSnapshot() }
        binding.btnReloadStream.setOnClickListener {
            currentStreamUrl = null
            val p = currentPicarto
            if (p != null && (p.online || p.streaming)) playCurrentStream(p)
            else refreshPicartoNow()
        }

        // HUD controls
        binding.btnHudLiveSync.setOnClickListener { syncToLiveEdge() }
        binding.btnHudShot.setOnClickListener { takeSnapshot() }
        binding.btnHudPip.setOnClickListener { enterPipMode() }
        binding.btnHudFullscreen.setOnClickListener { toggleFullscreen() }

        // Chat
        val lm = LinearLayoutManager(this).apply { stackFromEnd = true }
        binding.rvChat.layoutManager = lm
        binding.rvChat.adapter = chatAdapter
        binding.rvChat.addOnScrollListener(object : RecyclerView.OnScrollListener() {
            override fun onScrolled(rv: RecyclerView, dx: Int, dy: Int) {
                val atBottom = !rv.canScrollVertically(1)
                chatAutoScroll = atBottom
                binding.btnJumpLatest.visibility = if (atBottom) View.GONE else View.VISIBLE
            }
        })
        binding.btnJumpLatest.setOnClickListener {
            val count = chatAdapter.itemCount
            if (count > 0) binding.rvChat.scrollToPosition(count - 1)
            chatAutoScroll = true
            binding.btnJumpLatest.visibility = View.GONE
        }
        binding.btnRoomChip.setOnClickListener {
            binding.chatDrawer.visibility =
                if (binding.chatDrawer.visibility == View.VISIBLE) View.GONE else View.VISIBLE
        }
        binding.btnSwitchRoom.setOnClickListener {
            val room = binding.etRoomId.text.toString().trim()
            if (room.isNotEmpty()) {
                prefs.fc2RoomId = room
                binding.tvRoomChipText.text = "#$room"
                chatClient.switchRoom(prefs.fc2Domain, room)
                Toast.makeText(this, getString(R.string.toast_room_switched, room), Toast.LENGTH_SHORT).show()
            }
        }
        binding.btnOpenFc2Web.setOnClickListener {
            val domain = prefs.fc2Domain.trimEnd('/')
            val room = prefs.fc2RoomId
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("$domain/$room/")))
        }
        binding.swAutoSaveDrawer.setOnCheckedChangeListener { _, checked ->
            prefs.autoSaveChat = checked
        }
        binding.btnHostSound.setOnClickListener {
            val next = !prefs.hostMsgSound
            prefs.hostMsgSound = next
            renderHostSoundBtn()
            if (next) HostChimePlayer.play(force = true)
        }
        binding.btnSaveChat.setOnClickListener { exportChat("txt") }
        binding.btnExportTxt.setOnClickListener { exportChat("txt") }
        binding.btnExportJson.setOnClickListener { exportChat("json") }
        binding.btnReconnectChat.setOnClickListener {
            chatClient.reconnect()
            Toast.makeText(this, R.string.toast_reconnecting, Toast.LENGTH_SHORT).show()
        }
        binding.noticeWrap.setOnClickListener {
            noticeExpanded = !noticeExpanded
            binding.tvRoomNotice.maxLines = if (noticeExpanded) 12 else 2
            binding.ivNoticeChevron.animate().rotation(if (noticeExpanded) 180f else 0f).setDuration(180).start()
        }

        binding.btnAnonChip.setOnClickListener {
            prefs.chatAnonymous = !prefs.chatAnonymous
            renderAnonChip()
        }
        binding.btnSendChat.setOnClickListener { sendChatMessage() }
        binding.etChatInput.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_SEND) {
                sendChatMessage()
                true
            } else false
        }
    }

    private fun renderQuickThemeIcon() {
        val isDark = prefs.themeMode == "dark"
        binding.btnThemeQuick.setImageResource(if (isDark) R.drawable.ic_sun else R.drawable.ic_moon)
    }

    private fun renderModeSegmented() {
        val isMp4 = prefs.playbackMode == "mp4"
        val primary = ContextCompat.getColor(this, R.color.text_primary)
        val secondary = ContextCompat.getColor(this, R.color.text_secondary)
        if (isMp4) {
            binding.btnSegMp4.setBackgroundResource(R.drawable.bg_seg_active)
            binding.btnSegMp4.setTextColor(primary)
            binding.btnSegHls.background = null
            binding.btnSegHls.setTextColor(secondary)
        } else {
            binding.btnSegHls.setBackgroundResource(R.drawable.bg_seg_active)
            binding.btnSegHls.setTextColor(primary)
            binding.btnSegMp4.background = null
            binding.btnSegMp4.setTextColor(secondary)
        }
    }

    private fun switchPlaybackMode(mode: String) {
        if (prefs.playbackMode == mode) return
        prefs.playbackMode = mode
        renderModeSegmented()
        currentStreamUrl = null
        currentPicarto?.let { if (it.online || it.streaming) playCurrentStream(it) }
    }

    private fun renderWeakNetChip() {
        val on = prefs.weakNetworkMode
        binding.btnWeakNetChip.setBackgroundResource(if (on) R.drawable.bg_pill_accent else R.drawable.bg_pill_neutral)
        setDotColor(binding.weakNetDot, if (on) R.color.accent else R.color.text_muted)
        binding.tvWeakNetChip.setTextColor(
            ContextCompat.getColor(this, if (on) R.color.accent_ink else R.color.text_secondary)
        )
    }

    private fun renderHostSoundBtn() {
        val on = prefs.hostMsgSound
        binding.btnHostSound.setImageResource(if (on) R.drawable.ic_volume_on else R.drawable.ic_volume_off)
        binding.btnHostSound.isSelected = on
        binding.btnHostSound.setColorFilter(
            ContextCompat.getColor(this, if (on) R.color.accent_ink else R.color.text_muted)
        )
    }

    private fun renderAnonChip() {
        val isAnon = prefs.chatAnonymous
        if (isAnon) {
            binding.btnAnonChip.setBackgroundResource(R.drawable.bg_pill_amber)
            binding.ivAnonIcon.setColorFilter(ContextCompat.getColor(this, R.color.amber_ink))
            binding.tvAnonLabel.setTextColor(ContextCompat.getColor(this, R.color.amber_ink))
            binding.etNick.visibility = View.GONE
        } else {
            binding.btnAnonChip.setBackgroundResource(R.drawable.bg_input_sm)
            binding.ivAnonIcon.setColorFilter(ContextCompat.getColor(this, R.color.text_secondary))
            binding.tvAnonLabel.setTextColor(ContextCompat.getColor(this, R.color.text_secondary))
            binding.etNick.visibility = View.VISIBLE
        }
    }

    private fun triggerUpdateCheck(url: String) {
        updateBannerDismissed = false
        lifecycleScope.launch {
            val st = AppUpdater.checkNow(url, BuildConfig.VERSION_NAME, BuildConfig.VERSION_CODE)
            when (st.status) {
                "available" -> Toast.makeText(
                    this@MainActivity,
                    getString(R.string.update_toast_available, st.latestVersion.orEmpty()),
                    Toast.LENGTH_SHORT
                ).show()
                "up_to_date" -> Toast.makeText(
                    this@MainActivity,
                    getString(R.string.update_toast_up_to_date, st.currentVersion),
                    Toast.LENGTH_SHORT
                ).show()
                "unconfigured" -> Toast.makeText(this@MainActivity, R.string.update_err_empty, Toast.LENGTH_SHORT).show()
                "error" -> Toast.makeText(this@MainActivity, st.message, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun handleUpdatePrimaryAction() {
        val st = AppUpdater.state.value
        if (st.status == "ready_to_install" && !st.apkPath.isNullOrBlank()) {
            when (AppUpdater.installApk(this, File(st.apkPath))) {
                InstallResult.NEED_PERMISSION -> {
                    Toast.makeText(this, R.string.update_need_perm, Toast.LENGTH_LONG).show()
                    unknownSourcesLauncher.launch(AppUpdater.buildUnknownSourcesIntent(this))
                }
                InstallResult.ERROR -> Toast.makeText(this, R.string.update_install_error, Toast.LENGTH_SHORT).show()
                InstallResult.LAUNCHED -> {}
            }
        } else if (st.status == "available") {
            updateBannerDismissed = false
            lifecycleScope.launch {
                val done = AppUpdater.downloadApk(applicationContext)
                if (done.status == "ready_to_install") {
                    Toast.makeText(this@MainActivity, R.string.update_toast_ready, Toast.LENGTH_SHORT).show()
                } else if (done.message == "UPDATE_CANCELLED") {
                    Toast.makeText(this@MainActivity, R.string.update_toast_cancelled, Toast.LENGTH_SHORT).show()
                } else if (done.status == "error") {
                    Toast.makeText(this@MainActivity, done.message, Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    private fun renderUpdateBanner(u: UpdateUiState) {
        val hasAlert = u.status == "available" || u.status == "downloading" || u.status == "ready_to_install"
        binding.updateDot.visibility = if (hasAlert) View.VISIBLE else View.GONE
        if (hasAlert) setDotColor(binding.updateDot, if (u.status == "ready_to_install") R.color.live else R.color.accent)

        val show = hasAlert && !updateBannerDismissed && !isFullscreen && !isInPictureInPictureMode
        binding.updateStrip.visibility = if (show) View.VISIBLE else View.GONE
        if (!show) return

        binding.tvUpdateBannerTag.text = "v${u.latestVersion.orEmpty()}"
        binding.tvUpdateBannerTitle.text =
            if (u.status == "ready_to_install") getString(R.string.update_ready_title)
            else getString(R.string.update_available_title)
        binding.tvUpdateBannerMsg.text = when (u.status) {
            "downloading" -> getString(R.string.update_status_downloading, u.progressPct)
            else -> u.releaseNotes.lineSequence().firstOrNull()?.trim().orEmpty().ifBlank { u.assetName.orEmpty() }
        }
        binding.pbUpdateBanner.visibility =
            if (u.status == "downloading" || u.status == "ready_to_install") View.VISIBLE else View.GONE
        binding.pbUpdateBanner.progress = u.progressPct
        binding.btnUpdateBannerAction.visibility =
            if (u.status == "downloading") View.GONE else View.VISIBLE
        binding.btnUpdateBannerAction.text =
            if (u.status == "ready_to_install") getString(R.string.update_install)
            else getString(R.string.update_download)
    }

    private fun observeFlows() {
        lifecycleScope.launch {
            LiveMonitorRepository.status.collect { status ->
                if (status != null) renderPicarto(status)
            }
        }
        lifecycleScope.launch {
            AppUpdater.state.collect { st -> renderUpdateBanner(st) }
        }
        lifecycleScope.launch {
            chatClient.state.collect { st -> renderChatState(st) }
        }
        lifecycleScope.launch {
            chatClient.messages.collect { list ->
                val hostName = chatClient.state.value.hostName
                if (!chatHistorySeeded) {
                    if (list.isNotEmpty()) {
                        list.forEach { seenChatIds.add(it.id) }
                        chatHistorySeeded = true
                    }
                } else {
                    var shouldChime = false
                    for (m in list) {
                        if (seenChatIds.add(m.id)) {
                            if (prefs.hostMsgSound && Fc2ChatClient.isHostMessage(m, hostName)) {
                                shouldChime = true
                            }
                        }
                    }
                    if (shouldChime) HostChimePlayer.play(force = false)
                }
                val tail = if (list.size > 300) list.takeLast(300) else list
                chatAdapter.submitList(tail) {
                    if (chatAutoScroll && tail.isNotEmpty()) {
                        binding.rvChat.scrollToPosition(tail.size - 1)
                    }
                }
            }
        }
    }

    private fun refreshPicartoNow() {
        lifecycleScope.launch {
            val status = runCatching { PicartoApi.fetchStatus(prefs.picartoChannel) }.getOrNull()
            if (status != null) {
                LiveMonitorRepository.update(status)
                renderPicarto(status)
            }
        }
    }

    private fun renderPicarto(p: PicartoStatus) {
        currentPicarto = p
        val isLive = p.online || p.streaming
        binding.liveBadge.setBackgroundResource(if (isLive) R.drawable.bg_pill_live else R.drawable.bg_pill_neutral)
        binding.streamerAvatarRing.setBackgroundResource(if (isLive) R.drawable.bg_avatar_live_ring else R.drawable.bg_avatar_idle_ring)
        setDotColor(binding.liveDot, if (isLive) R.color.live else R.color.text_muted)
        binding.tvLiveBadge.text = if (isLive) {
            getString(R.string.live_online, p.viewers)
        } else {
            getString(R.string.live_offline)
        }
        binding.tvLiveBadge.setTextColor(
            ContextCompat.getColor(this, if (isLive) R.color.live_ink else R.color.text_secondary)
        )
        binding.tvStreamTitle.text = "${p.channel} — ${p.title.ifBlank { getString(R.string.stream_no_title) }}"
        val metaParts = mutableListOf<String>()
        p.videoInfo?.let { metaParts.add(it) }
        p.edgeOrigin?.let { metaParts.add(it) }
        metaParts.add(p.checkedAt)
        binding.tvStreamMeta.text = metaParts.joinToString(" · ")

        if (isLive) {
            binding.offlineOverlay.visibility = View.GONE
            binding.playerHud.visibility = View.VISIBLE
            playCurrentStream(p)
        } else {
            stopPlayback()
            binding.offlineOverlay.visibility = View.VISIBLE
            binding.playerHud.visibility = View.GONE
            binding.tvOfflineTitle.text = getString(R.string.offline_title, p.channel)
            binding.tvOfflineSub.text = if (!p.lastLive.isNullOrBlank()) {
                getString(R.string.offline_last_live, p.lastLive)
            } else {
                getString(R.string.offline_auto_wait)
            }
        }
    }

    @OptIn(UnstableApi::class)
    private fun playCurrentStream(p: PicartoStatus) {
        val targetUrl = if (prefs.playbackMode == "mp4") {
            p.mp4Url ?: p.hlsUrl
        } else {
            p.hlsUrl ?: p.mp4Url
        } ?: return
        if (targetUrl == currentStreamUrl) return
        currentStreamUrl = targetUrl

        val exo = player ?: return
        val dataSourceFactory = OkHttpDataSource.Factory(HttpClients.media)
        val item = MediaItem.Builder()
            .setUri(targetUrl)
            .apply {
                if (targetUrl.contains(".m3u8")) setMimeType(MimeTypes.APPLICATION_M3U8)
            }
            .build()
        if (targetUrl.contains(".m3u8")) {
            val hlsSource = HlsMediaSource.Factory(dataSourceFactory)
                .setAllowChunklessPreparation(true)
                .setLoadErrorHandlingPolicy(DefaultLoadErrorHandlingPolicy(if (prefs.weakNetworkMode) 6 else 4))
                .createMediaSource(item)
            exo.setMediaSource(hlsSource)
        } else {
            exo.setMediaItem(item)
        }
        exo.prepare()
        exo.playWhenReady = true
    }

    private fun stopPlayback() {
        currentStreamUrl = null
        player?.stop()
        player?.clearMediaItems()
        binding.tvHudRes.visibility = View.GONE
    }

    private fun syncToLiveEdge() {
        val exo = player ?: return
        if (exo.isCurrentMediaItemLive) {
            exo.seekToDefaultPosition()
        } else {
            exo.seekTo(exo.duration.coerceAtLeast(0L))
        }
        exo.playWhenReady = true
        Toast.makeText(this, R.string.toast_synced_live, Toast.LENGTH_SHORT).show()
    }

    private fun updateHud() {
        val exo = player ?: return
        if (binding.playerHud.visibility != View.VISIBLE) return
        val offsetMs = exo.currentLiveOffset
        val aheadSec = ((exo.bufferedPosition - exo.currentPosition).coerceAtLeast(0L)) / 1000.0

        binding.tvHudBuf.text = String.format(Locale.US, "BUF %.1fs", aheadSec)
        val bufColor = when {
            aheadSec >= 4.0 -> "#6EE7B7"
            aheadSec < 2.0 -> "#FCD34D"
            else -> "#F4F4F6"
        }
        binding.tvHudBuf.setTextColor(Color.parseColor(bufColor))

        binding.btnHudLiveSync.text = if (offsetMs >= 0L && offsetMs < 600_000L) {
            String.format(Locale.US, "LIVE · %.1fs", offsetMs / 1000.0)
        } else {
            "LIVE"
        }
    }

    private fun takeSnapshot() {
        val textureView = findTextureView(binding.playerView)
        val bmp = textureView?.bitmap
        if (bmp == null || bmp.width == 0 || bmp.height == 0) {
            Toast.makeText(this, R.string.toast_snap_no_frame, Toast.LENGTH_SHORT).show()
            return
        }
        binding.shutterFlash.alpha = 0.85f
        binding.shutterFlash.animate().alpha(0f).setDuration(300).start()

        val channel = currentPicarto?.channel ?: prefs.picartoChannel
        lifecycleScope.launch {
            val result = withContext(Dispatchers.IO) {
                SnapshotStore.saveBitmapPng(applicationContext, channel, bmp)
            }
            bmp.recycle()
            result.onSuccess { item ->
                Toast.makeText(
                    this@MainActivity,
                    getString(R.string.toast_snap_saved, item.fileName, item.width, item.height),
                    Toast.LENGTH_SHORT
                ).show()
            }.onFailure {
                Toast.makeText(this@MainActivity, R.string.toast_snap_failed, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun findTextureView(root: View): TextureView? {
        if (root is TextureView) return root
        if (root is ViewGroup) {
            for (i in 0 until root.childCount) {
                val found = findTextureView(root.getChildAt(i))
                if (found != null) return found
            }
        }
        return null
    }

    private fun enterPipMode() {
        if (!packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)) {
            Toast.makeText(this, R.string.toast_pip_unsupported, Toast.LENGTH_SHORT).show()
            return
        }
        val params = PictureInPictureParams.Builder()
            .setAspectRatio(Rational(16, 9))
            .build()
        enterPictureInPictureMode(params)
    }

    override fun onPictureInPictureModeChanged(
        isInPictureInPictureMode: Boolean,
        newConfig: Configuration
    ) {
        super.onPictureInPictureModeChanged(isInPictureInPictureMode, newConfig)
        val chromeVis = if (isInPictureInPictureMode) View.GONE else View.VISIBLE
        binding.topBar.visibility = chromeVis
        binding.topBarDivider.visibility = chromeVis
        binding.streamerStrip.visibility = chromeVis
        binding.chatSection.visibility = chromeVis
        binding.playerHud.visibility = if (isInPictureInPictureMode) View.GONE else {
            if (currentPicarto?.let { it.online || it.streaming } == true) View.VISIBLE else View.GONE
        }
        binding.playerView.useController = !isInPictureInPictureMode
        updatePlayerCardLayout(isInPictureInPictureMode || isFullscreen || newConfig.orientation == Configuration.ORIENTATION_LANDSCAPE)
        renderUpdateBanner(AppUpdater.state.value)
    }

    private fun toggleFullscreen() {
        isFullscreen = !isFullscreen
        requestedOrientation = if (isFullscreen) {
            ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        } else {
            ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        }
        val ctrl = WindowCompat.getInsetsController(window, binding.root)
        if (isFullscreen) {
            ctrl.hide(WindowInsetsCompat.Type.systemBars())
            ctrl.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        } else {
            ctrl.show(WindowInsetsCompat.Type.systemBars())
        }
        updateLayoutForOrientation(if (isFullscreen) Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (!isInPictureInPictureMode) {
            updateLayoutForOrientation(newConfig.orientation)
        }
    }

    private fun updateLayoutForOrientation(orientation: Int) {
        val land = orientation == Configuration.ORIENTATION_LANDSCAPE
        val chromeVis = if (land) View.GONE else View.VISIBLE
        binding.topBar.visibility = chromeVis
        binding.topBarDivider.visibility = chromeVis
        binding.streamerStrip.visibility = chromeVis
        binding.chatSection.visibility = chromeVis
        updatePlayerCardLayout(land)
        renderUpdateBanner(AppUpdater.state.value)
    }

    private fun updatePlayerCardLayout(full: Boolean) {
        val dp = resources.displayMetrics.density
        val lp = binding.playerCard.layoutParams as LinearLayout.LayoutParams
        if (full) {
            lp.width = ViewGroup.LayoutParams.MATCH_PARENT
            lp.height = 0
            lp.weight = 1f
            lp.setMargins(0, 0, 0, 0)
            binding.playerCard.radius = 0f
            binding.playerCard.strokeWidth = 0
        } else {
            val sideMargin = (8 * dp).toInt()
            val usableWidth = (resources.displayMetrics.widthPixels - sideMargin * 2).coerceAtLeast(320)
            lp.width = ViewGroup.LayoutParams.MATCH_PARENT
            lp.height = (usableWidth * 9) / 16
            lp.weight = 0f
            lp.setMargins(sideMargin, sideMargin, sideMargin, 0)
            binding.playerCard.radius = 14f * dp
            binding.playerCard.strokeWidth = dp.toInt().coerceAtLeast(1)
        }
        binding.playerCard.layoutParams = lp
    }

    private fun renderChatState(st: Fc2ChatState) {
        chatAdapter.hostName = st.hostName
        binding.tvRoomChipText.text = "#${st.roomId}"
        when {
            st.connectedWs -> {
                setDotColor(binding.chatDot, R.color.live)
                binding.tvChatCount.text = st.userCount.toString()
                binding.tvChatStatusDetail.text = getString(R.string.chat_connected, st.roomId)
            }
            st.status == "waiting_online" -> {
                setDotColor(binding.chatDot, R.color.amber_ink)
                binding.tvChatCount.text = "0"
                binding.tvChatStatusDetail.text = getString(R.string.chat_waiting_online, st.roomId)
            }
            st.status == "error" -> {
                setDotColor(binding.chatDot, R.color.danger)
                binding.tvChatCount.text = "!"
                binding.tvChatStatusDetail.text = getString(R.string.chat_error, st.roomId)
            }
            else -> {
                setDotColor(binding.chatDot, R.color.text_muted)
                binding.tvChatCount.text = "·"
                binding.tvChatStatusDetail.text = getString(R.string.chat_connecting, st.roomId)
            }
        }
        if (st.roomInfo.isNotBlank()) {
            binding.tvRoomNotice.text = st.roomInfo
            binding.noticeWrap.visibility = View.VISIBLE
        } else {
            binding.noticeWrap.visibility = View.GONE
        }
    }

    private fun sendChatMessage() {
        val text = binding.etChatInput.text.toString().trim()
        if (text.isEmpty()) return
        val isAnon = prefs.chatAnonymous
        val nick = binding.etNick.text.toString().trim()
        prefs.chatNick = nick
        binding.btnSendChat.isEnabled = false
        lifecycleScope.launch {
            val res = chatClient.sendComment(
                comment = text,
                userName = if (isAnon) null else nick,
                anonymous = isAnon
            )
            binding.btnSendChat.isEnabled = true
            res.onSuccess {
                binding.etChatInput.setText("")
            }.onFailure { err ->
                val raw = err.message.orEmpty()
                val msg = when {
                    raw.contains("FC2_OFFLINE") || raw.contains("FC2_DISCONNECTED") -> getString(R.string.toast_send_offline)
                    raw.contains("FC2_SEND_TIMEOUT") -> getString(R.string.toast_send_timeout)
                    raw.contains("FC2_SEND_REJECTED:98") -> getString(R.string.toast_send_rate_limit)
                    else -> getString(R.string.toast_send_failed, raw)
                }
                Toast.makeText(this@MainActivity, msg, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun exportChat(format: String) {
        val st = chatClient.state.value
        val all = chatClient.getAllMessages()
        lifecycleScope.launch {
            val res = withContext(Dispatchers.IO) {
                chatLogStore.exportHistory(st.roomId, st.roomTitle, st.domain, all, format)
            }
            res.onSuccess { item ->
                Toast.makeText(this@MainActivity, getString(R.string.toast_log_saved, item.fileName), Toast.LENGTH_SHORT).show()
            }.onFailure { err ->
                val msg = if (err.message?.contains("CHAT_HISTORY_EMPTY") == true) {
                    getString(R.string.toast_log_empty)
                } else {
                    getString(R.string.toast_log_failed)
                }
                Toast.makeText(this@MainActivity, msg, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun setDotColor(view: View, colorRes: Int) {
        val color = ContextCompat.getColor(this, colorRes)
        val bg = view.background?.mutate()
        if (bg is GradientDrawable) {
            bg.setColor(color)
        } else {
            view.setBackgroundColor(color)
        }
    }

    private fun requestNotificationPermissionIfNeeded() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }

    private fun ensureNotifPermissionAndStartMonitor() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            LiveMonitorService.start(this)
        }
    }

    override fun onStart() {
        super.onStart()
        mainHandler.post(hudRunnable)
    }

    override fun onStop() {
        mainHandler.removeCallbacks(hudRunnable)
        super.onStop()
    }

    override fun onDestroy() {
        mainHandler.removeCallbacks(hudRunnable)
        mainHandler.removeCallbacks(retryRunnable)
        player?.release()
        player = null
        chatClient.shutdown()
        super.onDestroy()
    }
}
