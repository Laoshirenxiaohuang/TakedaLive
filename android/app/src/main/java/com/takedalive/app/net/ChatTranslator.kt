package com.takedalive.app.net

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import java.net.URI
import java.util.LinkedHashMap
import java.util.Locale

object ChatTranslator {
    const val DEFAULT_ENDPOINT = "https://open.bigmodel.cn/api/paas/v4/chat/completions"
    const val DEFAULT_MODEL = "glm-4.7-flash"
    private const val MAX_CACHE = 500
    private val JSON_MEDIA = "application/json; charset=utf-8".toMediaType()

    const val BUILTIN_PROMPT_ZH =
        "你是专业且熟悉画师直播间语境的实时翻译引擎。请将用户发来的聊天室消息自然、准确地翻译成简体中文。" +
            "正确理解日文/英文绘画与直播常用语（如 ラクガキ=涂鸦摸鱼、配信=直播、お疲れ様=辛苦了、草/www=好笑/哈哈、8888=鼓掌、神絵師=触手/大神画师、初見=第一次来看），" +
            "保留原句语气、表情符号与人名。只输出译文，不要输出解释、前缀、拼音或多余引号。"

    const val BUILTIN_PROMPT_EN =
        "You are a real-time translator specialized in artist livestream chatrooms. Translate the user's chat message into concise, natural English. " +
            "Accurately render Japanese/Chinese drawing and streaming slang (e.g., ラクガキ=doodle/sketching, 配信=stream, お疲れ様=good work/thanks for streaming, 草/www=lol, 8888=applause, 神絵師=amazing artist, 初見=first-time viewer). " +
            "Preserve tone, emoticons, and names. Output only the translation with no explanations, prefixes, or surrounding quotes."

    const val BUILTIN_PROMPT_JA =
        "あなたは絵師のライブ配信チャットに詳しいリアルタイム翻訳エンジンです。入力されたコメント（中国語・英語など）を、" +
            "日本の配信チャットで自然で簡潔な日本語に翻訳してください。丁寧で親しみやすいトーンと顔文字・人名を保ち、" +
            "説明・前置き・余計な引用符を付けず翻訳文のみを出力してください。"

    fun normalizeTargetLang(raw: String): String {
        val lower = raw.trim().lowercase(Locale.US)
        return when {
            lower == "ja" || lower == "jp" -> "ja"
            lower == "en" -> "en"
            else -> "zh"
        }
    }

    private val cacheLock = Any()
    private val cache = object : LinkedHashMap<String, String>(64, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, String>?): Boolean =
            size > MAX_CACHE
    }

    fun clearCache() {
        synchronized(cacheLock) { cache.clear() }
    }

    fun getCached(endpoint: String, model: String, targetLang: String, text: String): String? {
        val lang = normalizeTargetLang(targetLang)
        val key = "$endpoint|$model|$lang|${text.trim()}"
        synchronized(cacheLock) { return cache[key] }
    }

    fun putCached(endpoint: String, model: String, targetLang: String, text: String, translated: String) {
        val lang = normalizeTargetLang(targetLang)
        val key = "$endpoint|$model|$lang|${text.trim()}"
        synchronized(cacheLock) { cache[key] = translated }
    }

    fun normalizeApiUrl(raw: String): Result<String> = runCatching {
        val trimmed = raw.trim().trimEnd('/')
        if (trimmed.isEmpty()) return@runCatching DEFAULT_ENDPOINT
        val lowerScheme = trimmed.lowercase(Locale.US)
        if (!lowerScheme.startsWith("http://") && !lowerScheme.startsWith("https://")) {
            throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        }
        val uri = URI(trimmed)
        if (uri.host.isNullOrBlank()) throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        val path = (uri.rawPath ?: "").trimEnd('/')
        val lowerPath = path.lowercase(Locale.US)
        val finalPath = when {
            lowerPath.endsWith("/chat/completions") -> path
            path.isEmpty() -> "/v1/chat/completions"
            lowerPath.endsWith("/v1") ||
                lowerPath.endsWith("/v4") ||
                lowerPath.endsWith("/paas/v4") ||
                lowerPath.endsWith("/openai") -> "$path/chat/completions"
            else -> path
        }
        val portPart = if (uri.port != -1) ":${uri.port}" else ""
        val queryPart = if (!uri.rawQuery.isNullOrBlank()) "?${uri.rawQuery}" else ""
        "${uri.scheme}://${uri.host}$portPart$finalPath$queryPart"
    }

    fun isLocalEndpoint(endpoint: String): Boolean {
        val host = runCatching { URI(endpoint).host?.trim('[', ']')?.lowercase(Locale.US) }.getOrNull() ?: return false
        return host == "localhost" ||
            host == "127.0.0.1" ||
            host == "::1" ||
            host.startsWith("192.168.") ||
            host.startsWith("10.")
    }

    private fun shouldDisableZhipuThinking(endpoint: String, model: String): Boolean {
        val ep = endpoint.lowercase(Locale.US)
        val m = model.lowercase(Locale.US)
        return ep.contains("bigmodel.cn") ||
            m.startsWith("glm-4.5") ||
            m.startsWith("glm-4.6") ||
            m.startsWith("glm-4.7")
    }

    fun buildPayload(endpoint: String, model: String, text: String, targetLang: String): JSONObject {
        val sysPrompt = when (normalizeTargetLang(targetLang)) {
            "ja" -> BUILTIN_PROMPT_JA
            "en" -> BUILTIN_PROMPT_EN
            else -> BUILTIN_PROMPT_ZH
        }
        val messages = JSONArray()
            .put(JSONObject().put("role", "system").put("content", sysPrompt))
            .put(JSONObject().put("role", "user").put("content", text))
        val obj = JSONObject()
            .put("model", model)
            .put("messages", messages)
            .put("temperature", 0.2)
            .put("max_tokens", 256)
        if (shouldDisableZhipuThinking(endpoint, model)) {
            obj.put("thinking", JSONObject().put("type", "disabled"))
        }
        return obj
    }

    private fun stripThinkTags(raw: String): String {
        var out = raw
        while (true) {
            val lower = out.lowercase(Locale.US)
            val start = lower.indexOf("<think>")
            if (start < 0) break
            val relEnd = lower.indexOf("</think>", start)
            if (relEnd >= 0) {
                out = out.removeRange(start, relEnd + "</think>".length)
            } else {
                out = out.substring(0, start)
                break
            }
        }
        return out
    }

    fun parseResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        if (root.has("error")) {
            val code = root.optJSONObject("error")?.optString("code").orEmpty()
            throw IllegalStateException(mapErrorCode(code, 400))
        }
        val choices = root.optJSONArray("choices")
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val first = choices.optJSONObject(0)
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val raw = first.optJSONObject("message")?.optString("content")?.ifBlank { null }
            ?: first.optString("text")
        val cleaned = stripThinkTags(raw).trim()
        val unquoted = cleaned
            .removeSurrounding("\"")
            .removeSurrounding("「", "」")
            .trim()
        if (unquoted.isEmpty()) throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        unquoted
    }

    fun mapError(httpStatus: Int, body: String): String {
        val code = runCatching {
            JSONObject(body).optJSONObject("error")?.optString("code").orEmpty()
        }.getOrDefault("")
        return mapErrorCode(code, httpStatus)
    }

    private fun mapErrorCode(code: String, httpStatus: Int): String = when (code) {
        "1001", "1002", "1003", "1004" -> "TRANSLATE_AUTH_FAILED"
        "1302", "1303", "1305" -> "TRANSLATE_RATE_LIMIT"
        else -> when {
            httpStatus == 401 || httpStatus == 403 -> "TRANSLATE_AUTH_FAILED"
            httpStatus == 404 -> "TRANSLATE_ENDPOINT_NOT_FOUND"
            httpStatus == 429 -> "TRANSLATE_RATE_LIMIT"
            code.isNotEmpty() -> "TRANSLATE_ERROR_$code"
            else -> "TRANSLATE_HTTP_$httpStatus"
        }
    }

    suspend fun translate(
        apiUrl: String,
        model: String,
        apiKey: String,
        text: String,
        targetLang: String
    ): Result<String> = withContext(Dispatchers.IO) {
        val endpoint = normalizeApiUrl(apiUrl).getOrElse {
            return@withContext Result.failure(IllegalArgumentException("TRANSLATE_INVALID_URL"))
        }
        val modelName = model.trim().ifBlank { DEFAULT_MODEL }
        val key = apiKey.trim()
        if (key.isEmpty() && !isLocalEndpoint(endpoint)) {
            return@withContext Result.failure(IllegalStateException("TRANSLATE_API_KEY_EMPTY"))
        }
        val cleaned = text.trim()
        if (cleaned.isEmpty()) {
            return@withContext Result.failure(IllegalArgumentException("TRANSLATE_EMPTY"))
        }
        val lang = normalizeTargetLang(targetLang)

        getCached(endpoint, modelName, lang, cleaned)?.let { return@withContext Result.success(it) }

        val payloadStr = buildPayload(endpoint, modelName, cleaned, lang).toString()
        val reqBody = payloadStr.toRequestBody(JSON_MEDIA)

        var lastErr = "TRANSLATE_FAILED"
        for (attempt in 1..3) {
            val builder = Request.Builder()
                .url(endpoint)
                .header("Content-Type", "application/json")
                .post(reqBody)
            if (key.isNotEmpty()) {
                builder.header("Authorization", "Bearer $key")
            }
            val callRes = runCatching {
                HttpClients.shared.newCall(builder.build()).execute().use { resp ->
                    val code = resp.code
                    val body = resp.body?.string().orEmpty()
                    code to body
                }
            }
            val pair = callRes.getOrNull()
            if (pair == null) {
                lastErr = callRes.exceptionOrNull()?.message ?: "NETWORK_ERROR"
                if (attempt < 3) {
                    delay(if (attempt == 1) 800L else 1600L)
                    continue
                }
                return@withContext Result.failure(IllegalStateException(lastErr))
            }
            val (status, body) = pair
            if (status in 200..299) {
                val parsed = parseResponse(body)
                parsed.onSuccess { putCached(endpoint, modelName, lang, cleaned, it) }
                return@withContext parsed
            }
            lastErr = mapError(status, body)
            if (status in listOf(429, 500, 502, 503, 504) && attempt < 3) {
                delay(if (attempt == 1) 800L else 1600L)
                continue
            }
            return@withContext Result.failure(IllegalStateException(lastErr))
        }
        Result.failure(IllegalStateException(lastErr))
    }
}
