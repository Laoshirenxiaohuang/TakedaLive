package com.takedalive.app.net

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import java.util.LinkedHashMap

object ZhipuTranslator {
    const val ENDPOINT = "https://open.bigmodel.cn/api/paas/v4/chat/completions"
    const val MODEL = "glm-4.7-flash"
    private const val MAX_CACHE = 500
    private val JSON_MEDIA = "application/json; charset=utf-8".toMediaType()

    private val cacheLock = Any()
    private val cache = object : LinkedHashMap<String, String>(64, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, String>?): Boolean =
            size > MAX_CACHE
    }

    fun getCached(targetLang: String, text: String): String? {
        val lang = if (targetLang.equals("en", ignoreCase = true)) "en" else "zh"
        val key = "$lang|${text.trim()}"
        synchronized(cacheLock) { return cache[key] }
    }

    fun putCached(targetLang: String, text: String, translated: String) {
        val lang = if (targetLang.equals("en", ignoreCase = true)) "en" else "zh"
        val key = "$lang|${text.trim()}"
        synchronized(cacheLock) { cache[key] = translated }
    }

    fun buildPayload(text: String, targetLang: String): JSONObject {
        val sysPrompt = if (targetLang.equals("en", ignoreCase = true)) {
            "Translate the livestream chat message into concise, natural English. Output only the translation with no explanation or quotes."
        } else {
            "请将以下直播聊天室消息自然、准确地翻译成简体中文，仅输出译文，不要解释，也不要添加引号。"
        }
        val messages = JSONArray()
            .put(JSONObject().put("role", "system").put("content", sysPrompt))
            .put(JSONObject().put("role", "user").put("content", text))
        return JSONObject()
            .put("model", MODEL)
            .put("messages", messages)
            .put("thinking", JSONObject().put("type", "disabled"))
            .put("temperature", 0.2)
            .put("max_tokens", 256)
    }

    fun parseResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        if (root.has("error")) {
            val code = root.optJSONObject("error")?.optString("code").orEmpty()
            throw IllegalStateException(mapErrorCode(code, 400))
        }
        val choices = root.optJSONArray("choices")
            ?: throw IllegalStateException("ZHIPU_EMPTY_RESPONSE")
        val first = choices.optJSONObject(0)
            ?: throw IllegalStateException("ZHIPU_EMPTY_RESPONSE")
        val raw = first.optJSONObject("message")?.optString("content").orEmpty().trim()
        val unquoted = raw
            .removeSurrounding("\"")
            .removeSurrounding("「", "」")
            .trim()
        if (unquoted.isEmpty()) throw IllegalStateException("ZHIPU_EMPTY_RESPONSE")
        unquoted
    }

    fun mapError(httpStatus: Int, body: String): String {
        val code = runCatching {
            JSONObject(body).optJSONObject("error")?.optString("code").orEmpty()
        }.getOrDefault("")
        return mapErrorCode(code, httpStatus)
    }

    private fun mapErrorCode(code: String, httpStatus: Int): String = when (code) {
        "1001", "1002", "1003", "1004" -> "ZHIPU_AUTH_FAILED"
        "1302", "1303", "1305" -> "ZHIPU_RATE_LIMIT"
        else -> when {
            httpStatus == 401 || httpStatus == 403 -> "ZHIPU_AUTH_FAILED"
            httpStatus == 429 -> "ZHIPU_RATE_LIMIT"
            code.isNotEmpty() -> "ZHIPU_ERROR_$code"
            else -> "ZHIPU_HTTP_$httpStatus"
        }
    }

    suspend fun translate(
        apiKey: String,
        text: String,
        targetLang: String
    ): Result<String> = withContext(Dispatchers.IO) {
        val key = apiKey.trim()
        if (key.isEmpty()) return@withContext Result.failure(IllegalStateException("ZHIPU_API_KEY_EMPTY"))
        val cleaned = text.trim()
        if (cleaned.isEmpty()) return@withContext Result.failure(IllegalArgumentException("TRANSLATE_EMPTY"))
        val lang = if (targetLang.equals("en", ignoreCase = true)) "en" else "zh"

        getCached(lang, cleaned)?.let { return@withContext Result.success(it) }

        val payloadStr = buildPayload(cleaned, lang).toString()
        val reqBody = payloadStr.toRequestBody(JSON_MEDIA)

        var lastErr = "ZHIPU_FAILED"
        for (attempt in 1..3) {
            val req = Request.Builder()
                .url(ENDPOINT)
                .header("Authorization", "Bearer $key")
                .header("Content-Type", "application/json")
                .post(reqBody)
                .build()
            val callRes = runCatching {
                HttpClients.shared.newCall(req).execute().use { resp ->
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
                parsed.onSuccess { putCached(lang, cleaned, it) }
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
