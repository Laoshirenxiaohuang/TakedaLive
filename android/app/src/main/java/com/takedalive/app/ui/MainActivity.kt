package com.takedalive.app.ui

import android.Manifest
import android.app.PictureInPictureParams
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Rect
import android.graphics.drawable.GradientDrawable
import android.media.AudioManager
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.TextWatcher
import android.util.Rational
import android.view.GestureDetector
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.TextureView
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import android.widget.PopupMenu
import android.widget.TextView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.OptIn
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.content.ContextCompat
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
import androidx.media3.exoplayer.upstream.DefaultBandwidthMeter
import androidx.media3.exoplayer.upstream.DefaultLoadErrorHandlingPolicy
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.takedalive.app.BuildConfig
import com.takedalive.app.R
import com.takedalive.app.data.AppPrefs
import com.takedalive.app.data.ChannelBookmark
import com.takedalive.app.databinding.ActivityMainBinding
import com.takedalive.app.net.AppUpdater
import com.takedalive.app.net.ChatMessage
import com.takedalive.app.net.ChatTranslator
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
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.util.Locale
import kotlin.math.abs

class MainActivity : AppCompatActivity(), SettingsHost, VaultHost {

    private lateinit var binding: ActivityMainBinding
    private lateinit var prefs: AppPrefs
    private lateinit var chatLogStore: ChatLogStore
    private lateinit var chatClient: Fc2ChatClient
    private lateinit var chatAdapter: ChatAdapter

    override val appPrefs: AppPrefs
        get() = prefs

    override val chatLogs: ChatLogStore
        get() = chatLogStore

    override fun attachBaseContext(newBase: Context) {
        val lang = AppPrefs(newBase).uiLang
        val locale = if (lang == "en") Locale.ENGLISH else Locale.SIMPLIFIED_CHINESE
        Locale.setDefault(locale)
        val cfg = Configuration(newBase.resources.configuration)
        cfg.setLocale(locale)
        super.attachBaseContext(newBase.createConfigurationContext(cfg))
    }

    private var player: ExoPlayer? = null
    private var bandwidthMeter: DefaultBandwidthMeter? = null
    private var currentStreamUrl: String? = null
    private var currentPicarto: PicartoStatus? = null
    private var chatAutoScroll = true
    private var isFullscreen = false
    private var updateBannerDismissed = false
    private var noticeExpanded = false
    private var playerRetryCount = 0
    private var bufferingStallCount = 0
    private val bufferingWatchdogRunnable = Runnable {
        val exo = player ?: return@Runnable
        val p = currentPicarto ?: return@Runnable
        if (!(p.online || p.streaming) || !exo.playWhenReady) return@Runnable
        if (exo.playbackState != Player.STATE_BUFFERING) return@Runnable
        bufferingStallCount += 1
        if (bufferingStallCount == 1) {
            if (exo.isCurrentMediaItemLive) exo.seekToDefaultPosition()
            exo.prepare()
            exo.playWhenReady = true
        } else if (bufferingStallCount >= 3 && prefs.playbackMode == "hls" && !p.mp4Url.isNullOrBlank()) {
            bufferingStallCount = 0
            prefs.playbackMode = "mp4"
            renderModeSegmented()
            Toast.makeText(this@MainActivity, R.string.toast_fallback_mp4, Toast.LENGTH_SHORT).show()
            currentStreamUrl = null
            playCurrentStream(p)
        } else {
            currentStreamUrl = null
            playCurrentStream(p)
        }
    }
    private var chatHistorySeeded = false
    private var hostOnlyFilter = false
    private var allChatMessages: List<ChatMessage> = emptyList()
    private var canvasFlipH = false
    private var canvasRotateDeg = 0
    private var canvasScale = 1f
    private var canvasTransX = 0f
    private var canvasTransY = 0f
    private var isPlayerLocked = false
    private var isLandscapeUi = false
    private var landscapeChatOpen = false
    private var chatSearchQuery = ""
    private var unreadChatCount = 0
    private var latestHostMsg: ChatMessage? = null
    private var dismissedHostMsgId: String? = null
    private var pausedByBackground = false
    private var isInPipUi = false
    private var hudAnimGen = 0
    private fun isPipActive(): Boolean = isInPictureInPictureMode || isInPipUi
    private val unlockOrientationRunnable = Runnable {
        if (!isLandscapeUi && !isFullscreen) {
            requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        }
    }

    private fun isLiveNow(): Boolean =
        currentPicarto?.let { it.online || it.streaming } == true &&
            binding.offlineOverlay.visibility != View.VISIBLE

    private val hudAutoHideRunnable = Runnable {
        if (PlayerHudPolicy.shouldAutoHideHud(isLandscapeUi || isFullscreen, isPipActive(), isLiveNow())) {
            hidePlayerHud(animate = true)
        }
    }
    private var fgPollJob: Job? = null
    private var connectivityManager: ConnectivityManager? = null
    private var initialNetworkSeen = false
    private val networkCallback = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: Network) {
            if (!initialNetworkSeen) {
                initialNetworkSeen = true
                return
            }
            mainHandler.post {
                if (isDestroyed) return@post
                if (chatClient.state.value.status != "connected") {
                    chatClient.reconnect()
                }
                playerRetryCount = 0
                refreshPicartoNow()
            }
        }
    }
    private val osdHideRunnable = Runnable {
        binding.tvGestureOsd.animate().alpha(0f).setDuration(180).withEndAction {
            binding.tvGestureOsd.visibility = View.GONE
            binding.tvGestureOsd.alpha = 1f
        }.start()
    }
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
        super.onCreate(savedInstanceState)

        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        val isLight = prefs.themeMode != "dark"
        WindowCompat.getInsetsController(window, binding.root).apply {
            isAppearanceLightStatusBars = isLight
            isAppearanceLightNavigationBars = isLight
        }

        AppUpdater.cleanupOldApks(this)
        chatAdapter = ChatAdapter(
            onRowClick = { msg, anchor -> showChatRowMenu(msg, anchor) },
            onTranslationClick = { msg ->
                val st = chatAdapter.getTranslationState(msg.id)
                if (st is MsgTranslation.Done) {
                    copyToClipboard(st.text)
                }
            }
        )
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
        setupPlayerGestures()
        setupUi()
        observeFlows()
        registerNetworkCallback()
        updateLayoutForOrientation(resources.configuration.orientation)

        chatClient.start()
        if (prefs.backgroundMonitor) {
            ensureNotifPermissionAndStartMonitor()
        }
        refreshPicartoNow()

        if (prefs.autoCheckUpdate) {
            lifecycleScope.launch {
                delay(3000L)
                AppUpdater.checkNow(
                    BuildConfig.VERSION_NAME,
                    BuildConfig.VERSION_CODE
                )
            }
        }
    }

    @OptIn(UnstableApi::class)
    private fun setupPlayer() {
        player?.release()
        val weakNet = prefs.weakNetworkMode
        // Tuned for Picarto MistServer's 14s live HLS window (7 segments x 2.0s)
        val loadControl = if (weakNet) {
            DefaultLoadControl.Builder()
                .setBufferDurationsMs(7_000, 20_000, 1_800, 3_000)
                .setPrioritizeTimeOverSizeThresholds(true)
                .build()
        } else {
            DefaultLoadControl.Builder()
                .setBufferDurationsMs(4_000, 14_000, 1_200, 2_000)
                .build()
        }
        val liveSpeed = DefaultLivePlaybackSpeedControl.Builder()
            .setFallbackMinPlaybackSpeed(0.96f)
            .setFallbackMaxPlaybackSpeed(1.08f)
            .build()
        val bm = DefaultBandwidthMeter.Builder(this).build()
        bandwidthMeter = bm
        val dataSourceFactory = OkHttpDataSource.Factory(HttpClients.media)
            .setTransferListener(bm)
        val exo = ExoPlayer.Builder(this)
            .setBandwidthMeter(bm)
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
                    if (!isPlayerLocked) {
                        binding.tvHudRes.visibility = View.VISIBLE
                    }
                }
            }

            override fun onPlaybackStateChanged(playbackState: Int) {
                mainHandler.removeCallbacks(bufferingWatchdogRunnable)
                when (playbackState) {
                    Player.STATE_READY -> {
                        playerRetryCount = 0
                        bufferingStallCount = 0
                    }
                    Player.STATE_BUFFERING -> {
                        if (exo.playWhenReady) {
                            mainHandler.postDelayed(bufferingWatchdogRunnable, 10_000L)
                        }
                    }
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
        binding.playerView.controllerShowTimeoutMs = 3000
        binding.playerView.controllerAutoShow = false
        binding.playerView.controllerHideOnTouch = true
        binding.playerView.setControllerVisibilityListener(
            androidx.media3.ui.PlayerView.ControllerVisibilityListener { visibility ->
                val desired = PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                    controllerVisible = visibility == View.VISIBLE,
                    isLive = isLiveNow(),
                    inPip = isPipActive(),
                    isFullscreenOrLandscape = isLandscapeUi || isFullscreen,
                    isLocked = isPlayerLocked
                )
                when (desired) {
                    true -> showPlayerHud(autoHideMs = 3000L)
                    false -> hidePlayerHud(animate = !isPipActive())
                    null -> {}
                }
            }
        )
        binding.playerView.player = exo
        player = exo
    }

    private fun setupUi() {
        renderModeSegmented()
        renderWeakNetChip()
        renderHostOnlyBtn()
        renderHostSoundBtn()
        renderDanmakuHudBtn()
        renderLockHudBtn()
        renderAnonChip()

        binding.etRoomId.setText(prefs.fc2RoomId)
        binding.tvRoomChipText.text = "#${prefs.fc2RoomId}"
        binding.swAutoSaveDrawer.isChecked = prefs.autoSaveChat
        binding.etNick.setText(prefs.chatNick)
        binding.etNick.visibility = if (prefs.chatAnonymous) View.GONE else View.VISIBLE

        binding.etChatInput.setOnFocusChangeListener { _, hasFocus ->
            binding.composerCard.isActivated = hasFocus
        }

        // Top bar quick actions (theme & language live in Settings)
        binding.btnBookmarksQuick.setOnClickListener { showBookmarksPopup(it) }
        binding.btnVault.setOnClickListener {
            VaultBottomSheet().show(supportFragmentManager, "vault")
        }
        binding.btnSettings.setOnClickListener {
            SettingsBottomSheet().show(supportFragmentManager, "settings")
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
        binding.btnCanvasTools.setOnClickListener { showCanvasToolsMenu(it) }
        binding.btnHudChat.setOnClickListener {
            landscapeChatOpen = !landscapeChatOpen
            updateLandscapeChatVisibility()
            refreshFullscreenHudTimer()
        }
        binding.btnHudCanvas.setOnClickListener {
            showCanvasToolsMenu(it)
            refreshFullscreenHudTimer()
        }
        renderCanvasToolsLabel()

        // Quick Japanese cheer phrases
        val phrases = listOf("こんばんは", "お疲れ様です", "素敵です！", "かわいい！", "8888", "初見です")
        val dp = resources.displayMetrics.density
        binding.llQuickPhrases.removeAllViews()
        phrases.forEach { phrase ->
            val chip = TextView(this).apply {
                text = phrase
                textSize = 11.5f
                setBackgroundResource(R.drawable.bg_pill_neutral)
                setTextColor(ContextCompat.getColor(this@MainActivity, R.color.text_primary))
                setPadding((10 * dp).toInt(), (4 * dp).toInt(), (10 * dp).toInt(), (4 * dp).toInt())
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT
                ).apply { marginEnd = (6 * dp).toInt() }
                setOnClickListener {
                    val cur = binding.etChatInput.text.toString().trim()
                    val next = if (cur.isEmpty()) phrase else "$cur $phrase"
                    binding.etChatInput.setText(next)
                    binding.etChatInput.setSelection(next.length)
                }
            }
            binding.llQuickPhrases.addView(chip)
        }
        binding.btnQuickPhrases.setOnClickListener {
            val open = binding.quickPhrasesBar.visibility != View.VISIBLE
            binding.quickPhrasesBar.visibility = if (open) View.VISIBLE else View.GONE
            binding.btnQuickPhrases.alpha = if (open) 1f else 0.75f
        }
        binding.btnTranslateToJa.setOnClickListener { translateComposerToJa() }

        // HUD controls
        binding.btnHudLiveSync.setOnClickListener {
            syncToLiveEdge()
            refreshFullscreenHudTimer()
        }
        binding.btnHudShot.setOnClickListener {
            takeSnapshot()
            refreshFullscreenHudTimer()
        }
        binding.btnHudDanmaku.setOnClickListener {
            val next = !prefs.landscapeDanmaku
            prefs.landscapeDanmaku = next
            renderDanmakuHudBtn()
            if (!next) {
                binding.danmakuOverlay.removeAllViews()
                binding.danmakuOverlay.visibility = View.GONE
            } else if (isLandscapeUi && !isPipActive()) {
                binding.danmakuOverlay.visibility = View.VISIBLE
            }
            Toast.makeText(this, if (next) R.string.danmaku_on else R.string.danmaku_off, Toast.LENGTH_SHORT).show()
            refreshFullscreenHudTimer()
        }
        binding.btnHudLock.setOnClickListener {
            isPlayerLocked = !isPlayerLocked
            renderLockHudBtn()
            binding.playerView.useController = !isPlayerLocked
            if (isPlayerLocked) {
                binding.playerView.hideController()
                showPlayerHud(autoHideMs = 1800L)
            } else {
                binding.playerView.showController()
                showPlayerHud(autoHideMs = 3000L)
            }
            showGestureOsd(getString(if (isPlayerLocked) R.string.player_locked else R.string.player_unlocked))
        }
        binding.btnHudPip.setOnClickListener { enterPipMode() }
        binding.btnHudFullscreen.setOnClickListener { toggleFullscreen() }
        binding.btnOfflineExitFs.setOnClickListener { exitFullscreen() }

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (landscapeChatOpen) {
                    landscapeChatOpen = false
                    updateLandscapeChatVisibility()
                } else if (isLandscapeUi || isFullscreen) {
                    exitFullscreen()
                } else {
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                    isEnabled = true
                }
            }
        })

        // Chat
        val lm = LinearLayoutManager(this).apply { stackFromEnd = true }
        binding.rvChat.layoutManager = lm
        binding.rvChat.adapter = chatAdapter
        binding.rvChat.addOnScrollListener(object : RecyclerView.OnScrollListener() {
            override fun onScrolled(rv: RecyclerView, dx: Int, dy: Int) {
                val atBottom = !rv.canScrollVertically(1)
                chatAutoScroll = atBottom
                if (atBottom) unreadChatCount = 0
                updateJumpLabel()
                binding.btnJumpLatest.visibility = if (atBottom) View.GONE else View.VISIBLE
            }
        })
        binding.btnJumpLatest.setOnClickListener {
            val count = chatAdapter.itemCount
            if (count > 0) binding.rvChat.scrollToPosition(count - 1)
            chatAutoScroll = true
            unreadChatCount = 0
            updateJumpLabel()
            binding.btnJumpLatest.visibility = View.GONE
        }
        binding.btnChatSearch.setOnClickListener {
            val open = binding.chatSearchBar.visibility != View.VISIBLE
            binding.chatSearchBar.visibility = if (open) View.VISIBLE else View.GONE
            if (open) binding.etChatSearch.requestFocus()
            else {
                binding.etChatSearch.setText("")
                chatSearchQuery = ""
                applyChatFilterAndSubmit()
            }
        }
        binding.btnClearChatSearch.setOnClickListener {
            binding.etChatSearch.setText("")
            chatSearchQuery = ""
            binding.chatSearchBar.visibility = View.GONE
            applyChatFilterAndSubmit()
        }
        binding.etChatSearch.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {
                chatSearchQuery = s?.toString().orEmpty().trim().lowercase(Locale.getDefault())
                applyChatFilterAndSubmit()
            }
            override fun afterTextChanged(s: Editable?) {}
        })
        binding.btnDismissHostSticky.setOnClickListener {
            dismissedHostMsgId = latestHostMsg?.id
            renderHostSticky()
        }
        binding.hostStickyBar.setOnClickListener {
            val targetId = latestHostMsg?.id ?: return@setOnClickListener
            val idx = chatAdapter.currentList.indexOfFirst { it.id == targetId }
            if (idx >= 0) binding.rvChat.smoothScrollToPosition(idx)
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
        binding.btnHostOnly.setOnClickListener {
            hostOnlyFilter = !hostOnlyFilter
            renderHostOnlyBtn()
            applyChatFilterAndSubmit()
            Toast.makeText(
                this,
                if (hostOnlyFilter) R.string.chat_host_only_on else R.string.chat_host_only_off,
                Toast.LENGTH_SHORT
            ).show()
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

    private fun renderHostOnlyBtn() {
        binding.btnHostOnly.isSelected = hostOnlyFilter
        binding.btnHostOnly.setColorFilter(
            ContextCompat.getColor(this, if (hostOnlyFilter) R.color.accent_ink else R.color.text_secondary)
        )
    }

    private fun renderDanmakuHudBtn() {
        val on = prefs.landscapeDanmaku
        binding.btnHudDanmaku.alpha = if (on) 1.0f else 0.45f
    }

    private fun renderLockHudBtn() {
        binding.btnHudLock.setImageResource(if (isPlayerLocked) R.drawable.ic_lock else R.drawable.ic_unlock)
        val otherVis = if (isPlayerLocked) View.GONE else View.VISIBLE
        if (isPlayerLocked) {
            binding.tvHudRes.visibility = View.GONE
            binding.tvHudBuf.visibility = View.GONE
            binding.btnHudLiveSync.visibility = View.GONE
            binding.btnHudShot.visibility = View.GONE
            binding.btnHudDanmaku.visibility = View.GONE
            binding.btnHudChat.visibility = View.GONE
            binding.btnHudCanvas.visibility = View.GONE
            binding.btnHudPip.visibility = View.GONE
            binding.btnHudFullscreen.visibility = View.GONE
        } else {
            val hasRes = binding.tvHudRes.text.isNotBlank()
            binding.tvHudRes.visibility = if (hasRes) View.VISIBLE else View.GONE
            binding.tvHudBuf.visibility = otherVis
            binding.btnHudLiveSync.visibility = otherVis
            binding.btnHudShot.visibility = otherVis
            binding.btnHudDanmaku.visibility = if (isLandscapeUi) View.VISIBLE else View.GONE
            binding.btnHudChat.visibility = if (isLandscapeUi) View.VISIBLE else View.GONE
            binding.btnHudCanvas.visibility = if (isLandscapeUi) View.VISIBLE else View.GONE
            binding.btnHudPip.visibility = otherVis
            binding.btnHudFullscreen.visibility = otherVis
        }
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
            binding.composerSpacer.visibility = View.VISIBLE
        } else {
            binding.btnAnonChip.setBackgroundResource(R.drawable.bg_input_sm)
            binding.ivAnonIcon.setColorFilter(ContextCompat.getColor(this, R.color.text_secondary))
            binding.tvAnonLabel.setTextColor(ContextCompat.getColor(this, R.color.text_secondary))
            binding.etNick.visibility = View.VISIBLE
            binding.composerSpacer.visibility = View.GONE
        }
    }

    // SettingsHost callbacks (survive recreate/rotation safely)
    override fun onChannelChanged(channel: String) {
        prefs.picartoChannel = channel
        PicartoApi.clearEdgeCache()
        currentStreamUrl = null
        stopPlayback()
        refreshPicartoNow()
        if (prefs.backgroundMonitor) LiveMonitorService.checkNow(this)
    }

    override fun onEdgeChanged(edge: String) {
        prefs.preferredEdge = edge
        PicartoApi.clearEdgeCache()
        currentStreamUrl = null
        stopPlayback()
        refreshPicartoNow()
    }

    override fun onRoomChanged(room: String) {
        prefs.fc2RoomId = room
        binding.etRoomId.setText(room)
        binding.tvRoomChipText.text = "#$room"
        chatClient.switchRoom(prefs.fc2Domain, room)
    }

    override fun onAutoSaveChanged(enabled: Boolean) {
        prefs.autoSaveChat = enabled
        binding.swAutoSaveDrawer.isChecked = enabled
    }

    override fun onHostSoundChanged(enabled: Boolean) {
        prefs.hostMsgSound = enabled
        renderHostSoundBtn()
    }

    override fun onTestHostSound() {
        HostChimePlayer.play(force = true)
    }

    override fun onWeakNetChanged(enabled: Boolean) {
        prefs.weakNetworkMode = enabled
        renderWeakNetChip()
        currentStreamUrl = null
        setupPlayer()
        currentPicarto?.let { if (it.online || it.streaming) playCurrentStream(it) }
    }

    override fun onMonitorChanged(enabled: Boolean) {
        prefs.backgroundMonitor = enabled
        if (enabled) {
            fgPollJob?.cancel()
            fgPollJob = null
            ensureNotifPermissionAndStartMonitor()
        } else {
            LiveMonitorService.stop(this)
            startForegroundPollIfNeeded()
        }
    }

    override fun onNotifyChanged(enabled: Boolean) {
        prefs.notifyOnLive = enabled
        if (enabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            requestNotificationPermissionIfNeeded()
        }
    }

    override fun onLandscapeDanmakuChanged(enabled: Boolean) {
        prefs.landscapeDanmaku = enabled
        renderDanmakuHudBtn()
        if (!enabled) {
            binding.danmakuOverlay.removeAllViews()
            binding.danmakuOverlay.visibility = View.GONE
        } else if (isLandscapeUi && !isPipActive()) {
            binding.danmakuOverlay.visibility = View.VISIBLE
        }
    }

    override fun onBackgroundAudioChanged(enabled: Boolean) {
        prefs.backgroundAudio = enabled
    }

    override fun onMonitorIntervalChanged(sec: Int) {
        prefs.monitorIntervalSec = sec
        if (prefs.backgroundMonitor) {
            LiveMonitorService.stop(this)
            LiveMonitorService.start(this)
        }
    }

    override fun onTestAlert() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestNotificationPermissionIfNeeded()
        } else {
            LiveMonitorService.postTestAlert(this, prefs)
        }
    }

    override fun onThemeChanged(mode: String) {
        prefs.themeMode = mode
        AppCompatDelegate.setDefaultNightMode(
            if (mode == "dark") AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO
        )
    }

    override fun onLangChanged(lang: String) {
        if (prefs.uiLang == lang) return
        prefs.uiLang = lang
        recreate()
    }

    override fun onCheckUpdate() {
        triggerUpdateCheck()
    }

    override fun onDownloadOrInstallUpdate() {
        handleUpdatePrimaryAction()
    }

    override fun onCancelUpdate() {
        AppUpdater.cancelDownload()
        Toast.makeText(this, R.string.update_toast_cancelled, Toast.LENGTH_SHORT).show()
    }

    override fun onAutoTranslateHostChanged(enabled: Boolean) {
        prefs.autoTranslateHost = enabled
    }

    override fun onBookmarkSelected(bookmark: ChannelBookmark) {
        onChannelChanged(bookmark.picartoChannel)
        if (bookmark.fc2RoomId.isNotBlank()) onRoomChanged(bookmark.fc2RoomId)
        Toast.makeText(
            this,
            getString(R.string.bm_switched, bookmark.picartoChannel, bookmark.fc2RoomId.ifBlank { "-" }),
            Toast.LENGTH_SHORT
        ).show()
    }

    private fun copyToClipboard(text: String) {
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cm.setPrimaryClip(ClipData.newPlainText("TakedaLive", text))
        Toast.makeText(this, R.string.toast_copied, Toast.LENGTH_SHORT).show()
    }

    private fun showChatRowMenu(msg: ChatMessage, anchor: View) {
        val popup = PopupMenu(this, anchor)
        val st = chatAdapter.getTranslationState(msg.id)
        popup.menu.add(0, 1, 0, getString(if (st is MsgTranslation.Done) R.string.chat_hide_tr else R.string.chat_translate))
        popup.menu.add(0, 2, 1, getString(R.string.chat_copy_orig))
        if (st is MsgTranslation.Done) {
            popup.menu.add(0, 3, 2, getString(R.string.chat_copy_tr))
        }
        popup.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                1 -> translateChatMessage(msg)
                2 -> copyToClipboard(msg.text)
                3 -> if (st is MsgTranslation.Done) copyToClipboard(st.text)
            }
            true
        }
        popup.show()
    }

    private fun showCanvasToolsMenu(anchor: View) {
        val popup = PopupMenu(this, anchor)
        val flipTitle = getString(R.string.canvas_flip) + if (canvasFlipH) " ✓" else ""
        val rotTitle = getString(R.string.canvas_rotate) + if (canvasRotateDeg != 0) " (${canvasRotateDeg}°)" else ""
        popup.menu.add(0, 1, 0, flipTitle)
        popup.menu.add(0, 2, 1, rotTitle)
        popup.menu.add(0, 3, 2, getString(R.string.canvas_reset))
        popup.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                1 -> { canvasFlipH = !canvasFlipH; applyCanvasTransform() }
                2 -> { canvasRotateDeg = (canvasRotateDeg + 90) % 360; applyCanvasTransform() }
                3 -> resetCanvasTransform()
            }
            true
        }
        popup.show()
    }

    private fun showBookmarksPopup(anchor: View) {
        val popup = PopupMenu(this, anchor)
        val list = prefs.bookmarks
        list.forEachIndexed { idx, bm ->
            val sub = if (bm.fc2RoomId.isNotBlank()) "${bm.name} (#${bm.fc2RoomId})" else bm.name
            popup.menu.add(0, idx + 1, idx, sub)
        }
        popup.menu.add(0, 1000, list.size, "+ ${getString(R.string.bm_save_current)}")
        popup.setOnMenuItemClickListener { item ->
            if (item.itemId == 1000) {
                val ch = prefs.picartoChannel
                val r = prefs.fc2RoomId
                val next = prefs.bookmarks.toMutableList()
                next.removeAll { it.picartoChannel.equals(ch, ignoreCase = true) && it.fc2RoomId == r }
                next.add(0, ChannelBookmark(ch, ch, r))
                prefs.bookmarks = next
                Toast.makeText(this, getString(R.string.bm_saved, ch), Toast.LENGTH_SHORT).show()
            } else {
                val bm = list.getOrNull(item.itemId - 1) ?: return@setOnMenuItemClickListener false
                onBookmarkSelected(bm)
            }
            true
        }
        popup.show()
    }

    private fun updateJumpLabel() {
        binding.tvJumpLatest.text = if (unreadChatCount > 0) {
            getString(R.string.chat_jump_unread, unreadChatCount)
        } else {
            getString(R.string.chat_jump_latest)
        }
    }

    private fun renderHostSticky() {
        val m = latestHostMsg
        if (m == null || m.id == dismissedHostMsgId) {
            binding.hostStickyBar.visibility = View.GONE
            return
        }
        binding.hostStickyBar.visibility = View.VISIBLE
        binding.tvHostStickyText.text = "[${getString(R.string.chat_host_badge)}] ${m.text}"
        val tr = (chatAdapter.getTranslationState(m.id) as? MsgTranslation.Done)?.text
        if (!tr.isNullOrBlank()) {
            binding.tvHostStickyTr.text = tr
            binding.tvHostStickyTr.visibility = View.VISIBLE
        } else {
            binding.tvHostStickyTr.visibility = View.GONE
        }
    }

    private fun canAutoTranslate(): Boolean {
        if (prefs.translateEngine != ChatTranslator.ENGINE_AI) return true
        if (prefs.translateApiKey.isNotBlank()) return true
        return ChatTranslator.isLocalEndpoint(prefs.translateApiUrl)
    }

    private fun translateComposerToJa() {
        val raw = binding.etChatInput.text.toString().trim()
        if (raw.isEmpty()) {
            Toast.makeText(this, R.string.chat_to_ja_empty, Toast.LENGTH_SHORT).show()
            return
        }
        binding.btnTranslateToJa.isEnabled = false
        lifecycleScope.launch {
            val res = ChatTranslator.translate(
                prefs.translateEngine,
                prefs.translateApiFormat,
                prefs.translateApiUrl,
                prefs.translateModel,
                prefs.translateApiKey,
                raw,
                "ja"
            )
            binding.btnTranslateToJa.isEnabled = true
            res.onSuccess { ja ->
                binding.etChatInput.setText(ja)
                binding.etChatInput.setSelection(ja.length)
                Toast.makeText(this@MainActivity, R.string.chat_to_ja_done, Toast.LENGTH_SHORT).show()
            }.onFailure { err ->
                val rawErr = err.message.orEmpty()
                val text = when {
                    rawErr.contains("TRANSLATE_API_KEY_EMPTY") -> getString(R.string.chat_tr_no_key)
                    rawErr.contains("TRANSLATE_RATE_LIMIT") -> getString(R.string.chat_tr_rate_limit)
                    rawErr.contains("TRANSLATE_AUTH_FAILED") -> getString(R.string.chat_tr_auth)
                    rawErr.contains("TRANSLATE_ENDPOINT_NOT_FOUND") -> getString(R.string.chat_tr_not_found)
                    rawErr.contains("TRANSLATE_INVALID_URL") -> getString(R.string.chat_tr_bad_url)
                    rawErr.contains("TRANSLATE_MT_FAILED") -> getString(R.string.chat_tr_mt_failed)
                    else -> getString(R.string.chat_tr_failed, rawErr)
                }
                Toast.makeText(this@MainActivity, text, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun hidePlayerHud(animate: Boolean) {
        mainHandler.removeCallbacks(hudAutoHideRunnable)
        val gen = ++hudAnimGen
        binding.playerHud.animate().cancel()
        if (!animate || binding.playerHud.visibility != View.VISIBLE) {
            binding.playerHud.visibility = View.GONE
            binding.playerHud.alpha = 1f
            return
        }
        binding.playerHud.animate().alpha(0f).setDuration(200).withEndAction {
            if (hudAnimGen == gen) {
                binding.playerHud.visibility = View.GONE
                binding.playerHud.alpha = 1f
            }
        }.start()
    }

    private fun showPlayerHud(autoHideMs: Long?) {
        if (isPipActive() || !isLiveNow()) {
            hidePlayerHud(animate = false)
            return
        }
        mainHandler.removeCallbacks(hudAutoHideRunnable)
        hudAnimGen++
        binding.playerHud.animate().cancel()
        binding.playerHud.alpha = 1f
        binding.playerHud.visibility = View.VISIBLE
        if (autoHideMs != null && PlayerHudPolicy.shouldAutoHideHud(isLandscapeUi || isFullscreen, isPipActive(), isLiveNow())) {
            mainHandler.postDelayed(hudAutoHideRunnable, autoHideMs)
        }
    }

    private fun refreshFullscreenHudTimer() {
        if ((isLandscapeUi || isFullscreen) && !isPipActive() && isLiveNow()) {
            if (!isPlayerLocked) {
                binding.playerView.showController()
            }
            showPlayerHud(autoHideMs = 3000L)
        }
    }

    private fun localizeUpdateErr(raw: String): String {
        val lower = raw.lowercase(Locale.US)
        return when {
            raw.contains("UPDATE_RATE_LIMIT") || raw.contains("HTTP_403") || raw.contains("HTTP_429") ->
                getString(R.string.update_err_rate_limit)
            lower.contains("timeout") || lower.contains("timed out") || lower.contains("connect") ||
                lower.contains("unknownhost") || lower.contains("socket") || lower.contains("ssl") ->
                getString(R.string.update_err_network)
            raw.contains("UPDATE_NO_ASSET") -> getString(R.string.update_err_no_asset)
            raw.contains("UPDATE_SHA256_MISMATCH") -> getString(R.string.update_err_sha256)
            raw.contains("UPDATE_INVALID_APK") -> getString(R.string.update_err_invalid_apk)
            else -> raw
        }
    }

    private fun triggerUpdateCheck() {
        updateBannerDismissed = false
        lifecycleScope.launch {
            val st = AppUpdater.checkNow(BuildConfig.VERSION_NAME, BuildConfig.VERSION_CODE)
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
                "error" -> Toast.makeText(this@MainActivity, localizeUpdateErr(st.message), Toast.LENGTH_SHORT).show()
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
                    Toast.makeText(this@MainActivity, localizeUpdateErr(done.message), Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    private fun renderUpdateBanner(u: UpdateUiState) {
        val hasAlert = u.status == "available" || u.status == "downloading" || u.status == "ready_to_install"
        binding.updateDot.visibility = if (hasAlert) View.VISIBLE else View.GONE
        if (hasAlert) setDotColor(binding.updateDot, if (u.status == "ready_to_install") R.color.live else R.color.accent)

        val show = PlayerHudPolicy.shouldShowUpdateBanner(
            hasAlert = hasAlert,
            dismissed = updateBannerDismissed,
            isFullscreenOrLandscape = isFullscreen || isLandscapeUi,
            inPip = isPipActive()
        )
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
                allChatMessages = list
                if (!chatHistorySeeded) {
                    if (list.isNotEmpty()) {
                        list.forEach { seenChatIds.add(it.id) }
                        chatHistorySeeded = true
                    }
                } else {
                    var shouldChime = false
                    var newVisibleCount = 0
                    for (m in list) {
                        if (seenChatIds.add(m.id)) {
                            val isHost = Fc2ChatClient.isHostMessage(m, hostName)
                            if (isHost) {
                                latestHostMsg = m
                                renderHostSticky()
                                if (prefs.hostMsgSound) shouldChime = true
                                if (prefs.autoTranslateHost && canAutoTranslate()) {
                                    translateChatMessage(m)
                                }
                            }
                            if (!m.isSystem) {
                                maybeShowDanmaku(m, isHost)
                                newVisibleCount++
                            }
                        }
                    }
                    if (!chatAutoScroll && newVisibleCount > 0) {
                        unreadChatCount += newVisibleCount
                        updateJumpLabel()
                    }
                    if (shouldChime) HostChimePlayer.play(force = false)
                }
                applyChatFilterAndSubmit()
            }
        }
    }

    private fun applyChatFilterAndSubmit() {
        val hostName = chatClient.state.value.hostName
        val filtered = allChatMessages.filter { m ->
            if (hostOnlyFilter && !(Fc2ChatClient.isHostMessage(m, hostName) || m.sysCode == "admin_notice")) {
                return@filter false
            }
            if (chatSearchQuery.isNotEmpty()) {
                val hay = "${m.userName} ${m.text}".lowercase(Locale.getDefault())
                if (!hay.contains(chatSearchQuery)) return@filter false
            }
            true
        }
        val tail = if (filtered.size > 300) filtered.takeLast(300) else filtered
        chatAdapter.submitList(tail) {
            if (chatAutoScroll && tail.isNotEmpty()) {
                binding.rvChat.scrollToPosition(tail.size - 1)
            }
        }
    }

    private fun translateChatMessage(msg: ChatMessage) {
        val cur = chatAdapter.getTranslationState(msg.id)
        if (cur is MsgTranslation.Done) {
            chatAdapter.setTranslationState(msg.id, null)
            return
        }
        if (cur is MsgTranslation.Loading) return
        chatAdapter.setTranslationState(msg.id, MsgTranslation.Loading)
        val lang = prefs.uiLang
        val engine = prefs.translateEngine
        val apiFormat = prefs.translateApiFormat
        val apiUrl = prefs.translateApiUrl
        val model = prefs.translateModel
        val key = prefs.translateApiKey
        lifecycleScope.launch {
            val res = ChatTranslator.translate(engine, apiFormat, apiUrl, model, key, msg.text, lang)
            res.onSuccess { tr ->
                chatAdapter.setTranslationState(msg.id, MsgTranslation.Done(tr))
                if (latestHostMsg?.id == msg.id) renderHostSticky()
            }.onFailure { err ->
                val raw = err.message.orEmpty()
                val text = when {
                    raw.contains("TRANSLATE_API_KEY_EMPTY") -> getString(R.string.chat_tr_no_key)
                    raw.contains("TRANSLATE_RATE_LIMIT") -> getString(R.string.chat_tr_rate_limit)
                    raw.contains("TRANSLATE_AUTH_FAILED") -> getString(R.string.chat_tr_auth)
                    raw.contains("TRANSLATE_ENDPOINT_NOT_FOUND") -> getString(R.string.chat_tr_not_found)
                    raw.contains("TRANSLATE_INVALID_URL") -> getString(R.string.chat_tr_bad_url)
                    raw.contains("TRANSLATE_MT_FAILED") -> getString(R.string.chat_tr_mt_failed)
                    else -> getString(R.string.chat_tr_failed, raw)
                }
                chatAdapter.setTranslationState(msg.id, MsgTranslation.Error(text))
            }
        }
    }

    private fun maybeShowDanmaku(msg: ChatMessage, isHost: Boolean) {
        if (!isLandscapeUi || isPipActive() || !prefs.landscapeDanmaku) return
        val overlay = binding.danmakuOverlay
        overlay.visibility = View.VISIBLE
        val dp = resources.displayMetrics.density
        val tv = TextView(this).apply {
            val prefix = if (isHost) "[${getString(R.string.chat_host_badge)}] " else if (!msg.anonymous && msg.userName.isNotBlank()) "${msg.userName}: " else ""
            text = "$prefix${msg.text}"
            textSize = 12f
            setTextColor(if (isHost) Color.parseColor("#FEF08A") else Color.WHITE)
            maxLines = 2
            setBackgroundResource(R.drawable.bg_hud_pill)
            setPadding((10 * dp).toInt(), (4 * dp).toInt(), (10 * dp).toInt(), (4 * dp).toInt())
            alpha = 0f
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = (4 * dp).toInt() }
        }
        overlay.addView(tv)
        while (overlay.childCount > 3) {
            overlay.removeViewAt(0)
        }
        tv.animate().alpha(0.92f).setDuration(180).start()
        mainHandler.postDelayed({
            if (isDestroyed) return@postDelayed
            tv.animate().alpha(0f).setDuration(300).withEndAction {
                overlay.removeView(tv)
            }.start()
        }, 9000L)
    }

    private fun applyCanvasTransform() {
        val tv = findTextureView(binding.playerView)
        if (tv != null) {
            tv.scaleX = if (canvasFlipH) -canvasScale else canvasScale
            tv.scaleY = canvasScale
            tv.rotation = canvasRotateDeg.toFloat()
            tv.translationX = canvasTransX
            tv.translationY = canvasTransY
        }
        renderCanvasToolsLabel()
    }

    private fun renderCanvasToolsLabel() {
        val transformed = canvasFlipH || canvasRotateDeg != 0 || canvasScale > 1.02f
        if (transformed) {
            val parts = mutableListOf(String.format(Locale.US, "%.1fx", canvasScale))
            if (canvasRotateDeg != 0) parts.add("${canvasRotateDeg}°")
            if (canvasFlipH) parts.add("H")
            binding.tvCanvasToolsLabel.text = parts.joinToString("·")
            binding.btnCanvasTools.setBackgroundResource(R.drawable.bg_pill_accent)
            binding.tvCanvasToolsLabel.setTextColor(ContextCompat.getColor(this, R.color.accent_ink))
        } else {
            binding.tvCanvasToolsLabel.text = getString(R.string.canvas_tools)
            binding.btnCanvasTools.setBackgroundResource(R.drawable.bg_pill_neutral)
            binding.tvCanvasToolsLabel.setTextColor(ContextCompat.getColor(this, R.color.text_primary))
        }
    }

    private fun resetCanvasTransform() {
        canvasFlipH = false
        canvasRotateDeg = 0
        canvasScale = 1f
        canvasTransX = 0f
        canvasTransY = 0f
        applyCanvasTransform()
    }

    private fun showGestureOsd(label: String) {
        mainHandler.removeCallbacks(osdHideRunnable)
        binding.tvGestureOsd.text = label
        binding.tvGestureOsd.alpha = 1f
        binding.tvGestureOsd.visibility = View.VISIBLE
        mainHandler.postDelayed(osdHideRunnable, 900L)
    }

    private fun setupPlayerGestures() {
        val audioMgr = getSystemService(Context.AUDIO_SERVICE) as AudioManager
        val scaleDetector = ScaleGestureDetector(this, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
            override fun onScale(detector: ScaleGestureDetector): Boolean {
                if (isPlayerLocked) return false
                canvasScale = (canvasScale * detector.scaleFactor).coerceIn(1f, 4f)
                if (canvasScale <= 1.02f) {
                    canvasTransX = 0f
                    canvasTransY = 0f
                }
                applyCanvasTransform()
                showGestureOsd(String.format(Locale.US, "%.1fx", canvasScale))
                return true
            }
        })

        var dragMode = 0 // 0=none, 1=brightness, 2=volume, 3=pan
        var startY = 0f
        var startX = 0f
        var startVal = 0f
        var origPanX = 0f
        var origPanY = 0f
        val touchSlop = (12 * resources.displayMetrics.density)

        val gestureDetector = GestureDetector(this, object : GestureDetector.SimpleOnGestureListener() {
            override fun onDoubleTap(e: MotionEvent): Boolean {
                if (isPlayerLocked) return false
                val exo = player ?: return false
                exo.playWhenReady = !exo.playWhenReady
                binding.playerView.hideController()
                showGestureOsd(getString(if (exo.playWhenReady) R.string.osd_playing else R.string.osd_paused))
                return true
            }

            override fun onSingleTapConfirmed(e: MotionEvent): Boolean {
                if (isPlayerLocked) {
                    if (binding.playerHud.visibility == View.VISIBLE) {
                        hidePlayerHud(animate = true)
                    } else {
                        showPlayerHud(autoHideMs = 2500L)
                    }
                    return true
                }
                return false
            }
        })

        binding.playerView.setOnTouchListener { v, event ->
            if (binding.offlineOverlay.visibility == View.VISIBLE) return@setOnTouchListener false
            gestureDetector.onTouchEvent(event)
            if (isPlayerLocked) return@setOnTouchListener true
            scaleDetector.onTouchEvent(event)
            if (scaleDetector.isInProgress) {
                dragMode = 0
                return@setOnTouchListener true
            }

            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    startX = event.x
                    startY = event.y
                    dragMode = 0
                    origPanX = canvasTransX
                    origPanY = canvasTransY
                }
                MotionEvent.ACTION_MOVE -> {
                    if (event.pointerCount > 1) return@setOnTouchListener true
                    val dx = event.x - startX
                    val dy = event.y - startY
                    if (dragMode == 0 && (abs(dx) > touchSlop || abs(dy) > touchSlop)) {
                        if (canvasScale > 1.05f) {
                            dragMode = 3
                        } else if (abs(dy) > abs(dx) * 1.3f) {
                            if (startX < v.width / 2f) {
                                dragMode = 1
                                val curB = window.attributes.screenBrightness
                                startVal = if (curB < 0f) 0.5f else curB
                            } else {
                                dragMode = 2
                                startVal = audioMgr.getStreamVolume(AudioManager.STREAM_MUSIC).toFloat()
                            }
                        }
                    }
                    when (dragMode) {
                        1 -> {
                            val delta = -dy / v.height.coerceAtLeast(1)
                            val nextB = (startVal + delta).coerceIn(0.05f, 1.0f)
                            window.attributes = window.attributes.apply { screenBrightness = nextB }
                            showGestureOsd(getString(R.string.osd_brightness, (nextB * 100).toInt()))
                            return@setOnTouchListener true
                        }
                        2 -> {
                            val maxVol = audioMgr.getStreamMaxVolume(AudioManager.STREAM_MUSIC).coerceAtLeast(1)
                            val delta = (-dy / v.height.coerceAtLeast(1)) * maxVol
                            val nextVol = (startVal + delta).toInt().coerceIn(0, maxVol)
                            audioMgr.setStreamVolume(AudioManager.STREAM_MUSIC, nextVol, 0)
                            showGestureOsd(getString(R.string.osd_volume, (nextVol * 100) / maxVol))
                            return@setOnTouchListener true
                        }
                        3 -> {
                            val maxPan = (maxOf(v.width, v.height) * (canvasScale - 1f) * 0.55f)
                            canvasTransX = (origPanX + dx).coerceIn(-maxPan, maxPan)
                            canvasTransY = (origPanY + dy).coerceIn(-maxPan, maxPan)
                            applyCanvasTransform()
                            return@setOnTouchListener true
                        }
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    if (dragMode != 0) {
                        dragMode = 0
                        return@setOnTouchListener true
                    }
                }
            }
            false
        }
    }

    private fun registerNetworkCallback() {
        runCatching {
            val cm = getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
            connectivityManager = cm
            val req = NetworkRequest.Builder()
                .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                .build()
            cm.registerNetworkCallback(req, networkCallback)
        }
    }

    private fun startForegroundPollIfNeeded() {
        if (prefs.backgroundMonitor || fgPollJob?.isActive == true) return
        fgPollJob = lifecycleScope.launch {
            while (isActive && !prefs.backgroundMonitor) {
                delay(15_000L)
                val status = runCatching { PicartoApi.fetchStatus(prefs.picartoChannel, prefs.preferredEdge) }.getOrNull()
                if (status != null) {
                    LiveMonitorRepository.update(status)
                    renderPicarto(status)
                }
            }
        }
    }

    private fun refreshPicartoNow() {
        lifecycleScope.launch {
            val status = runCatching { PicartoApi.fetchStatus(prefs.picartoChannel, prefs.preferredEdge) }.getOrNull()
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
        p.edgeOrigin?.let {
            val parts = mutableListOf<String>()
            p.edgeLatencyMs?.let { ms -> parts.add("${ms}ms") }
            p.edgeSpeedKbps?.let { sp -> parts.add("${sp} KB/s") }
            val edgeLabel = if (parts.isNotEmpty()) "$it (${parts.joinToString(" · ")})" else it
            metaParts.add(edgeLabel)
        }
        metaParts.add(p.checkedAt)
        binding.tvStreamMeta.text = metaParts.joinToString(" · ")

        if (isLive) {
            val wasOffline = binding.offlineOverlay.visibility == View.VISIBLE
            binding.offlineOverlay.visibility = View.GONE
            val showHud = PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = isPipActive(),
                isFullscreenOrLandscape = isLandscapeUi || isFullscreen,
                currentlyVisible = !wasOffline && binding.playerHud.visibility == View.VISIBLE
            )
            if (showHud) {
                if (!(isLandscapeUi || isFullscreen)) {
                    showPlayerHud(autoHideMs = null)
                }
            } else {
                hidePlayerHud(animate = false)
            }
            if (isPipActive()) {
                binding.playerView.hideController()
            }
            playCurrentStream(p)
        } else {
            stopPlayback()
            binding.offlineOverlay.visibility = View.VISIBLE
            hidePlayerHud(animate = false)
            binding.tvOfflineTitle.text = getString(R.string.offline_title, p.channel)
            binding.tvOfflineSub.text = if (!p.lastLive.isNullOrBlank()) {
                getString(R.string.offline_last_live, p.lastLive)
            } else {
                getString(R.string.offline_auto_wait)
            }
            if (PlayerHudPolicy.shouldAutoExitFullscreenOnOffline(
                    isFullscreenOrLandscape = isLandscapeUi || isFullscreen,
                    inPip = isPipActive(),
                    isLive = false
                )
            ) {
                exitFullscreen()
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
            .setLiveConfiguration(
                MediaItem.LiveConfiguration.Builder()
                    .setTargetOffsetMs(if (prefs.weakNetworkMode) 7_000L else 5_000L)
                    .setMinOffsetMs(3_000L)
                    .setMaxOffsetMs(11_000L)
                    .build()
            )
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
        mainHandler.removeCallbacks(bufferingWatchdogRunnable)
        bufferingStallCount = 0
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

        val bwKbps = ((bandwidthMeter?.bitrateEstimate ?: 0L) / 8L / 1024L).coerceAtLeast(0L)
        val reqKbps = currentPicarto?.videoBitrateKbps ?: 0L
        binding.tvHudBuf.text = if (bwKbps > 0L) {
            String.format(Locale.US, "BUF %.1fs · %d KB/s", aheadSec, bwKbps)
        } else {
            String.format(Locale.US, "BUF %.1fs", aheadSec)
        }
        val bufColor = when {
            bwKbps > 0L && reqKbps > 0L && bwKbps < reqKbps * 0.72 && aheadSec < 2.0 -> "#FCA5A5"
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

    private fun applyPipChromeHidden() {
        hidePlayerHud(animate = false)
        mainHandler.removeCallbacks(osdHideRunnable)
        binding.tvGestureOsd.visibility = View.GONE
        binding.rootContainer.orientation = LinearLayout.VERTICAL
        binding.topBar.visibility = View.GONE
        binding.topBarDivider.visibility = View.GONE
        binding.updateStrip.visibility = View.GONE
        binding.streamerStrip.visibility = View.GONE
        binding.chatSection.visibility = View.GONE
        binding.danmakuOverlay.visibility = View.GONE
        binding.playerView.useController = false
        binding.playerView.hideController()
        updatePlayerCardLayout(true)
    }

    private fun enterPipMode() {
        if (!packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)) {
            Toast.makeText(this, R.string.toast_pip_unsupported, Toast.LENGTH_SHORT).show()
            return
        }
        val sourceRect = Rect()
        binding.playerView.getGlobalVisibleRect(sourceRect)
        isInPipUi = true
        applyPipChromeHidden()
        val builder = PictureInPictureParams.Builder()
            .setAspectRatio(Rational(16, 9))
        if (!sourceRect.isEmpty) {
            builder.setSourceRectHint(sourceRect)
        }
        val entered = enterPictureInPictureMode(builder.build())
        if (!entered) {
            isInPipUi = false
            binding.playerView.useController = !isPlayerLocked
            updateLayoutForOrientation(resources.configuration.orientation)
        }
    }

    override fun onPictureInPictureModeChanged(
        isInPictureInPictureMode: Boolean,
        newConfig: Configuration
    ) {
        super.onPictureInPictureModeChanged(isInPictureInPictureMode, newConfig)
        isInPipUi = isInPictureInPictureMode
        if (isInPictureInPictureMode) {
            applyPipChromeHidden()
        } else {
            binding.playerView.useController = !isPlayerLocked
            updateLayoutForOrientation(newConfig.orientation)
        }
        renderUpdateBanner(AppUpdater.state.value)
    }

    private fun exitFullscreen() {
        mainHandler.removeCallbacks(unlockOrientationRunnable)
        isFullscreen = false
        isPlayerLocked = false
        landscapeChatOpen = false
        requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
        updateLayoutForOrientation(Configuration.ORIENTATION_PORTRAIT)
        mainHandler.postDelayed(unlockOrientationRunnable, 1200L)
    }

    private fun toggleFullscreen() {
        val entering = !isLandscapeUi
        if (entering) {
            mainHandler.removeCallbacks(unlockOrientationRunnable)
            isFullscreen = true
            requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
            updateLayoutForOrientation(Configuration.ORIENTATION_LANDSCAPE)
        } else {
            exitFullscreen()
        }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (!isPipActive()) {
            updateLayoutForOrientation(newConfig.orientation)
        }
    }

    private fun updateLayoutForOrientation(orientation: Int) {
        if (isPipActive()) {
            applyPipChromeHidden()
            return
        }
        val land = orientation == Configuration.ORIENTATION_LANDSCAPE
        isLandscapeUi = land
        isFullscreen = land
        val ctrl = WindowCompat.getInsetsController(window, binding.root)
        if (land) {
            ctrl.hide(WindowInsetsCompat.Type.systemBars())
            ctrl.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        } else {
            ctrl.show(WindowInsetsCompat.Type.systemBars())
        }
        val chromeVis = if (land) View.GONE else View.VISIBLE
        binding.rootContainer.orientation = if (land) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
        binding.topBar.visibility = chromeVis
        binding.topBarDivider.visibility = chromeVis
        binding.streamerStrip.visibility = chromeVis
        binding.btnHudDanmaku.visibility = if (land) View.VISIBLE else View.GONE
        binding.btnHudChat.visibility = if (land) View.VISIBLE else View.GONE
        binding.btnHudCanvas.visibility = if (land) View.VISIBLE else View.GONE
        binding.btnHudLock.visibility = if (land) View.VISIBLE else View.GONE
        binding.btnOfflineExitFs.visibility = if (land) View.VISIBLE else View.GONE
        if (!land) {
            isPlayerLocked = false
            landscapeChatOpen = false
            binding.playerView.useController = true
            renderLockHudBtn()
            binding.danmakuOverlay.removeAllViews()
            binding.danmakuOverlay.visibility = View.GONE
            if (isLiveNow()) {
                showPlayerHud(autoHideMs = null)
            } else {
                hidePlayerHud(animate = false)
            }
        } else {
            binding.playerView.hideController()
            hidePlayerHud(animate = false)
            if (prefs.landscapeDanmaku) binding.danmakuOverlay.visibility = View.VISIBLE
        }
        updateLandscapeChatVisibility()
        updatePlayerCardLayout(land)
        renderUpdateBanner(AppUpdater.state.value)
    }

    private fun updateLandscapeChatVisibility() {
        val dp = resources.displayMetrics.density
        val lp = binding.chatSection.layoutParams as LinearLayout.LayoutParams
        if (isLandscapeUi && !isPipActive()) {
            if (landscapeChatOpen) {
                binding.chatSection.visibility = View.VISIBLE
                lp.width = (300 * dp).toInt()
                lp.height = ViewGroup.LayoutParams.MATCH_PARENT
                lp.weight = 0f
                lp.setMargins(0, 0, 0, 0)
            } else {
                binding.chatSection.visibility = View.GONE
            }
        } else if (!isPipActive()) {
            binding.chatSection.visibility = View.VISIBLE
            lp.width = ViewGroup.LayoutParams.MATCH_PARENT
            lp.height = 0
            lp.weight = 1f
            val m = (8 * dp).toInt()
            lp.setMargins(m, m, m, m)
        }
        binding.chatSection.layoutParams = lp
    }

    private fun updatePlayerCardLayout(full: Boolean) {
        val dp = resources.displayMetrics.density
        val lp = binding.playerCard.layoutParams as LinearLayout.LayoutParams
        if (full) {
            if (isLandscapeUi && !isPipActive()) {
                lp.width = 0
                lp.height = ViewGroup.LayoutParams.MATCH_PARENT
            } else {
                lp.width = ViewGroup.LayoutParams.MATCH_PARENT
                lp.height = 0
            }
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
        startForegroundPollIfNeeded()
        if (pausedByBackground) {
            pausedByBackground = false
            if (currentPicarto?.let { it.online || it.streaming } == true) {
                player?.playWhenReady = true
            }
        }
    }

    override fun onStop() {
        mainHandler.removeCallbacks(hudRunnable)
        mainHandler.removeCallbacks(bufferingWatchdogRunnable)
        fgPollJob?.cancel()
        fgPollJob = null
        if (!isPipActive() && !isChangingConfigurations && !prefs.backgroundAudio) {
            val exo = player
            if (exo != null && exo.playWhenReady) {
                pausedByBackground = true
                exo.playWhenReady = false
            }
        }
        super.onStop()
    }

    override fun onDestroy() {
        mainHandler.removeCallbacks(hudRunnable)
        mainHandler.removeCallbacks(retryRunnable)
        mainHandler.removeCallbacks(osdHideRunnable)
        mainHandler.removeCallbacks(hudAutoHideRunnable)
        mainHandler.removeCallbacks(bufferingWatchdogRunnable)
        mainHandler.removeCallbacks(unlockOrientationRunnable)
        fgPollJob?.cancel()
        runCatching { connectivityManager?.unregisterNetworkCallback(networkCallback) }
        HostChimePlayer.release()
        player?.release()
        player = null
        chatClient.shutdown()
        super.onDestroy()
    }
}
