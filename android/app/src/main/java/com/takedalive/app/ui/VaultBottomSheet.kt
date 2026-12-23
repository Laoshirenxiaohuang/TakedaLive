package com.takedalive.app.ui

import android.app.Dialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.recyclerview.widget.GridLayoutManager
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.google.android.material.bottomsheet.BottomSheetDialogFragment
import com.google.android.material.button.MaterialButton
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import com.takedalive.app.R
import com.takedalive.app.storage.ChatLogItem
import com.takedalive.app.storage.ChatLogStore
import com.takedalive.app.storage.SnapshotItem
import com.takedalive.app.storage.SnapshotStore
import java.util.Locale

interface VaultHost {
    val chatLogs: ChatLogStore
}

class VaultBottomSheet : BottomSheetDialogFragment() {

    private lateinit var chatLogStore: ChatLogStore
    private lateinit var rvVault: RecyclerView
    private lateinit var tvEmpty: TextView
    private lateinit var btnTabSnaps: TextView
    private lateinit var btnTabLogs: TextView
    private var currentTab = 0

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View = inflater.inflate(R.layout.sheet_vault, container, false)

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        val host = activity as? VaultHost
        if (host == null) {
            dismissAllowingStateLoss()
            return
        }
        chatLogStore = host.chatLogs
        rvVault = view.findViewById(R.id.rvVault)
        tvEmpty = view.findViewById(R.id.tvVaultEmpty)
        btnTabSnaps = view.findViewById(R.id.btnTabSnaps)
        btnTabLogs = view.findViewById(R.id.btnTabLogs)
        view.findViewById<ImageButton>(R.id.btnCloseVault).setOnClickListener { dismiss() }

        btnTabSnaps.setOnClickListener {
            currentTab = 0
            applyTabStyle()
            refreshCurrentTab()
        }
        btnTabLogs.setOnClickListener {
            currentTab = 1
            applyTabStyle()
            refreshCurrentTab()
        }
        applyTabStyle()
        refreshCurrentTab()
    }

    private fun applyTabStyle() {
        val ctx = context ?: return
        val primary = ContextCompat.getColor(ctx, R.color.text_primary)
        val secondary = ContextCompat.getColor(ctx, R.color.text_secondary)
        if (currentTab == 0) {
            btnTabSnaps.setBackgroundResource(R.drawable.bg_seg_active)
            btnTabSnaps.setTextColor(primary)
            btnTabLogs.background = null
            btnTabLogs.setTextColor(secondary)
        } else {
            btnTabLogs.setBackgroundResource(R.drawable.bg_seg_active)
            btnTabLogs.setTextColor(primary)
            btnTabSnaps.background = null
            btnTabSnaps.setTextColor(secondary)
        }
    }

    private fun refreshCurrentTab() {
        val ctx = context ?: return
        if (currentTab == 0) {
            val snaps = SnapshotStore.listSnapshots(ctx)
            rvVault.layoutManager = GridLayoutManager(ctx, 2)
            rvVault.adapter = SnapshotAdapter(
                items = snaps,
                onClick = { showSnapshotPreview(it) },
                onDelete = { confirmDeleteSnapshot(it) }
            )
            tvEmpty.text = getString(R.string.vault_empty_snaps)
            tvEmpty.visibility = if (snaps.isEmpty()) View.VISIBLE else View.GONE
            rvVault.visibility = if (snaps.isEmpty()) View.GONE else View.VISIBLE
        } else {
            val logs = chatLogStore.listLogs()
            rvVault.layoutManager = LinearLayoutManager(ctx)
            rvVault.adapter = ChatLogAdapter(
                items = logs,
                onClick = { showLogPreview(it) },
                onShare = { shareChatLog(it) },
                onDelete = { confirmDeleteLog(it) }
            )
            tvEmpty.text = getString(R.string.vault_empty_logs)
            tvEmpty.visibility = if (logs.isEmpty()) View.VISIBLE else View.GONE
            rvVault.visibility = if (logs.isEmpty()) View.GONE else View.VISIBLE
        }
    }

    private fun showSnapshotPreview(item: SnapshotItem) {
        val ctx = context ?: return
        val dp = ctx.resources.displayMetrics.density
        val dlg = Dialog(ctx, android.R.style.Theme_Black_NoTitleBar_Fullscreen)

        val root = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.parseColor("#E6090B10"))
        }

        val imgWrap = FrameLayout(ctx).apply {
            setOnClickListener { dlg.dismiss() }
        }
        val iv = ImageView(ctx).apply {
            scaleType = ImageView.ScaleType.FIT_CENTER
            setImageURI(item.uri)
            setOnClickListener { dlg.dismiss() }
        }
        imgWrap.addView(iv, FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.MATCH_PARENT
        ))
        root.addView(imgWrap, LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            0,
            1f
        ))

        val bar = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(ContextCompat.getColor(ctx, R.color.bg_surface))
            setPadding((12 * dp).toInt(), (8 * dp).toInt(), (10 * dp).toInt(), (8 * dp).toInt())
        }
        val title = TextView(ctx).apply {
            text = item.fileName
            typeface = Typeface.MONOSPACE
            textSize = 12f
            setTextColor(ContextCompat.getColor(ctx, R.color.text_primary))
            maxLines = 1
        }
        bar.addView(title, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))

        val btnShare = MaterialButton(ctx).apply {
            text = getString(R.string.action_share)
            textSize = 12f
            insetTop = 0
            insetBottom = 0
            setOnClickListener { shareSnapshot(item) }
        }
        val btnDel = MaterialButton(ctx, null, com.google.android.material.R.attr.materialButtonOutlinedStyle).apply {
            text = getString(R.string.action_delete)
            textSize = 12f
            insetTop = 0
            insetBottom = 0
            setTextColor(ContextCompat.getColor(ctx, R.color.danger_ink))
            setOnClickListener {
                dlg.dismiss()
                confirmDeleteSnapshot(item)
            }
        }
        val btnClose = ImageButton(ctx).apply {
            setImageResource(R.drawable.ic_close)
            setColorFilter(ContextCompat.getColor(ctx, R.color.text_secondary))
            setBackgroundResource(R.drawable.bg_rail_btn)
            val p = (7 * dp).toInt()
            setPadding(p, p, p, p)
            setOnClickListener { dlg.dismiss() }
        }

        val lpBtn = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.WRAP_CONTENT,
            (34 * dp).toInt()
        ).apply { marginStart = (6 * dp).toInt() }
        bar.addView(btnShare, lpBtn)
        bar.addView(btnDel, lpBtn)
        bar.addView(btnClose, LinearLayout.LayoutParams((34 * dp).toInt(), (34 * dp).toInt()).apply {
            marginStart = (4 * dp).toInt()
        })

        root.addView(bar, LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT
        ))

        dlg.setContentView(root)
        dlg.window?.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT)
        dlg.show()
    }

    private fun shareSnapshot(item: SnapshotItem) {
        val share = Intent(Intent.ACTION_SEND).apply {
            type = "image/png"
            putExtra(Intent.EXTRA_STREAM, item.uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(Intent.createChooser(share, item.fileName))
    }

    private fun confirmDeleteSnapshot(item: SnapshotItem) {
        val ctx = context ?: return
        MaterialAlertDialogBuilder(ctx)
            .setMessage(getString(R.string.confirm_delete, item.fileName))
            .setPositiveButton(R.string.action_delete) { _, _ ->
                if (SnapshotStore.deleteSnapshot(ctx, item.uri)) {
                    Toast.makeText(ctx, getString(R.string.toast_deleted, item.fileName), Toast.LENGTH_SHORT).show()
                    refreshCurrentTab()
                }
            }
            .setNegativeButton(R.string.action_cancel, null)
            .show()
    }

    private fun showLogPreview(item: ChatLogItem) {
        val ctx = context ?: return
        val text = chatLogStore.readLog(item.fileName) ?: return
        val scroll = ScrollView(ctx)
        val tv = TextView(ctx).apply {
            this.text = text
            typeface = Typeface.MONOSPACE
            textSize = 12f
            setTextColor(ContextCompat.getColor(ctx, R.color.text_primary))
            setPadding(32, 24, 32, 24)
            setTextIsSelectable(true)
        }
        scroll.addView(tv)
        MaterialAlertDialogBuilder(ctx)
            .setTitle(item.fileName)
            .setView(scroll)
            .setPositiveButton(R.string.action_copy) { _, _ ->
                val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                cm.setPrimaryClip(ClipData.newPlainText(item.fileName, text))
                Toast.makeText(ctx, R.string.toast_copied, Toast.LENGTH_SHORT).show()
            }
            .setNeutralButton(R.string.action_share) { _, _ -> shareChatLog(item) }
            .setNegativeButton(R.string.action_close, null)
            .show()
    }

    private fun shareChatLog(item: ChatLogItem) {
        val ctx = context ?: return
        val file = chatLogStore.getLogFile(item.fileName) ?: return
        val uri = FileProvider.getUriForFile(ctx, "${ctx.packageName}.fileprovider", file)
        val mime = if (item.format == "json") "application/json" else "text/plain"
        val share = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(Intent.createChooser(share, item.fileName))
    }

    private fun confirmDeleteLog(item: ChatLogItem) {
        val ctx = context ?: return
        MaterialAlertDialogBuilder(ctx)
            .setMessage(getString(R.string.confirm_delete, item.fileName))
            .setPositiveButton(R.string.action_delete) { _, _ ->
                if (chatLogStore.deleteLog(item.fileName)) {
                    Toast.makeText(ctx, getString(R.string.toast_deleted, item.fileName), Toast.LENGTH_SHORT).show()
                    refreshCurrentTab()
                }
            }
            .setNegativeButton(R.string.action_cancel, null)
            .show()
    }

    private class SnapshotAdapter(
        private val items: List<SnapshotItem>,
        private val onClick: (SnapshotItem) -> Unit,
        private val onDelete: (SnapshotItem) -> Unit
    ) : RecyclerView.Adapter<SnapshotAdapter.VH>() {
        class VH(v: View) : RecyclerView.ViewHolder(v) {
            val thumb: ImageView = v.findViewById(R.id.ivThumb)
            val name: TextView = v.findViewById(R.id.tvSnapName)
            val btnDel: ImageButton = v.findViewById(R.id.btnSnapDelete)
        }
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH =
            VH(LayoutInflater.from(parent.context).inflate(R.layout.item_snapshot, parent, false))
        override fun getItemCount(): Int = items.size
        override fun onBindViewHolder(holder: VH, position: Int) {
            val item = items[position]
            holder.thumb.setImageURI(item.uri)
            holder.name.text = item.fileName
            holder.thumb.setOnClickListener { onClick(item) }
            holder.btnDel.setOnClickListener { onDelete(item) }
        }
    }

    private class ChatLogAdapter(
        private val items: List<ChatLogItem>,
        private val onClick: (ChatLogItem) -> Unit,
        private val onShare: (ChatLogItem) -> Unit,
        private val onDelete: (ChatLogItem) -> Unit
    ) : RecyclerView.Adapter<ChatLogAdapter.VH>() {
        class VH(v: View) : RecyclerView.ViewHolder(v) {
            val fmt: TextView = v.findViewById(R.id.tvLogFormat)
            val name: TextView = v.findViewById(R.id.tvLogName)
            val meta: TextView = v.findViewById(R.id.tvLogMeta)
            val btnShare: ImageButton = v.findViewById(R.id.btnLogShare)
            val btnDel: ImageButton = v.findViewById(R.id.btnLogDelete)
        }
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH =
            VH(LayoutInflater.from(parent.context).inflate(R.layout.item_chat_log, parent, false))
        override fun getItemCount(): Int = items.size
        override fun onBindViewHolder(holder: VH, position: Int) {
            val item = items[position]
            holder.fmt.text = item.format.uppercase(Locale.US)
            holder.name.text = item.fileName
            holder.meta.text = "${fmtBytes(item.sizeBytes)} · ${item.modifiedText}"
            holder.itemView.setOnClickListener { onClick(item) }
            holder.btnShare.setOnClickListener { onShare(item) }
            holder.btnDel.setOnClickListener { onDelete(item) }
        }
    }

    companion object {
        private fun fmtBytes(bytes: Long): String {
            if (bytes < 1024) return "$bytes B"
            val kb = bytes / 1024.0
            if (kb < 1024) return String.format(Locale.US, "%.1f KB", kb)
            return String.format(Locale.US, "%.2f MB", kb / 1024.0)
        }
    }
}
