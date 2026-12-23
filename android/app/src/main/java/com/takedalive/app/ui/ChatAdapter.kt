package com.takedalive.app.ui

import android.graphics.Color
import android.graphics.Typeface
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.text.style.StyleSpan
import android.text.style.TypefaceSpan
import android.view.LayoutInflater
import android.view.ViewGroup
import android.widget.TextView
import androidx.core.content.ContextCompat
import androidx.recyclerview.widget.DiffUtil
import androidx.recyclerview.widget.ListAdapter
import androidx.recyclerview.widget.RecyclerView
import com.takedalive.app.R
import com.takedalive.app.net.ChatMessage
import kotlin.math.abs

class ChatAdapter : ListAdapter<ChatMessage, ChatAdapter.VH>(DIFF) {
    var hostName: String = ""

    class VH(val tv: TextView) : RecyclerView.ViewHolder(tv)

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH {
        val tv = LayoutInflater.from(parent.context)
            .inflate(R.layout.item_chat_message, parent, false) as TextView
        return VH(tv)
    }

    override fun onBindViewHolder(holder: VH, position: Int) {
        val msg = getItem(position)
        val ctx = holder.tv.context
        val density = ctx.resources.displayMetrics.density

        val mutedColor = ContextCompat.getColor(ctx, R.color.text_muted)
        val primaryColor = ContextCompat.getColor(ctx, R.color.text_primary)
        val secondaryColor = ContextCompat.getColor(ctx, R.color.text_secondary)
        val accentColor = ContextCompat.getColor(ctx, R.color.accent)
        val accentInk = ContextCompat.getColor(ctx, R.color.accent_ink)
        val amberSoft = ContextCompat.getColor(ctx, R.color.amber_soft)
        val amberInk = ContextCompat.getColor(ctx, R.color.amber_ink)

        val sb = SpannableStringBuilder()
        fun appendStyled(text: String, vararg spans: Any) {
            val start = sb.length
            sb.append(text)
            val end = sb.length
            for (sp in spans) sb.setSpan(sp, start, end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }

        appendStyled(
            "${msg.timestamp}  ",
            ForegroundColorSpan(mutedColor),
            TypefaceSpan("monospace"),
            RelativeSizeSpan(0.84f)
        )

        when {
            msg.sysCode == "connected" -> {
                holder.tv.setBackgroundResource(R.drawable.bg_chat_row_sys)
                appendStyled("${ctx.getString(R.string.chat_sys_user)}: ", ForegroundColorSpan(accentInk), StyleSpan(Typeface.BOLD))
                appendStyled(ctx.getString(R.string.chat_sys_connected, msg.sysArg.orEmpty()), ForegroundColorSpan(secondaryColor))
            }
            msg.sysCode == "admin_notice" -> {
                holder.tv.setBackgroundResource(R.drawable.bg_chat_row_sys)
                appendStyled("${ctx.getString(R.string.chat_admin_notice)}: ", ForegroundColorSpan(accentInk), StyleSpan(Typeface.BOLD))
                appendStyled(msg.text, ForegroundColorSpan(secondaryColor))
            }
            msg.isSystem -> {
                holder.tv.setBackgroundResource(R.drawable.bg_chat_row_sys)
                appendStyled("${msg.userName}: ", ForegroundColorSpan(accentInk), StyleSpan(Typeface.BOLD))
                appendStyled(msg.text, ForegroundColorSpan(secondaryColor))
            }
            else -> {
                val isHost = !msg.anonymous && hostName.isNotBlank() && msg.userName == hostName
                if (isHost) {
                    holder.tv.setBackgroundResource(R.drawable.bg_chat_row_host)
                } else {
                    holder.tv.setBackgroundColor(Color.TRANSPARENT)
                }

                if (isHost) {
                    val span = RoundedBadgeSpan(
                        bgColor = accentColor,
                        fgColor = Color.WHITE,
                        radiusPx = 5f * density,
                        hPadPx = 6f * density,
                        vPadPx = 1.5f * density
                    )
                    appendStyled(ctx.getString(R.string.chat_host_badge), span)
                    sb.append(" ")
                } else if (msg.anonymous) {
                    val span = RoundedBadgeSpan(
                        bgColor = amberSoft,
                        fgColor = amberInk,
                        radiusPx = 5f * density,
                        hPadPx = 6f * density,
                        vPadPx = 1.5f * density
                    )
                    appendStyled(ctx.getString(R.string.chat_anon_badge), span)
                    sb.append(" ")
                }

                if (!(msg.anonymous && msg.userName.isBlank())) {
                    val displayName = msg.userName.ifBlank { ctx.getString(R.string.chat_anon) }
                    appendStyled("$displayName ", ForegroundColorSpan(authorColor(displayName)), StyleSpan(Typeface.BOLD))
                }
                appendStyled(msg.text, ForegroundColorSpan(primaryColor))
            }
        }

        holder.tv.text = sb
    }

    private fun authorColor(name: String): Int {
        var h = 0
        for (ch in name) h = ((h shl 5) - h + ch.code)
        return PALETTE[abs(h) % PALETTE.size]
    }

    companion object {
        private val PALETTE = intArrayOf(
            Color.parseColor("#0284C7"),
            Color.parseColor("#DB2777"),
            Color.parseColor("#7C3AED"),
            Color.parseColor("#059669"),
            Color.parseColor("#D97706"),
            Color.parseColor("#2563EB"),
            Color.parseColor("#E11D48")
        )

        private val DIFF = object : DiffUtil.ItemCallback<ChatMessage>() {
            override fun areItemsTheSame(oldItem: ChatMessage, newItem: ChatMessage): Boolean =
                oldItem.id == newItem.id

            override fun areContentsTheSame(oldItem: ChatMessage, newItem: ChatMessage): Boolean =
                oldItem == newItem
        }
    }
}
