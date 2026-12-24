package com.takedalive.app.data

import android.content.Context
import android.content.SharedPreferences
import com.takedalive.app.net.ChatTranslator

class AppPrefs(context: Context) {
    private val prefs: SharedPreferences =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    var picartoChannel: String
        get() = prefs.getString(KEY_PICARTO_CHANNEL, DEFAULT_CHANNEL).orEmpty().ifBlank { DEFAULT_CHANNEL }
        set(value) = prefs.edit().putString(KEY_PICARTO_CHANNEL, value.trim().ifBlank { DEFAULT_CHANNEL }).apply()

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

    var translateApiUrl: String
        get() = prefs.getString(KEY_TRANSLATE_API_URL, ChatTranslator.DEFAULT_ENDPOINT)
            .orEmpty().trim().ifBlank { ChatTranslator.DEFAULT_ENDPOINT }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_API_URL, value.trim().ifBlank { ChatTranslator.DEFAULT_ENDPOINT })
            .apply()

    var translateModel: String
        get() = prefs.getString(KEY_TRANSLATE_MODEL, ChatTranslator.DEFAULT_MODEL)
            .orEmpty().trim().ifBlank { ChatTranslator.DEFAULT_MODEL }
        set(value) = prefs.edit()
            .putString(KEY_TRANSLATE_MODEL, value.trim().ifBlank { ChatTranslator.DEFAULT_MODEL })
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

    var chatNick: String
        get() = prefs.getString(KEY_CHAT_NICK, "").orEmpty()
        set(value) = prefs.edit().putString(KEY_CHAT_NICK, value.trim()).apply()

    companion object {
        private const val PREFS_NAME = "takedalive_prefs"
        private const val KEY_PICARTO_CHANNEL = "picarto_channel"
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
        private const val KEY_TRANSLATE_API_URL = "translate_api_url"
        private const val KEY_TRANSLATE_MODEL = "translate_model"
        private const val KEY_TRANSLATE_API_KEY = "translate_api_key"
        private const val KEY_LEGACY_ZHIPU_API_KEY = "zhipu_api_key"
        private const val KEY_THEME_MODE = "theme_mode"
        private const val KEY_UI_LANG = "ui_lang"
        private const val KEY_CHAT_ANON = "chat_anonymous"
        private const val KEY_CHAT_NICK = "chat_nick"

        const val DEFAULT_CHANNEL = "TakedaHiromitu01"
        const val DEFAULT_DOMAIN = "https://guangdongvideo.com"
        const val DEFAULT_ROOM = "63167738"
    }
}
