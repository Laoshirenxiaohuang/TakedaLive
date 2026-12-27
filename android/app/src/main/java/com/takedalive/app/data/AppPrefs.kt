package com.takedalive.app.data

import android.content.Context
import android.content.SharedPreferences
import com.takedalive.app.net.ChatTranslator
import org.json.JSONArray
import org.json.JSONObject

data class ChannelBookmark(
    val name: String,
    val picartoChannel: String,
    val fc2RoomId: String
)

class AppPrefs(context: Context) {
    private val prefs: SharedPreferences =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    var picartoChannel: String
        get() = prefs.getString(KEY_PICARTO_CHANNEL, DEFAULT_CHANNEL).orEmpty().ifBlank { DEFAULT_CHANNEL }
        set(value) = prefs.edit().putString(KEY_PICARTO_CHANNEL, value.trim().ifBlank { DEFAULT_CHANNEL }).apply()

    var preferredEdge: String
        get() = com.takedalive.app.net.PicartoApi.normalizeEdge(
            prefs.getString(KEY_PREFERRED_EDGE, com.takedalive.app.net.PicartoApi.EDGE_AUTO).orEmpty()
        )
        set(value) = prefs.edit()
            .putString(KEY_PREFERRED_EDGE, com.takedalive.app.net.PicartoApi.normalizeEdge(value))
            .apply()

    var fc2Domain: String
        get() = prefs.getString(KEY_FC2_DOMAIN, DEFAULT_DOMAIN).orEmpty().ifBlank { DEFAULT_DOMAIN }
        set(value) = prefs.edit().putString(KEY_FC2_DOMAIN, value.trim().trimEnd('/').ifBlank { DEFAULT_DOMAIN }).apply()

    var fc2RoomId: String
        get() = prefs.getString(KEY_FC2_ROOM_ID, DEFAULT_ROOM).orEmpty().ifBlank { DEFAULT_ROOM }
        set(value) = prefs.edit().putString(KEY_FC2_ROOM_ID, value.trim().ifBlank { DEFAULT_ROOM }).apply()

    var playbackMode: String
        get() = if (prefs.getString(KEY_PLAYBACK_MODE, "hls") == "mp4") "mp4" else "hls"
        set(value) = prefs.edit().putString(KEY_PLAYBACK_MODE, if (value == "mp4") "mp4" else "hls").apply()

    var autoSaveChat: Boolean
        get() = prefs.getBoolean(KEY_AUTO_SAVE_CHAT, true)
        set(value) = prefs.edit().putBoolean(KEY_AUTO_SAVE_CHAT, value).apply()

    var notifyOnLive: Boolean
        get() = prefs.getBoolean(KEY_NOTIFY_ON_LIVE, true)
        set(value) = prefs.edit().putBoolean(KEY_NOTIFY_ON_LIVE, value).apply()

    var backgroundMonitor: Boolean
        get() = prefs.getBoolean(KEY_BACKGROUND_MONITOR, true)
        set(value) = prefs.edit().putBoolean(KEY_BACKGROUND_MONITOR, value).apply()

    var hostMsgSound: Boolean
        get() = prefs.getBoolean(KEY_HOST_MSG_SOUND, true)
        set(value) = prefs.edit().putBoolean(KEY_HOST_MSG_SOUND, value).apply()

    var weakNetworkMode: Boolean
        get() = prefs.getBoolean(KEY_WEAK_NETWORK_MODE, true)
        set(value) = prefs.edit().putBoolean(KEY_WEAK_NETWORK_MODE, value).apply()

    var autoCheckUpdate: Boolean
        get() = prefs.getBoolean(KEY_AUTO_CHECK_UPDATE, true)
        set(value) = prefs.edit().putBoolean(KEY_AUTO_CHECK_UPDATE, value).apply()

    var landscapeDanmaku: Boolean
        get() = prefs.getBoolean(KEY_LANDSCAPE_DANMAKU, true)
        set(value) = prefs.edit().putBoolean(KEY_LANDSCAPE_DANMAKU, value).apply()

    var backgroundAudio: Boolean
        get() = prefs.getBoolean(KEY_BACKGROUND_AUDIO, false)
        set(value) = prefs.edit().putBoolean(KEY_BACKGROUND_AUDIO, value).apply()

    var monitorIntervalSec: Int
        get() = when (val v = prefs.getInt(KEY_MONITOR_INTERVAL_SEC, 15)) {
            30, 60 -> v
            else -> 15
        }
        set(value) {
            val norm = if (value == 30 || value == 60) value else 15
            prefs.edit().putInt(KEY_MONITOR_INTERVAL_SEC, norm).apply()
        }

    var translateEngine: String
        get() {
            val saved = prefs.getString(KEY_TRANSLATE_ENGINE, null)
            if (saved != null) return ChatTranslator.normalizeEngine(saved)
            return if (translateApiKey.isNotBlank()) ChatTranslator.ENGINE_AI else ChatTranslator.ENGINE_GOOGLE
        }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_ENGINE, ChatTranslator.normalizeEngine(value))
            .apply()

    var translateApiFormat: String
        get() = ChatTranslator.normalizeApiFormat(
            prefs.getString(KEY_TRANSLATE_API_FORMAT, ChatTranslator.FORMAT_OPENAI).orEmpty()
        )
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_API_FORMAT, ChatTranslator.normalizeApiFormat(value))
            .apply()

    var translateApiUrl: String
        get() = prefs.getString(KEY_TRANSLATE_API_URL, ChatTranslator.DEFAULT_ENDPOINT)
            .orEmpty().trim().ifBlank { ChatTranslator.defaultUrlForFormat(translateApiFormat) }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_API_URL, value.trim().ifBlank { ChatTranslator.defaultUrlForFormat(translateApiFormat) })
            .apply()

    var translateModel: String
        get() = prefs.getString(KEY_TRANSLATE_MODEL, ChatTranslator.DEFAULT_MODEL)
            .orEmpty().trim().ifBlank { ChatTranslator.defaultModelForFormat(translateApiFormat) }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_MODEL, value.trim().ifBlank { ChatTranslator.defaultModelForFormat(translateApiFormat) })
            .apply()

    var translateApiKey: String
        get() {
            val saved = prefs.getString(KEY_TRANSLATE_API_KEY, null)
            if (saved != null) return saved.trim()
            return prefs.getString(KEY_LEGACY_ZHIPU_API_KEY, "").orEmpty().trim()
        }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_API_KEY, value.trim())
            .remove(KEY_LEGACY_ZHIPU_API_KEY)
            .apply()

    var themeMode: String
        get() = if (prefs.getString(KEY_THEME_MODE, "light") == "dark") "dark" else "light"
        set(value) {
            prefs.edit().putString(KEY_THEME_MODE, if (value == "dark") "dark" else "light").commit()
        }

    var uiLang: String
        get() = if (prefs.getString(KEY_UI_LANG, "zh") == "en") "en" else "zh"
        set(value) {
            prefs.edit().putString(KEY_UI_LANG, if (value == "en") "en" else "zh").commit()
        }

    var chatAnonymous: Boolean
        get() = prefs.getBoolean(KEY_CHAT_ANON, true)
        set(value) = prefs.edit().putBoolean(KEY_CHAT_ANON, value).apply()

    var autoTranslateHost: Boolean
        get() = prefs.getBoolean(KEY_AUTO_TRANSLATE_HOST, false)
        set(value) = prefs.edit().putBoolean(KEY_AUTO_TRANSLATE_HOST, value).apply()

    var bookmarks: List<ChannelBookmark>
        get() {
            val raw = prefs.getString(KEY_BOOKMARKS, null).orEmpty()
            if (raw.isBlank()) return emptyList()
            return runCatching {
                val arr = JSONArray(raw)
                val out = mutableListOf<ChannelBookmark>()
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    val ch = o.optString("picarto_channel").trim()
                    if (ch.isEmpty()) continue
                    val room = o.optString("fc2_room_id").trim()
                    val name = o.optString("name").trim().ifBlank { ch }
                    out.add(ChannelBookmark(name, ch, room))
                }
                out
            }.getOrDefault(emptyList())
        }
        set(value) {
            val arr = JSONArray()
            value.take(20).forEach { b ->
                val ch = b.picartoChannel.trim()
                if (ch.isNotEmpty()) {
                    arr.put(
                        JSONObject()
                            .put("name", b.name.trim().ifBlank { ch })
                            .put("picarto_channel", ch)
                            .put("fc2_room_id", b.fc2RoomId.trim())
                    )
                }
            }
            prefs.edit().putString(KEY_BOOKMARKS, arr.toString()).apply()
        }

    var chatNick: String
        get() = prefs.getString(KEY_CHAT_NICK, "").orEmpty()
        set(value) = prefs.edit().putString(KEY_CHAT_NICK, value.trim()).apply()

    companion object {
        private const val PREFS_NAME = "takedalive_prefs"
        private const val KEY_PICARTO_CHANNEL = "picarto_channel"
        private const val KEY_PREFERRED_EDGE = "preferred_edge"
        private const val KEY_FC2_DOMAIN = "fc2_domain"
        private const val KEY_FC2_ROOM_ID = "fc2_room_id"
        private const val KEY_PLAYBACK_MODE = "playback_mode"
        private const val KEY_AUTO_SAVE_CHAT = "auto_save_chat"
        private const val KEY_NOTIFY_ON_LIVE = "notify_on_live"
        private const val KEY_BACKGROUND_MONITOR = "background_monitor"
        private const val KEY_HOST_MSG_SOUND = "host_msg_sound"
        private const val KEY_WEAK_NETWORK_MODE = "weak_network_mode"
        private const val KEY_AUTO_CHECK_UPDATE = "auto_check_update"
        private const val KEY_LANDSCAPE_DANMAKU = "landscape_danmaku"
        private const val KEY_BACKGROUND_AUDIO = "background_audio"
        private const val KEY_MONITOR_INTERVAL_SEC = "monitor_interval_sec"
        private const val KEY_TRANSLATE_ENGINE = "translate_engine"
        private const val KEY_TRANSLATE_API_FORMAT = "translate_api_format"
        private const val KEY_TRANSLATE_API_URL = "translate_api_url"
        private const val KEY_TRANSLATE_MODEL = "translate_model"
        private const val KEY_TRANSLATE_API_KEY = "translate_api_key"
        private const val KEY_LEGACY_ZHIPU_API_KEY = "zhipu_api_key"
        private const val KEY_THEME_MODE = "theme_mode"
        private const val KEY_UI_LANG = "ui_lang"
        private const val KEY_CHAT_ANON = "chat_anonymous"
        private const val KEY_CHAT_NICK = "chat_nick"
        private const val KEY_AUTO_TRANSLATE_HOST = "auto_translate_host"
        private const val KEY_BOOKMARKS = "channel_bookmarks"

        const val DEFAULT_CHANNEL = "TakedaHiromitu01"
        const val DEFAULT_DOMAIN = "https://guangdongvideo.com"
        const val DEFAULT_ROOM = "63167738"
    }
}
