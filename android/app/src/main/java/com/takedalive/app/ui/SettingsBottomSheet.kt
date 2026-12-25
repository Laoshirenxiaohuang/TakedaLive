package com.takedalive.app.ui

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.ContextCompat
import androidx.lifecycle.lifecycleScope
import com.google.android.material.bottomsheet.BottomSheetDialogFragment
import com.google.android.material.button.MaterialButton
import com.google.android.material.materialswitch.MaterialSwitch
import com.takedalive.app.BuildConfig
import com.takedalive.app.R
import com.takedalive.app.data.AppPrefs
import com.takedalive.app.data.ChannelBookmark
import com.takedalive.app.net.AppUpdater
import com.takedalive.app.net.ChatTranslator
import com.takedalive.app.net.UpdateUiState
import kotlinx.coroutines.launch
import java.util.Locale

interface SettingsHost {
    val appPrefs: AppPrefs
    fun onChannelChanged(channel: String)
    fun onRoomChanged(room: String)
    fun onAutoSaveChanged(enabled: Boolean)
    fun onHostSoundChanged(enabled: Boolean)
    fun onTestHostSound()
    fun onWeakNetChanged(enabled: Boolean)
    fun onMonitorChanged(enabled: Boolean)
    fun onNotifyChanged(enabled: Boolean)
    fun onTestAlert()
    fun onLandscapeDanmakuChanged(enabled: Boolean)
    fun onBackgroundAudioChanged(enabled: Boolean)
    fun onMonitorIntervalChanged(sec: Int)
    fun onThemeChanged(mode: String)
    fun onLangChanged(lang: String)
    fun onCheckUpdate()
    fun onDownloadOrInstallUpdate()
    fun onCancelUpdate()
    fun onAutoTranslateHostChanged(enabled: Boolean)
    fun onBookmarkSelected(bookmark: ChannelBookmark)
}

class SettingsBottomSheet : BottomSheetDialogFragment() {

    private lateinit var tvUpdateStatus: TextView
    private lateinit var btnCheckUpdate: MaterialButton
    private lateinit var updateActionsRow: LinearLayout
    private lateinit var btnActionUpdate: MaterialButton
    private lateinit var btnCancelUpdate: MaterialButton
    private lateinit var pbUpdate: ProgressBar
    private lateinit var tvUpdateNotes: TextView

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View = inflater.inflate(R.layout.sheet_settings, container, false)

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        val host = activity as? SettingsHost
        if (host == null) {
            dismissAllowingStateLoss()
            return
        }
        val prefs = host.appPrefs

        view.findViewById<ImageButton>(R.id.btnCloseSettings).setOnClickListener { dismiss() }

        view.findViewById<TextView>(R.id.tvUpdateVersion).text = "v${BuildConfig.VERSION_NAME}"
        tvUpdateStatus = view.findViewById(R.id.tvUpdateStatus)
        btnCheckUpdate = view.findViewById(R.id.btnCheckUpdate)
        updateActionsRow = view.findViewById(R.id.updateActionsRow)
        btnActionUpdate = view.findViewById(R.id.btnActionUpdate)
        btnCancelUpdate = view.findViewById(R.id.btnCancelUpdate)
        pbUpdate = view.findViewById(R.id.pbUpdateSettings)
        tvUpdateNotes = view.findViewById(R.id.tvUpdateNotes)

        val swAutoCheckUpdate = view.findViewById<MaterialSwitch>(R.id.swAutoCheckUpdate)
        swAutoCheckUpdate.isChecked = prefs.autoCheckUpdate
        swAutoCheckUpdate.setOnCheckedChangeListener { _, checked -> prefs.autoCheckUpdate = checked }

        btnCheckUpdate.setOnClickListener { host.onCheckUpdate() }
        btnActionUpdate.setOnClickListener { host.onDownloadOrInstallUpdate() }
        btnCancelUpdate.setOnClickListener { host.onCancelUpdate() }

        viewLifecycleOwner.lifecycleScope.launch {
            AppUpdater.state.collect { st -> renderUpdateState(st) }
        }

        val etChannel = view.findViewById<EditText>(R.id.etSetChannel)
        val etRoom = view.findViewById<EditText>(R.id.etSetRoom)
        etChannel.setText(prefs.picartoChannel)
        etRoom.setText(prefs.fc2RoomId)

        view.findViewById<MaterialButton>(R.id.btnApplyChannel).setOnClickListener {
            val ch = etChannel.text.toString().trim()
            if (ch.isNotEmpty()) {
                host.onChannelChanged(ch)
                Toast.makeText(requireContext(), getString(R.string.toast_channel_switched, ch), Toast.LENGTH_SHORT).show()
            }
        }
        view.findViewById<MaterialButton>(R.id.btnApplyRoom).setOnClickListener {
            val r = etRoom.text.toString().trim()
            if (r.isNotEmpty()) {
                host.onRoomChanged(r)
                Toast.makeText(requireContext(), getString(R.string.toast_room_switched, r), Toast.LENGTH_SHORT).show()
            }
        }

        val llBookmarks = view.findViewById<LinearLayout>(R.id.llBookmarksList)
        fun renderBookmarksList() {
            val ctx = context ?: return
            llBookmarks.removeAllViews()
            val list = prefs.bookmarks
            val dp = ctx.resources.displayMetrics.density
            if (list.isEmpty()) {
                val empty = TextView(ctx).apply {
                    text = getString(R.string.bm_empty)
                    textSize = 12f
                    setTextColor(ContextCompat.getColor(ctx, R.color.text_muted))
                    setPadding(0, (4 * dp).toInt(), 0, (4 * dp).toInt())
                }
                llBookmarks.addView(empty)
                return
            }
            list.forEachIndexed { idx, bm ->
                val row = LinearLayout(ctx).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = android.view.Gravity.CENTER_VERTICAL
                    setBackgroundResource(R.drawable.bg_input_sm)
                    setPadding((10 * dp).toInt(), (7 * dp).toInt(), (4 * dp).toInt(), (7 * dp).toInt())
                    layoutParams = LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT
                    ).apply { topMargin = (5 * dp).toInt() }
                    setOnClickListener {
                        host.onBookmarkSelected(bm)
                        dismissAllowingStateLoss()
                    }
                }
                val textCol = LinearLayout(ctx).apply {
                    orientation = LinearLayout.VERTICAL
                    layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
                }
                textCol.addView(TextView(ctx).apply {
                    text = bm.name
                    textSize = 12.5f
                    setTypeface(null, android.graphics.Typeface.BOLD)
                    setTextColor(ContextCompat.getColor(ctx, R.color.text_primary))
                })
                textCol.addView(TextView(ctx).apply {
                    text = "picarto.tv/${bm.picartoChannel}" + if (bm.fc2RoomId.isNotBlank()) " · #${bm.fc2RoomId}" else ""
                    textSize = 11f
                    setTextColor(ContextCompat.getColor(ctx, R.color.text_muted))
                })
                val delBtn = ImageButton(ctx).apply {
                    layoutParams = LinearLayout.LayoutParams((30 * dp).toInt(), (30 * dp).toInt())
                    setBackgroundResource(R.drawable.bg_rail_btn)
                    setImageResource(R.drawable.ic_delete)
                    setColorFilter(ContextCompat.getColor(ctx, R.color.danger_ink))
                    setPadding((6 * dp).toInt(), (6 * dp).toInt(), (6 * dp).toInt(), (6 * dp).toInt())
                    scaleType = android.widget.ImageView.ScaleType.FIT_CENTER
                    setOnClickListener {
                        val next = prefs.bookmarks.toMutableList()
                        if (idx in next.indices) {
                            next.removeAt(idx)
                            prefs.bookmarks = next
                            renderBookmarksList()
                        }
                    }
                }
                row.addView(textCol)
                row.addView(delBtn)
                llBookmarks.addView(row)
            }
        }
        renderBookmarksList()
        view.findViewById<MaterialButton>(R.id.btnSaveBookmark).setOnClickListener {
            val ch = etChannel.text.toString().trim().ifBlank { prefs.picartoChannel }
            val r = etRoom.text.toString().trim().ifBlank { prefs.fc2RoomId }
            val next = prefs.bookmarks.toMutableList()
            next.removeAll { it.picartoChannel.equals(ch, ignoreCase = true) && it.fc2RoomId == r }
            next.add(0, ChannelBookmark(ch, ch, r))
            prefs.bookmarks = next
            renderBookmarksList()
            Toast.makeText(requireContext(), getString(R.string.bm_saved, ch), Toast.LENGTH_SHORT).show()
        }

        val swAutoSave = view.findViewById<MaterialSwitch>(R.id.swAutoSaveChat)
        val swHostSound = view.findViewById<MaterialSwitch>(R.id.swHostMsgSound)
        val swWeakNet = view.findViewById<MaterialSwitch>(R.id.swWeakNetMode)
        val swBg = view.findViewById<MaterialSwitch>(R.id.swBgMonitor)
        val swNotify = view.findViewById<MaterialSwitch>(R.id.swNotifyLive)
        val swDanmaku = view.findViewById<MaterialSwitch>(R.id.swLandscapeDanmaku)
        val swBgAudio = view.findViewById<MaterialSwitch>(R.id.swBgAudio)
        swAutoSave.isChecked = prefs.autoSaveChat
        swHostSound.isChecked = prefs.hostMsgSound
        swWeakNet.isChecked = prefs.weakNetworkMode
        swBg.isChecked = prefs.backgroundMonitor
        swNotify.isChecked = prefs.notifyOnLive
        swDanmaku.isChecked = prefs.landscapeDanmaku
        swBgAudio.isChecked = prefs.backgroundAudio

        swAutoSave.setOnCheckedChangeListener { _, checked -> host.onAutoSaveChanged(checked) }
        swHostSound.setOnCheckedChangeListener { _, checked -> host.onHostSoundChanged(checked) }
        swWeakNet.setOnCheckedChangeListener { _, checked -> host.onWeakNetChanged(checked) }
        swBg.setOnCheckedChangeListener { _, checked -> host.onMonitorChanged(checked) }
        swNotify.setOnCheckedChangeListener { _, checked -> host.onNotifyChanged(checked) }
        swDanmaku.setOnCheckedChangeListener { _, checked -> host.onLandscapeDanmakuChanged(checked) }
        swBgAudio.setOnCheckedChangeListener { _, checked -> host.onBackgroundAudioChanged(checked) }

        val btnPoll15 = view.findViewById<TextView>(R.id.btnPoll15)
        val btnPoll30 = view.findViewById<TextView>(R.id.btnPoll30)
        val btnPoll60 = view.findViewById<TextView>(R.id.btnPoll60)
        fun applyPollSeg(sec: Int) {
            val ctx = context ?: return
            listOf(15 to btnPoll15, 30 to btnPoll30, 60 to btnPoll60).forEach { (v, tv) ->
                if (v == sec) {
                    tv.setBackgroundResource(R.drawable.bg_seg_active)
                    tv.setTextColor(ContextCompat.getColor(ctx, R.color.text_primary))
                } else {
                    tv.background = null
                    tv.setTextColor(ContextCompat.getColor(ctx, R.color.text_secondary))
                }
            }
        }
        applyPollSeg(prefs.monitorIntervalSec)
        btnPoll15.setOnClickListener { applyPollSeg(15); host.onMonitorIntervalChanged(15) }
        btnPoll30.setOnClickListener { applyPollSeg(30); host.onMonitorIntervalChanged(30) }
        btnPoll60.setOnClickListener { applyPollSeg(60); host.onMonitorIntervalChanged(60) }

        val etApiUrl = view.findViewById<EditText>(R.id.etTranslateApiUrl)
        val etModel = view.findViewById<EditText>(R.id.etTranslateModel)
        val etApiKey = view.findViewById<EditText>(R.id.etTranslateKey)
        val tvTestOut = view.findViewById<TextView>(R.id.tvTranslateTestOut)
        val swAutoTrHost = view.findViewById<MaterialSwitch>(R.id.swAutoTranslateHost)
        swAutoTrHost.isChecked = prefs.autoTranslateHost
        swAutoTrHost.setOnCheckedChangeListener { _, checked -> host.onAutoTranslateHostChanged(checked) }
        etApiUrl.setText(prefs.translateApiUrl)
        etModel.setText(prefs.translateModel)
        etApiKey.setText(prefs.translateApiKey)
        view.findViewById<MaterialButton>(R.id.btnSaveTranslate).setOnClickListener {
            val rawUrl = etApiUrl.text.toString().trim()
            val normUrl = ChatTranslator.normalizeApiUrl(rawUrl).getOrElse {
                Toast.makeText(requireContext(), R.string.chat_tr_bad_url, Toast.LENGTH_SHORT).show()
                return@setOnClickListener
            }
            prefs.translateApiUrl = normUrl
            prefs.translateModel = etModel.text.toString().trim().ifBlank { ChatTranslator.DEFAULT_MODEL }
            prefs.translateApiKey = etApiKey.text.toString().trim()
            etApiUrl.setText(prefs.translateApiUrl)
            etModel.setText(prefs.translateModel)
            ChatTranslator.clearCache()
            Toast.makeText(requireContext(), R.string.toast_tr_key_saved, Toast.LENGTH_SHORT).show()
        }
        view.findViewById<MaterialButton>(R.id.btnTestTranslate).setOnClickListener {
            val apiUrl = etApiUrl.text.toString().trim().ifBlank { prefs.translateApiUrl }
            val model = etModel.text.toString().trim().ifBlank { prefs.translateModel }
            val key = etApiKey.text.toString().trim().ifBlank { prefs.translateApiKey }
            tvTestOut.visibility = View.VISIBLE
            tvTestOut.text = getString(R.string.chat_translating)
            viewLifecycleOwner.lifecycleScope.launch {
                val res = ChatTranslator.translate(apiUrl, model, key, "こんにちは、今日はラクガキ作業です。", prefs.uiLang)
                if (!isAdded) return@launch
                res.onSuccess { tr ->
                    tvTestOut.text = tr
                }.onFailure { err ->
                    val raw = err.message.orEmpty()
                    tvTestOut.text = when {
                        raw.contains("TRANSLATE_API_KEY_EMPTY") -> getString(R.string.chat_tr_no_key)
                        raw.contains("TRANSLATE_RATE_LIMIT") -> getString(R.string.chat_tr_rate_limit)
                        raw.contains("TRANSLATE_AUTH_FAILED") -> getString(R.string.chat_tr_auth)
                        raw.contains("TRANSLATE_ENDPOINT_NOT_FOUND") -> getString(R.string.chat_tr_not_found)
                        raw.contains("TRANSLATE_INVALID_URL") -> getString(R.string.chat_tr_bad_url)
                        else -> getString(R.string.chat_tr_failed, raw)
                    }
                }
            }
        }

        view.findViewById<MaterialButton>(R.id.btnTestHostSound).setOnClickListener { host.onTestHostSound() }
        view.findViewById<MaterialButton>(R.id.btnTestAlert).setOnClickListener {
            host.onTestAlert()
            Toast.makeText(requireContext(), R.string.toast_alert_sent, Toast.LENGTH_SHORT).show()
        }

        val btnThemeLight = view.findViewById<TextView>(R.id.btnThemeLight)
        val btnThemeDark = view.findViewById<TextView>(R.id.btnThemeDark)
        val btnLangZh = view.findViewById<TextView>(R.id.btnLangZh)
        val btnLangEn = view.findViewById<TextView>(R.id.btnLangEn)

        fun applySeg(active: TextView, inactive: TextView) {
            val ctx = context ?: return
            active.setBackgroundResource(R.drawable.bg_seg_active)
            active.setTextColor(ContextCompat.getColor(ctx, R.color.text_primary))
            inactive.background = null
            inactive.setTextColor(ContextCompat.getColor(ctx, R.color.text_secondary))
        }

        if (prefs.themeMode == "dark") applySeg(btnThemeDark, btnThemeLight)
        else applySeg(btnThemeLight, btnThemeDark)

        btnThemeLight.setOnClickListener {
            if (prefs.themeMode != "light") {
                applySeg(btnThemeLight, btnThemeDark)
                host.onThemeChanged("light")
            }
        }
        btnThemeDark.setOnClickListener {
            if (prefs.themeMode != "dark") {
                applySeg(btnThemeDark, btnThemeLight)
                host.onThemeChanged("dark")
            }
        }

        if (prefs.uiLang == "en") applySeg(btnLangEn, btnLangZh)
        else applySeg(btnLangZh, btnLangEn)

        btnLangZh.setOnClickListener {
            if (prefs.uiLang != "zh") {
                dismissAllowingStateLoss()
                host.onLangChanged("zh")
            }
        }
        btnLangEn.setOnClickListener {
            if (prefs.uiLang != "en") {
                dismissAllowingStateLoss()
                host.onLangChanged("en")
            }
        }
    }

    private fun renderUpdateState(u: UpdateUiState) {
        val ctx = context ?: return
        val accentInk = ContextCompat.getColor(ctx, R.color.accent_ink)
        val liveInk = ContextCompat.getColor(ctx, R.color.live_ink)
        val dangerInk = ContextCompat.getColor(ctx, R.color.danger_ink)
        val secInk = ContextCompat.getColor(ctx, R.color.text_secondary)

        when (u.status) {
            "checking" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_accent)
                tvUpdateStatus.setTextColor(accentInk)
                tvUpdateStatus.text = getString(R.string.update_status_checking)
            }
            "up_to_date" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_live)
                tvUpdateStatus.setTextColor(liveInk)
                tvUpdateStatus.text = getString(R.string.update_status_up_to_date)
            }
            "available" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_accent)
                tvUpdateStatus.setTextColor(accentInk)
                tvUpdateStatus.text = getString(R.string.update_status_available)
            }
            "downloading" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_accent)
                tvUpdateStatus.setTextColor(accentInk)
                tvUpdateStatus.text = getString(R.string.update_status_downloading, u.progressPct)
            }
            "ready_to_install" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_live)
                tvUpdateStatus.setTextColor(liveInk)
                tvUpdateStatus.text = getString(R.string.update_status_ready)
            }
            "error" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_neutral)
                tvUpdateStatus.setTextColor(dangerInk)
                tvUpdateStatus.text = getString(R.string.update_status_error)
            }
            else -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_neutral)
                tvUpdateStatus.setTextColor(secInk)
                tvUpdateStatus.text = getString(R.string.update_status_idle)
            }
        }

        btnCheckUpdate.isEnabled = u.status != "checking" && u.status != "downloading"
        val showDl = u.status == "available" && !u.downloadUrl.isNullOrBlank()
        val showInst = u.status == "ready_to_install"
        val showCancel = u.status == "downloading"
        updateActionsRow.visibility = if (showDl || showInst || showCancel) View.VISIBLE else View.GONE
        btnActionUpdate.visibility = if (showDl || showInst) View.VISIBLE else View.GONE
        btnActionUpdate.text = if (showInst) getString(R.string.update_install) else getString(R.string.update_download)
        btnCancelUpdate.visibility = if (showCancel) View.VISIBLE else View.GONE

        val showProg = u.status == "downloading"
        pbUpdate.visibility = if (showProg) View.VISIBLE else View.GONE
        pbUpdate.progress = u.progressPct

        // Keep minimal: hide notes when idle or up_to_date
        val lines = mutableListOf<String>()
        when (u.status) {
            "error" -> if (u.message.isNotBlank()) lines.add(localizeUpdateErr(u.message))
            "downloading" -> {
                val totalStr = if (u.totalBytes > 0L) fmtBytes(u.totalBytes) else "--"
                lines.add("${fmtBytes(u.downloadedBytes)} / $totalStr (${u.progressPct}%)")
            }
            "available", "ready_to_install" -> {
                if (!u.latestVersion.isNullOrBlank()) lines.add("v${u.latestVersion}")
                if (u.releaseNotes.isNotBlank()) lines.add(u.releaseNotes.trim())
            }
        }

        if (lines.isNotEmpty()) {
            tvUpdateNotes.text = lines.joinToString("\n")
            tvUpdateNotes.visibility = View.VISIBLE
        } else {
            tvUpdateNotes.visibility = View.GONE
        }
    }

    private fun localizeUpdateErr(raw: String): String = when {
        raw.contains("UPDATE_NO_ASSET") -> getString(R.string.update_err_no_asset)
        raw.contains("UPDATE_SHA256_MISMATCH") -> getString(R.string.update_err_sha256)
        raw.contains("UPDATE_INVALID_APK") -> getString(R.string.update_err_invalid_apk)
        else -> raw
    }

    companion object {
        private fun fmtBytes(bytes: Long): String {
            if (bytes < 1024L) return "$bytes B"
            val kb = bytes / 1024.0
            if (kb < 1024.0) return String.format(Locale.US, "%.1f KB", kb)
            return String.format(Locale.US, "%.2f MB", kb / 1024.0)
        }
    }
}
