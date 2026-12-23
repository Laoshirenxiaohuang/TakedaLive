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
import com.takedalive.app.net.AppUpdater
import com.takedalive.app.net.UpdateUiState
import kotlinx.coroutines.launch
import java.util.Locale

class SettingsBottomSheet(
    private val prefs: AppPrefs,
    private val onChannelChanged: (String) -> Unit,
    private val onRoomChanged: (String) -> Unit,
    private val onAutoSaveChanged: (Boolean) -> Unit,
    private val onHostSoundChanged: (Boolean) -> Unit,
    private val onTestHostSound: () -> Unit,
    private val onWeakNetChanged: (Boolean) -> Unit,
    private val onMonitorChanged: (Boolean) -> Unit,
    private val onNotifyChanged: (Boolean) -> Unit,
    private val onTestAlert: () -> Unit,
    private val onThemeChanged: (String) -> Unit,
    private val onLangChanged: (String) -> Unit,
    private val onCheckUpdate: (String) -> Unit,
    private val onDownloadOrInstallUpdate: () -> Unit,
    private val onCancelUpdate: () -> Unit
) : BottomSheetDialogFragment() {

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
        view.findViewById<ImageButton>(R.id.btnCloseSettings).setOnClickListener { dismiss() }

        view.findViewById<TextView>(R.id.tvUpdateVersion).text = "v${BuildConfig.VERSION_NAME}"
        tvUpdateStatus = view.findViewById(R.id.tvUpdateStatus)
        btnCheckUpdate = view.findViewById(R.id.btnCheckUpdate)
        updateActionsRow = view.findViewById(R.id.updateActionsRow)
        btnActionUpdate = view.findViewById(R.id.btnActionUpdate)
        btnCancelUpdate = view.findViewById(R.id.btnCancelUpdate)
        pbUpdate = view.findViewById(R.id.pbUpdateSettings)
        tvUpdateNotes = view.findViewById(R.id.tvUpdateNotes)

        val etUpdateUrl = view.findViewById<EditText>(R.id.etUpdateUrl)
        val swAutoCheckUpdate = view.findViewById<MaterialSwitch>(R.id.swAutoCheckUpdate)
        etUpdateUrl.setText(prefs.updateUrl)
        swAutoCheckUpdate.isChecked = prefs.autoCheckUpdate
        swAutoCheckUpdate.setOnCheckedChangeListener { _, checked -> prefs.autoCheckUpdate = checked }

        btnCheckUpdate.setOnClickListener {
            val url = etUpdateUrl.text.toString().trim()
            prefs.updateUrl = url
            onCheckUpdate(url)
        }
        btnActionUpdate.setOnClickListener { onDownloadOrInstallUpdate() }
        btnCancelUpdate.setOnClickListener { onCancelUpdate() }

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
                onChannelChanged(ch)
                Toast.makeText(requireContext(), getString(R.string.toast_channel_switched, ch), Toast.LENGTH_SHORT).show()
            }
        }
        view.findViewById<MaterialButton>(R.id.btnApplyRoom).setOnClickListener {
            val r = etRoom.text.toString().trim()
            if (r.isNotEmpty()) {
                onRoomChanged(r)
                Toast.makeText(requireContext(), getString(R.string.toast_room_switched, r), Toast.LENGTH_SHORT).show()
            }
        }

        val swAutoSave = view.findViewById<MaterialSwitch>(R.id.swAutoSaveChat)
        val swHostSound = view.findViewById<MaterialSwitch>(R.id.swHostMsgSound)
        val swWeakNet = view.findViewById<MaterialSwitch>(R.id.swWeakNetMode)
        val swBg = view.findViewById<MaterialSwitch>(R.id.swBgMonitor)
        val swNotify = view.findViewById<MaterialSwitch>(R.id.swNotifyLive)
        swAutoSave.isChecked = prefs.autoSaveChat
        swHostSound.isChecked = prefs.hostMsgSound
        swWeakNet.isChecked = prefs.weakNetworkMode
        swBg.isChecked = prefs.backgroundMonitor
        swNotify.isChecked = prefs.notifyOnLive

        swAutoSave.setOnCheckedChangeListener { _, checked -> onAutoSaveChanged(checked) }
        swHostSound.setOnCheckedChangeListener { _, checked -> onHostSoundChanged(checked) }
        swWeakNet.setOnCheckedChangeListener { _, checked -> onWeakNetChanged(checked) }
        swBg.setOnCheckedChangeListener { _, checked -> onMonitorChanged(checked) }
        swNotify.setOnCheckedChangeListener { _, checked -> onNotifyChanged(checked) }

        view.findViewById<MaterialButton>(R.id.btnTestHostSound).setOnClickListener { onTestHostSound() }
        view.findViewById<MaterialButton>(R.id.btnTestAlert).setOnClickListener {
            onTestAlert()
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
                onThemeChanged("light")
            }
        }
        btnThemeDark.setOnClickListener {
            if (prefs.themeMode != "dark") {
                applySeg(btnThemeDark, btnThemeLight)
                onThemeChanged("dark")
            }
        }

        if (prefs.uiLang == "en") applySeg(btnLangEn, btnLangZh)
        else applySeg(btnLangZh, btnLangEn)

        btnLangZh.setOnClickListener {
            if (prefs.uiLang != "zh") {
                applySeg(btnLangZh, btnLangEn)
                onLangChanged("zh")
            }
        }
        btnLangEn.setOnClickListener {
            if (prefs.uiLang != "en") {
                applySeg(btnLangEn, btnLangZh)
                onLangChanged("en")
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
            "unconfigured" -> {
                tvUpdateStatus.setBackgroundResource(R.drawable.bg_pill_neutral)
                tvUpdateStatus.setTextColor(secInk)
                tvUpdateStatus.text = getString(R.string.update_status_unconfigured)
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

        val showProg = u.status == "downloading" || u.status == "ready_to_install"
        pbUpdate.visibility = if (showProg) View.VISIBLE else View.GONE
        pbUpdate.progress = u.progressPct

        val lines = mutableListOf<String>()
        if (u.status == "error" && u.message.isNotBlank()) {
            lines.add(localizeUpdateErr(u.message))
        } else if (u.status == "unconfigured") {
            lines.add(getString(R.string.update_err_empty))
        } else if (u.status == "downloading") {
            val totalStr = if (u.totalBytes > 0L) fmtBytes(u.totalBytes) else "--"
            lines.add("${fmtBytes(u.downloadedBytes)} / $totalStr (${u.progressPct}%)")
        }
        if (!u.latestVersion.isNullOrBlank() && u.status in listOf("available", "ready_to_install", "up_to_date")) {
            val header = buildString {
                append("v${u.latestVersion}")
                if (!u.publishedAt.isNullOrBlank()) append(" · ${u.publishedAt.take(10)}")
                if (!u.assetName.isNullOrBlank()) append(" · ${u.assetName}")
            }
            lines.add(header)
        }
        if (u.releaseNotes.isNotBlank()) lines.add(u.releaseNotes.trim())

        if (lines.isNotEmpty()) {
            tvUpdateNotes.text = lines.joinToString("\n")
            tvUpdateNotes.visibility = View.VISIBLE
        } else {
            tvUpdateNotes.visibility = View.GONE
        }
    }

    private fun localizeUpdateErr(raw: String): String = when {
        raw.contains("UPDATE_URL_EMPTY") -> getString(R.string.update_err_empty)
        raw.contains("INVALID_UPDATE_URL") -> getString(R.string.update_err_invalid)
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
