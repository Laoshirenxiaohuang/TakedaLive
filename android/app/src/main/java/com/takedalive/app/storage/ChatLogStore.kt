package com.takedalive.app.storage

import android.content.Context
import android.os.Environment
import com.takedalive.app.net.ChatMessage
import com.takedalive.app.net.Fc2ChatClient
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class ChatLogItem(
    val fileName: String,
    val format: String,
    val sizeBytes: Long,
    val modifiedText: String,
    val modifiedMs: Long
)

class ChatLogStore(val dir: File) {
    private val writeLock = Any()

    constructor(context: Context) : this(
        File(
            context.getExternalFilesDir(Environment.DIRECTORY_DOCUMENTS) ?: context.filesDir,
            "chat_logs"
        )
    )

    fun appendAutoLog(roomId: String, msg: ChatMessage): Result<File> = runCatching {
        synchronized(writeLock) {
            if (!dir.exists()) dir.mkdirs()
            val ymd = SimpleDateFormat("yyyyMMdd", Locale.US).format(Date())
            val ymdDash = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
            val file = File(dir, "fc2_${Fc2ChatClient.sanitizeRoomSlug(roomId)}_${ymd}_auto.txt")
            val isNew = !file.exists() || file.length() == 0L
            FileOutputStream(file, true).bufferedWriter(Charsets.UTF_8).use { writer ->
                if (isNew) {
                    writer.write("# TakedaLive FC2 Chat Auto-Log | Room: $roomId | Date: $ymdDash\n")
                }
                writer.write(Fc2ChatClient.formatChatLine(msg))
                writer.write("\n")
                writer.flush()
            }
            file
        }
    }

    fun exportHistory(
        roomId: String,
        roomTitle: String,
        domain: String,
        messages: List<ChatMessage>,
        format: String = "txt"
    ): Result<ChatLogItem> = runCatching {
        val archivable = messages.filter { Fc2ChatClient.isArchivableMessage(it) }
        if (archivable.isEmpty()) {
            throw IllegalStateException("CHAT_HISTORY_EMPTY")
        }
        val fmt = if (format.equals("json", ignoreCase = true)) "json" else "txt"
        val tsFile = SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US).format(Date())
        val exportedAt = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date())
        val fileName = "fc2_${Fc2ChatClient.sanitizeRoomSlug(roomId)}_${tsFile}.$fmt"

        val content = if (fmt == "json") {
            val arr = JSONArray()
            for (m in archivable) {
                arr.put(
                    JSONObject()
                        .put("id", m.id)
                        .put("timestamp", m.timestamp)
                        .put("user_name", m.userName)
                        .put("text", m.text)
                        .put("anonymous", m.anonymous)
                        .put("is_system", m.isSystem)
                        .put("color", m.color)
                        .put("size", m.size)
                        .put("sys_code", m.sysCode ?: JSONObject.NULL)
                )
            }
            JSONObject()
                .put("room_id", roomId)
                .put("domain", domain)
                .put("room_title", roomTitle)
                .put("exported_at", exportedAt)
                .put("count", archivable.size)
                .put("messages", arr)
                .toString(2)
        } else {
            val sb = StringBuilder()
            val cleanTitle = roomTitle.replace('\r', ' ').replace('\n', ' ')
            sb.append("# TakedaLive FC2 Chat Archive\n")
            sb.append("# Room: $roomId | Title: $cleanTitle | Exported: $exportedAt | Count: ${archivable.size}\n\n")
            for (m in archivable) {
                sb.append(Fc2ChatClient.formatChatLine(m)).append('\n')
            }
            sb.toString()
        }

        synchronized(writeLock) {
            if (!dir.exists()) dir.mkdirs()
            val file = File(dir, fileName)
            file.writeText(content, Charsets.UTF_8)
            val mod = file.lastModified()
            ChatLogItem(
                fileName = file.name,
                format = fmt,
                sizeBytes = file.length(),
                modifiedText = fmtDateTime(mod),
                modifiedMs = mod
            )
        }
    }

    fun listLogs(): List<ChatLogItem> {
        if (!dir.exists()) return emptyList()
        val files = dir.listFiles() ?: return emptyList()
        return files
            .filter { it.isFile }
            .mapNotNull { f ->
                val ext = f.extension.lowercase(Locale.US)
                if (ext != "txt" && ext != "json") return@mapNotNull null
                val mod = f.lastModified()
                ChatLogItem(
                    fileName = f.name,
                    format = ext,
                    sizeBytes = f.length(),
                    modifiedText = fmtDateTime(mod),
                    modifiedMs = mod
                )
            }
            .sortedWith(compareByDescending<ChatLogItem> { it.modifiedMs }.thenByDescending { it.fileName })
    }

    fun readLog(fileName: String): String? {
        val file = safeFile(fileName) ?: return null
        return if (file.isFile) file.readText(Charsets.UTF_8) else null
    }

    fun getLogFile(fileName: String): File? {
        val file = safeFile(fileName) ?: return null
        return if (file.isFile) file else null
    }

    fun deleteLog(fileName: String): Boolean {
        val file = safeFile(fileName) ?: return false
        return if (file.isFile) file.delete() else false
    }

    private fun safeFile(fileName: String): File? {
        if (fileName.contains("..") || fileName.contains('/') || fileName.contains('\\')) return null
        return File(dir, fileName)
    }

    private fun fmtDateTime(ms: Long): String =
        SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date(ms))
}
