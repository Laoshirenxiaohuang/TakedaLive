package com.takedalive.app.net

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.withContext
import okhttp3.Request
import org.json.JSONObject
import java.net.URLEncoder
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

data class EdgeProbeResult(
    val edge: String,
    val ok: Boolean,
    val latencyMs: Long?
)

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
    val checkedAt: String,
    val edgeLatencyMs: Long? = null
)

object PicartoApi {
    const val EDGE_AUTO = "auto"
    val KNOWN_EDGES = listOf(
        "edge1-us-losangeles",
        "edge1-us-newyork",
        "edge1-us-miami",
        "edge1-us-dallas",
        "edge1-eu-west"
    )
    private const val EDGE_CACHE_TTL_MS = 5 * 60 * 1000L
    private val edgeCache = ConcurrentHashMap<String, Triple<String, Long, Long>>()

    fun clearEdgeCache() {
        edgeCache.clear()
    }

    fun normalizeEdge(raw: String): String {
        var s = raw.trim().lowercase(Locale.US)
        if (s.startsWith("https://")) s = s.removePrefix("https://")
        else if (s.startsWith("http://")) s = s.removePrefix("http://")
        s = s.substringBefore("/")
        s = s.removeSuffix(".picarto.tv")
        return if (KNOWN_EDGES.contains(s)) s else EDGE_AUTO
    }

    fun edgeBaseUrl(edge: String): String = "https://$edge.picarto.tv"

    private fun nowHms(): String =
        SimpleDateFormat("HH:mm:ss", Locale.US).format(Date())

    private fun encodeUrl(value: String): String =
        URLEncoder.encode(value, "UTF-8").replace("+", "%20")

    private fun fetchMistJson(edgeBase: String, streamName: String): Pair<String, Long>? = runCatching {
        val url = "${edgeBase.trimEnd('/')}/stream/json_$streamName.js"
        val start = System.currentTimeMillis()
        val req = Request.Builder()
            .url(url)
            .header("User-Agent", HttpClients.DESKTOP_UA)
            .header("Referer", "https://picarto.tv/")
            .build()
        HttpClients.probe.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return null
            val body = resp.body?.string().orEmpty()
            val sources = JSONObject(body).optJSONArray("source")
            if (sources == null || sources.length() == 0) return null
            body to (System.currentTimeMillis() - start)
        }
    }.getOrNull()

    suspend fun probeEdges(streamName: String): List<EdgeProbeResult> = withContext(Dispatchers.IO) {
        coroutineScope {
            KNOWN_EDGES.map { edge ->
                async {
                    val res = fetchMistJson(edgeBaseUrl(edge), streamName)
                    if (res != null) EdgeProbeResult(edge, true, res.second)
                    else EdgeProbeResult(edge, false, null)
                }
            }.awaitAll().sortedWith(compareBy<EdgeProbeResult> { if (it.ok) 0 else 1 }.thenBy { it.latencyMs ?: Long.MAX_VALUE })
        }
    }

    suspend fun fetchStatus(rawChannel: String, preferredEdge: String = EDGE_AUTO): PicartoStatus = withContext(Dispatchers.IO) {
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

        // 3) Resolve MistServer stream sources when online (with multi-edge auto selection)
        if (status.online || status.streaming) {
            val defaultLb = lbBase ?: "https://edge1-us-losangeles.picarto.tv"
            val streamName = status.streamName ?: "golive+${status.channel}"
            val pref = normalizeEdge(preferredEdge)
            val chKey = status.channel.lowercase(Locale.US)
            var chosenBase = defaultLb
            var chosenBody: String? = null

            if (pref != EDGE_AUTO) {
                val pBase = edgeBaseUrl(pref)
                val res = fetchMistJson(pBase, streamName)
                if (res != null) {
                    chosenBase = pBase
                    chosenBody = res.first
                    status = status.copy(edgeOrigin = pref, edgeLatencyMs = res.second)
                } else {
                    fetchMistJson(defaultLb, streamName)?.let {
                        chosenBody = it.first
                        status = status.copy(edgeLatencyMs = it.second)
                    }
                }
            } else {
                val now = System.currentTimeMillis()
                val cached = edgeCache[chKey]?.takeIf { now - it.third < EDGE_CACHE_TTL_MS }
                if (cached != null) {
                    val cBase = edgeBaseUrl(cached.first)
                    fetchMistJson(cBase, streamName)?.let {
                        chosenBase = cBase
                        chosenBody = it.first
                        status = status.copy(edgeOrigin = cached.first, edgeLatencyMs = it.second)
                        edgeCache[chKey] = Triple(cached.first, it.second, now)
                    }
                }
                if (chosenBody == null) {
                    val best = coroutineScope {
                        KNOWN_EDGES.map { edge ->
                            async {
                                val base = edgeBaseUrl(edge)
                                fetchMistJson(base, streamName)?.let { (b, ms) -> Triple(edge, b, ms) }
                            }
                        }.awaitAll().filterNotNull().minByOrNull { it.third }
                    }
                    if (best != null) {
                        chosenBase = edgeBaseUrl(best.first)
                        chosenBody = best.second
                        status = status.copy(edgeOrigin = best.first, edgeLatencyMs = best.third)
                        edgeCache[chKey] = Triple(best.first, best.third, System.currentTimeMillis())
                    } else {
                        fetchMistJson(defaultLb, streamName)?.let {
                            chosenBody = it.first
                            status = status.copy(edgeLatencyMs = it.second)
                        }
                    }
                }
            }

            chosenBody?.let {
                status = mergeMistJson(status, it)
            }

            val encodedName = encodeUrl(streamName)
            if (status.hlsUrl.isNullOrBlank()) {
                status = status.copy(hlsUrl = "$chosenBase/stream/hls/$encodedName/index.m3u8")
            }
            if (status.mp4Url.isNullOrBlank()) {
                status = status.copy(mp4Url = "$chosenBase/stream/$encodedName.mp4")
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
