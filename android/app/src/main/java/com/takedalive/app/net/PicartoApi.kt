package com.takedalive.app.net

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.Request
import org.json.JSONObject
import java.net.URLEncoder
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class PicartoStatus(
    val channel: String,
    val online: Boolean,
    val streaming: Boolean,
    val title: String,
    val viewers: Long,
    val followers: Long,
    val avatar: String?,
    val thumbnail: String?,
    val lastLive: String?,
    val adult: Boolean,
    val hlsUrl: String?,
    val mp4Url: String?,
    val streamName: String?,
    val edgeOrigin: String?,
    val videoInfo: String?,
    val checkedAt: String
)

object PicartoApi {
    private fun nowHms(): String =
        SimpleDateFormat("HH:mm:ss", Locale.US).format(Date())

    private fun encodeUrl(value: String): String =
        URLEncoder.encode(value, "UTF-8").replace("+", "%20")

    suspend fun fetchStatus(rawChannel: String): PicartoStatus = withContext(Dispatchers.IO) {
        val channel = rawChannel.trim()
        val checkedAt = nowHms()
        var status = PicartoStatus(
            channel = channel,
            online = false,
            streaming = false,
            title = "",
            viewers = 0,
            followers = 0,
            avatar = null,
            thumbnail = null,
            lastLive = null,
            adult = false,
            hlsUrl = null,
            mp4Url = null,
            streamName = null,
            edgeOrigin = null,
            videoInfo = null,
            checkedAt = checkedAt
        )
        var lbBase: String? = null

        // 1) Primary ptvintern API
        val internUrl = "https://ptvintern.picarto.tv/api/channel/detail/${encodeUrl(channel)}"
        runCatching {
            val req = Request.Builder()
                .url(internUrl)
                .header("User-Agent", HttpClients.DESKTOP_UA)
                .header("Referer", "https://picarto.tv/")
                .build()
            HttpClients.shared.newCall(req).execute().use { resp ->
                if (resp.isSuccessful) {
                    val body = resp.body?.string().orEmpty()
                    val parsed = parseInternDetail(channel, checkedAt, body)
                    status = parsed.first
                    lbBase = parsed.second
                }
            }
        }

        // 2) Secondary v1 API for last_live / thumbnail / fallback
        val v1Url = "https://api.picarto.tv/api/v1/channel/name/${encodeUrl(channel)}"
        runCatching {
            val req = Request.Builder()
                .url(v1Url)
                .header("User-Agent", HttpClients.DESKTOP_UA)
                .build()
            HttpClients.shared.newCall(req).execute().use { resp ->
                if (resp.isSuccessful) {
                    val body = resp.body?.string().orEmpty()
                    status = mergeV1Channel(status, body)
                }
            }
        }

        // 3) Resolve MistServer stream sources when online
        if (status.online || status.streaming) {
            val lb = lbBase ?: "https://edge1-us-losangeles.picarto.tv"
            val streamName = status.streamName ?: "golive+${status.channel}"
            val jsonUrl = "$lb/stream/json_$streamName.js"
            runCatching {
                val req = Request.Builder()
                    .url(jsonUrl)
                    .header("User-Agent", HttpClients.DESKTOP_UA)
                    .header("Referer", "https://picarto.tv/")
                    .build()
                HttpClients.shared.newCall(req).execute().use { resp ->
                    if (resp.isSuccessful) {
                        val body = resp.body?.string().orEmpty()
                        status = mergeMistJson(status, body)
                    }
                }
            }

            val encodedName = encodeUrl(streamName)
            if (status.hlsUrl.isNullOrBlank()) {
                status = status.copy(hlsUrl = "$lb/stream/hls/$encodedName/index.m3u8")
            }
            if (status.mp4Url.isNullOrBlank()) {
                status = status.copy(mp4Url = "$lb/stream/$encodedName.mp4")
            }
        }

        status
    }

    fun parseInternDetail(
        fallbackChannel: String,
        checkedAt: String,
        jsonText: String
    ): Pair<PicartoStatus, String?> {
        val root = JSONObject(jsonText)
        val ch = root.optJSONObject("channel")
        val lb = root.optJSONObject("getLoadBalancerUrl")
        val ms = root.optJSONObject("getMultiStreams")

        var name = fallbackChannel
        var online = false
        var streaming = false
        var title = ""
        var viewers = 0L
        var followers = 0L
        var avatar: String? = null
        var adult = false

        if (ch != null) {
            name = ch.optString("name").ifBlank { fallbackChannel }
            online = ch.optBoolean("online", false)
            streaming = ch.optBoolean("streaming", online)
            title = ch.optString("title", "")
            viewers = ch.optLong("viewers", 0L)
            followers = ch.optLong("followers_count", 0L)
            avatar = ch.optString("avatar").takeIf { it.isNotBlank() && it != "null" }
            adult = ch.optBoolean("adult", false)
        }

        val edgeOrigin = lb?.optString("origin")?.takeIf { it.isNotBlank() && it != "null" }
        val lbBase = lb?.optString("url")
            ?.takeIf { it.isNotBlank() && it != "null" }
            ?.replace("http://", "https://")
            ?.trimEnd('/')

        var streamName: String? = null
        var thumbnail: String? = null
        val streams = ms?.optJSONArray("streams")
        if (streams != null && streams.length() > 0) {
            var chosen: JSONObject? = null
            for (i in 0 until streams.length()) {
                val item = streams.optJSONObject(i) ?: continue
                if (item.optString("name").equals(fallbackChannel, ignoreCase = true)) {
                    chosen = item
                    break
                }
            }
            if (chosen == null) chosen = streams.optJSONObject(0)
            if (chosen != null) {
                streamName = chosen.optString("stream_name").takeIf { it.isNotBlank() && it != "null" }
                thumbnail = chosen.optString("thumbnail_image").takeIf { it.isNotBlank() && it != "null" }
                if (chosen.optBoolean("online", false) || chosen.optBoolean("streaming", false)) {
                    online = true
                    streaming = true
                }
            }
        }

        val status = PicartoStatus(
            channel = name,
            online = online,
            streaming = streaming,
            title = title,
            viewers = viewers,
            followers = followers,
            avatar = avatar,
            thumbnail = thumbnail,
            lastLive = null,
            adult = adult,
            hlsUrl = null,
            mp4Url = null,
            streamName = streamName,
            edgeOrigin = edgeOrigin,
            videoInfo = null,
            checkedAt = checkedAt
        )
        return status to lbBase
    }

    fun mergeV1Channel(current: PicartoStatus, jsonText: String): PicartoStatus {
        val v1 = JSONObject(jsonText)
        val online = current.online || v1.optBoolean("online", false)
        val streaming = current.streaming || online
        val thumbs = v1.optJSONObject("thumbnails")
        val v1Thumb = thumbs?.optString("web_large")?.takeIf { it.isNotBlank() && it != "null" }
            ?: thumbs?.optString("web")?.takeIf { it.isNotBlank() && it != "null" }

        return current.copy(
            channel = v1.optString("name").takeIf { it.isNotBlank() && it != "null" } ?: current.channel,
            online = online,
            streaming = streaming,
            title = current.title.ifBlank { v1.optString("title", "") },
            viewers = if (current.viewers > 0) current.viewers else v1.optLong("viewers", 0L),
            followers = if (current.followers > 0) current.followers else v1.optLong("followers", 0L),
            avatar = current.avatar ?: v1.optString("avatar").takeIf { it.isNotBlank() && it != "null" },
            thumbnail = current.thumbnail ?: v1Thumb,
            lastLive = v1.optString("last_live").takeIf { it.isNotBlank() && it != "null" } ?: current.lastLive,
            adult = current.adult || v1.optBoolean("adult", false)
        )
    }

    fun mergeMistJson(current: PicartoStatus, jsonText: String): PicartoStatus {
        val mist = JSONObject(jsonText)
        var hlsUrl = current.hlsUrl
        var mp4Url = current.mp4Url
        val sources = mist.optJSONArray("source")
        if (sources != null) {
            for (i in 0 until sources.length()) {
                val src = sources.optJSONObject(i) ?: continue
                val mime = src.optString("type")
                val url = src.optString("url").takeIf { it.isNotBlank() && it != "null" } ?: continue
                if (mime.contains("mpegurl", ignoreCase = true) && hlsUrl.isNullOrBlank()) {
                    hlsUrl = url
                } else if (mime == "html5/video/mp4" && mp4Url.isNullOrBlank()) {
                    mp4Url = url
                }
            }
        }

        var videoInfo = current.videoInfo
        val tracks = mist.optJSONObject("meta")?.optJSONObject("tracks")
        if (tracks != null) {
            val parts = mutableListOf<String>()
            val keys = tracks.keys()
            while (keys.hasNext()) {
                val k = keys.next()
                val v = tracks.optJSONObject(k) ?: continue
                when (v.optString("type")) {
                    "video" -> {
                        val w = v.optLong("width", 0L)
                        val h = v.optLong("height", 0L)
                        val fpks = v.optLong("fpks", 0L)
                        val codec = v.optString("codec").ifBlank { "H264" }
                        if (w > 0 && h > 0) {
                            val fps = Math.round(fpks / 1000.0)
                            parts.add("$codec ${w}x$h ${fps}fps")
                        }
                    }
                    "audio" -> {
                        val codec = v.optString("codec").ifBlank { "AAC" }
                        val rate = v.optLong("rate", 48000L)
                        parts.add("$codec ${rate}Hz")
                    }
                }
            }
            if (parts.isNotEmpty()) {
                videoInfo = parts.joinToString(" / ")
            }
        }

        return current.copy(
            hlsUrl = hlsUrl,
            mp4Url = mp4Url,
            videoInfo = videoInfo
        )
    }
}
