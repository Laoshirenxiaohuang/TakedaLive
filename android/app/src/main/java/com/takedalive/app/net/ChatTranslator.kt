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
import java.net.URLEncoder
import java.util.LinkedHashMap
import java.util.Locale
import java.util.TreeSet

object ChatTranslator {
    const val ENGINE_GOOGLE = "google"
    const val ENGINE_AI = "ai"

    const val FORMAT_OPENAI = "openai"
    const val FORMAT_ANTHROPIC = "anthropic"
    const val FORMAT_GEMINI = "gemini"

    const val DEFAULT_ENDPOINT = "https://open.bigmodel.cn/api/paas/v4/chat/completions"
    const val DEFAULT_MODEL = "glm-4.7-flash"

    const val DEFAULT_ANTHROPIC_ENDPOINT = "https://api.anthropic.com/v1/messages"
    const val DEFAULT_ANTHROPIC_MODEL = "claude-3-5-haiku-latest"

    const val DEFAULT_GEMINI_ENDPOINT = "https://generativelanguage.googleapis.com/v1beta"
    const val DEFAULT_GEMINI_MODEL = "gemini-2.0-flash"

    private const val ANTHROPIC_VERSION = "2023-06-01"
    private const val MAX_CACHE = 500
    private val JSON_MEDIA = "application/json; charset=utf-8".toMediaType()

    private val NON_CHAT_MODEL_KEYWORDS = listOf(
        "embedding",
        "embed",
        "whisper",
        "tts",
        "dall-e",
        "moderation",
        "rerank",
        "bge-",
        "cogview",
        "cogvideo",
        "imagen",
        "veo",
        "transcribe",
        "speech",
        "realtime"
    )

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

    fun normalizeEngine(raw: String): String =
        if (raw.trim().equals(ENGINE_AI, ignoreCase = true)) ENGINE_AI else ENGINE_GOOGLE

    fun normalizeApiFormat(raw: String): String = when (raw.trim().lowercase(Locale.US)) {
        "anthropic", "claude" -> FORMAT_ANTHROPIC
        "gemini", "google" -> FORMAT_GEMINI
        else -> FORMAT_OPENAI
    }

    fun defaultUrlForFormat(format: String): String = when (normalizeApiFormat(format)) {
        FORMAT_ANTHROPIC -> DEFAULT_ANTHROPIC_ENDPOINT
        FORMAT_GEMINI -> DEFAULT_GEMINI_ENDPOINT
        else -> DEFAULT_ENDPOINT
    }

    fun defaultModelForFormat(format: String): String = when (normalizeApiFormat(format)) {
        FORMAT_ANTHROPIC -> DEFAULT_ANTHROPIC_MODEL
        FORMAT_GEMINI -> DEFAULT_GEMINI_MODEL
        else -> DEFAULT_MODEL
    }

    fun normalizeTargetLang(raw: String): String {
        val lower = raw.trim().lowercase(Locale.US)
        return when {
            lower == "ja" || lower == "jp" -> "ja"
            lower == "en" -> "en"
            else -> "zh"
        }
    }

    fun googleTargetCode(targetLang: String): String = when (normalizeTargetLang(targetLang)) {
        "ja" -> "ja"
        "en" -> "en"
        else -> "zh-CN"
    }

    fun detectSourceLang(text: String, targetLang: String): String {
        val tl = googleTargetCode(targetLang)
        var hasKana = false
        var hasCjk = false
        var hasLatin = false
        for (ch in text) {
            val code = ch.code
            if (code in 0x3040..0x30FF || code in 0x31F0..0x31FF) {
                hasKana = true
                break
            } else if (code in 0x4E00..0x9FFF) {
                hasCjk = true
            } else if (ch in 'a'..'z' || ch in 'A'..'Z') {
                hasLatin = true
            }
        }
        val detected = when {
            hasKana -> "ja"
            hasCjk -> "zh-CN"
            hasLatin -> "en"
            else -> "ja"
        }
        return if (detected == tl) {
            if (tl != "ja") "ja" else "en"
        } else {
            detected
        }
    }

    private fun systemPromptForLang(targetLang: String): String = when (normalizeTargetLang(targetLang)) {
        "ja" -> BUILTIN_PROMPT_JA
        "en" -> BUILTIN_PROMPT_EN
        else -> BUILTIN_PROMPT_ZH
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

    fun normalizeApiUrl(raw: String): Result<String> = normalizeChatUrl(FORMAT_OPENAI, raw, "")

    private fun stripGeminiModelSuffix(path: String): String {
        val trimmed = path.trimEnd('/')
        val lower = trimmed.lowercase(Locale.US)
        val idx = lower.lastIndexOf("/models/")
        if (idx >= 0) {
            return trimmed.substring(0, idx).trimEnd('/')
        }
        if (lower.endsWith("/models")) {
            return trimmed.substring(0, trimmed.length - "/models".length).trimEnd('/')
        }
        return trimmed
    }

    fun normalizeChatUrl(format: String, raw: String, model: String): Result<String> = runCatching {
        val fmt = normalizeApiFormat(format)
        val trimmed = raw.trim().trimEnd('/')
        val baseRaw = if (trimmed.isEmpty()) defaultUrlForFormat(fmt) else trimmed
        val lowerScheme = baseRaw.lowercase(Locale.US)
        if (!lowerScheme.startsWith("http://") && !lowerScheme.startsWith("https://")) {
            throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        }
        val uri = URI(baseRaw)
        if (uri.host.isNullOrBlank()) throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        val path = (uri.rawPath ?: "").trimEnd('/')
        val lowerPath = path.lowercase(Locale.US)
        val finalPath = when (fmt) {
            FORMAT_ANTHROPIC -> when {
                lowerPath.endsWith("/messages") -> path
                lowerPath.endsWith("/models") -> path.substring(0, path.length - "/models".length) + "/messages"
                path.isEmpty() -> "/v1/messages"
                lowerPath.endsWith("/v1") || lowerPath.contains("/v1/") -> "$path/messages"
                else -> "$path/v1/messages"
            }
            FORMAT_GEMINI -> {
                val basePath = stripGeminiModelSuffix(path).ifEmpty { "/v1beta" }
                val cleanModel = model.trim().removePrefix("models/").trim().ifBlank { DEFAULT_GEMINI_MODEL }
                "$basePath/models/$cleanModel:generateContent"
            }
            else -> when {
                lowerPath.endsWith("/chat/completions") -> path
                lowerPath.endsWith("/models") -> path.substring(0, path.length - "/models".length) + "/chat/completions"
                path.isEmpty() -> "/v1/chat/completions"
                lowerPath.endsWith("/v1") ||
                    lowerPath.endsWith("/v4") ||
                    lowerPath.endsWith("/paas/v4") ||
                    lowerPath.endsWith("/openai") ||
                    lowerPath.endsWith("/compatible-mode/v1") -> "$path/chat/completions"
                else -> path
            }
        }
        val portPart = if (uri.port != -1) ":${uri.port}" else ""
        val queryPart = if (!uri.rawQuery.isNullOrBlank()) "?${uri.rawQuery}" else ""
        "${uri.scheme}://${uri.host}$portPart$finalPath$queryPart"
    }

    fun normalizeModelsUrl(format: String, raw: String): Result<String> = runCatching {
        val fmt = normalizeApiFormat(format)
        val trimmed = raw.trim().trimEnd('/')
        val baseRaw = if (trimmed.isEmpty()) defaultUrlForFormat(fmt) else trimmed
        val lowerScheme = baseRaw.lowercase(Locale.US)
        if (!lowerScheme.startsWith("http://") && !lowerScheme.startsWith("https://")) {
            throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        }
        val uri = URI(baseRaw)
        if (uri.host.isNullOrBlank()) throw IllegalArgumentException("TRANSLATE_INVALID_URL")
        val path = (uri.rawPath ?: "").trimEnd('/')
        val lowerPath = path.lowercase(Locale.US)
        val finalPath = when (fmt) {
            FORMAT_ANTHROPIC -> when {
                lowerPath.endsWith("/models") -> path
                lowerPath.endsWith("/messages") -> path.substring(0, path.length - "/messages".length) + "/models"
                path.isEmpty() -> "/v1/models"
                !lowerPath.contains("/v1") -> "$path/v1/models"
                else -> "$path/models"
            }
            FORMAT_GEMINI -> {
                val basePath = stripGeminiModelSuffix(path).ifEmpty { "/v1beta" }
                "$basePath/models"
            }
            else -> when {
                lowerPath.endsWith("/models") -> path
                lowerPath.endsWith("/chat/completions") -> path.substring(0, path.length - "/chat/completions".length) + "/models"
                path.isEmpty() -> "/v1/models"
                else -> "$path/models"
            }
        }
        val portPart = if (uri.port != -1) ":${uri.port}" else ""
        val rawQuery = uri.rawQuery.orEmpty()
        val queryPart = if (fmt == FORMAT_GEMINI) {
            when {
                rawQuery.isBlank() -> "?pageSize=200"
                rawQuery.contains("pageSize=") -> "?$rawQuery"
                else -> "?$rawQuery&pageSize=200"
            }
        } else {
            if (rawQuery.isNotBlank()) "?$rawQuery" else ""
        }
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
        val sysPrompt = systemPromptForLang(targetLang)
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

    fun buildAnthropicPayload(model: String, text: String, targetLang: String): JSONObject =
        JSONObject()
            .put("model", model)
            .put("max_tokens", 256)
            .put("temperature", 0.2)
            .put("system", systemPromptForLang(targetLang))
            .put("messages", JSONArray().put(JSONObject().put("role", "user").put("content", text)))

    fun buildGeminiPayload(text: String, targetLang: String): JSONObject =
        JSONObject()
            .put(
                "systemInstruction",
                JSONObject().put("parts", JSONArray().put(JSONObject().put("text", systemPromptForLang(targetLang))))
            )
            .put(
                "contents",
                JSONArray().put(
                    JSONObject()
                        .put("role", "user")
                        .put("parts", JSONArray().put(JSONObject().put("text", text)))
                )
            )
            .put(
                "generationConfig",
                JSONObject()
                    .put("temperature", 0.2)
                    .put("maxOutputTokens", 256)
            )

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

    private fun cleanOutput(raw: String): String {
        val cleaned = stripThinkTags(raw).trim()
        val unquoted = cleaned
            .removeSurrounding("\"")
            .removeSurrounding("「", "」")
            .trim()
        if (unquoted.isEmpty()) throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        return unquoted
    }

    private fun extractErrorCode(errObj: JSONObject?): String {
        if (errObj == null) return ""
        val code = errObj.optString("code").trim()
        if (code.isNotEmpty()) return code
        return errObj.optString("type").trim()
    }

    fun parseResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        if (root.has("error")) {
            throw IllegalStateException(mapErrorCode(extractErrorCode(root.optJSONObject("error")), 400))
        }
        val choices = root.optJSONArray("choices")
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val first = choices.optJSONObject(0)
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val raw = first.optJSONObject("message")?.optString("content")?.ifBlank { null }
            ?: first.optString("text")
        cleanOutput(raw)
    }

    fun parseAnthropicResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        if (root.has("error")) {
            throw IllegalStateException(mapErrorCode(extractErrorCode(root.optJSONObject("error")), 400))
        }
        val arr = root.optJSONArray("content")
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val sb = StringBuilder()
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            val t = item.optString("text")
            if (t.isNotEmpty()) sb.append(t)
        }
        cleanOutput(sb.toString())
    }

    fun parseGeminiResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        if (root.has("error")) {
            throw IllegalStateException(mapErrorCode(extractErrorCode(root.optJSONObject("error")), 400))
        }
        val parts = root.optJSONArray("candidates")
            ?.optJSONObject(0)
            ?.optJSONObject("content")
            ?.optJSONArray("parts")
            ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val sb = StringBuilder()
        for (i in 0 until parts.length()) {
            val p = parts.optJSONObject(i) ?: continue
            val t = p.optString("text")
            if (t.isNotEmpty()) sb.append(t)
        }
        cleanOutput(sb.toString())
    }

    fun parseGoogleGtxResponse(body: String): Result<String> = runCatching {
        val root = JSONArray(body)
        val segs = root.optJSONArray(0) ?: throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        val sb = StringBuilder()
        for (i in 0 until segs.length()) {
            val seg = segs.optJSONArray(i) ?: continue
            val t = seg.optString(0)
            if (t.isNotEmpty()) sb.append(t)
        }
        val out = sb.toString().trim()
        if (out.isEmpty()) throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        out
    }

    fun parseGoogleClients5Response(body: String): Result<String> = runCatching {
        val arr = JSONArray(body)
        val sb = StringBuilder()
        for (i in 0 until arr.length()) {
            val item = arr.opt(i)
            when (item) {
                is String -> sb.append(item)
                is JSONArray -> sb.append(item.optString(0))
            }
        }
        val out = sb.toString().trim()
        if (out.isEmpty()) throw IllegalStateException("TRANSLATE_EMPTY_RESPONSE")
        out
    }

    fun parseMyMemoryResponse(body: String): Result<String> = runCatching {
        val root = JSONObject(body)
        val status = root.optInt("responseStatus", root.optString("responseStatus").toIntOrNull() ?: 0)
        if (status != 200) throw IllegalStateException("TRANSLATE_MT_FAILED")
        val txt = root.optJSONObject("responseData")?.optString("translatedText").orEmpty().trim()
        if (txt.isEmpty() || txt.uppercase(Locale.US).contains("MYMEMORY WARNING")) {
            throw IllegalStateException("TRANSLATE_MT_FAILED")
        }
        txt
    }

    fun parseModelsResponse(format: String, body: String): Result<List<String>> = runCatching {
        val fmt = normalizeApiFormat(format)
        val root = JSONObject(body)
        if (root.has("error")) {
            throw IllegalStateException(mapErrorCode(extractErrorCode(root.optJSONObject("error")), 400))
        }
        val raw = mutableListOf<String>()
        when (fmt) {
            FORMAT_GEMINI -> {
                val arr = root.optJSONArray("models")
                if (arr != null) {
                    for (i in 0 until arr.length()) {
                        val item = arr.optJSONObject(i) ?: continue
                        val methods = item.optJSONArray("supportedGenerationMethods")
                        var supportsGen = methods == null
                        if (methods != null) {
                            for (j in 0 until methods.length()) {
                                if (methods.optString(j) == "generateContent") {
                                    supportsGen = true
                                    break
                                }
                            }
                        }
                        if (!supportsGen) continue
                        val name = item.optString("name").trim().removePrefix("models/").trim()
                        if (name.isNotEmpty()) raw.add(name)
                    }
                }
            }
            FORMAT_ANTHROPIC -> {
                val arr = root.optJSONArray("data")
                if (arr != null) {
                    for (i in 0 until arr.length()) {
                        val id = arr.optJSONObject(i)?.optString("id").orEmpty().trim()
                        if (id.isNotEmpty()) raw.add(id)
                    }
                }
            }
            else -> {
                val dataArr = root.optJSONArray("data")
                if (dataArr != null) {
                    for (i in 0 until dataArr.length()) {
                        val id = dataArr.optJSONObject(i)?.optString("id").orEmpty().trim()
                        if (id.isNotEmpty()) raw.add(id)
                    }
                }
                if (raw.isEmpty()) {
                    val modelsArr = root.optJSONArray("models")
                    if (modelsArr != null) {
                        for (i in 0 until modelsArr.length()) {
                            val name = modelsArr.optJSONObject(i)?.optString("name").orEmpty().trim()
                            if (name.isNotEmpty()) raw.add(name)
                        }
                    }
                }
            }
        }
        val filtered = filterChatModels(raw)
        if (filtered.isEmpty()) throw IllegalStateException("TRANSLATE_MODELS_EMPTY")
        filtered
    }

    fun filterChatModels(models: List<String>): List<String> {
        val unique = TreeSet<String>()
        for (m in models) {
            val t = m.trim()
            if (t.isNotEmpty()) unique.add(t)
        }
        if (unique.isEmpty()) return emptyList()
        val filtered = unique.filter { m ->
            val low = m.lowercase(Locale.US)
            NON_CHAT_MODEL_KEYWORDS.none { kw -> low.contains(kw) }
        }
        return filtered.ifEmpty { unique.toList() }
    }

    fun mapError(httpStatus: Int, body: String): String {
        val code = runCatching {
            extractErrorCode(JSONObject(body).optJSONObject("error"))
        }.getOrDefault("")
        return mapErrorCode(code, httpStatus)
    }

    private fun mapErrorCode(code: String, httpStatus: Int): String = when (code) {
        "1001", "1002", "1003", "1004", "authentication_error" -> "TRANSLATE_AUTH_FAILED"
        "1302", "1303", "1305", "rate_limit_error" -> "TRANSLATE_RATE_LIMIT"
        else -> when {
            httpStatus == 401 || httpStatus == 403 -> "TRANSLATE_AUTH_FAILED"
            httpStatus == 404 -> "TRANSLATE_ENDPOINT_NOT_FOUND"
            httpStatus == 429 -> "TRANSLATE_RATE_LIMIT"
            code.isNotEmpty() -> "TRANSLATE_ERROR_$code"
            else -> "TRANSLATE_HTTP_$httpStatus"
        }
    }

    private fun httpGetText(url: String): String? = runCatching {
        val req = Request.Builder()
            .url(url)
            .header("User-Agent", "Mozilla/5.0")
            .get()
            .build()
        HttpClients.shared.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) null else resp.body?.string()
        }
    }.getOrNull()

    private fun translateGoogleChain(cleaned: String, targetLang: String): Result<String> {
        val tl = googleTargetCode(targetLang)
        getCached("google", tl, targetLang, cleaned)?.let { return Result.success(it) }

        val q = URLEncoder.encode(cleaned, "UTF-8")
        val c5Url = "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl=auto&tl=$tl&q=$q"
        httpGetText(c5Url)?.let { body ->
            parseGoogleClients5Response(body).onSuccess { tr ->
                putCached("google", tl, targetLang, cleaned, tr)
                return Result.success(tr)
            }
        }

        val gtxUrl = "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=$tl&dt=t&q=$q"
        httpGetText(gtxUrl)?.let { body ->
            parseGoogleGtxResponse(body).onSuccess { tr ->
                putCached("google", tl, targetLang, cleaned, tr)
                return Result.success(tr)
            }
        }

        val sl = detectSourceLang(cleaned, targetLang)
        val pair = URLEncoder.encode("$sl|$tl", "UTF-8")
        val mmUrl = "https://api.mymemory.translated.net/get?q=$q&langpair=$pair"
        httpGetText(mmUrl)?.let { body ->
            parseMyMemoryResponse(body).onSuccess { tr ->
                putCached("google", tl, targetLang, cleaned, tr)
                return Result.success(tr)
            }
        }

        return Result.failure(IllegalStateException("TRANSLATE_MT_FAILED"))
    }

    suspend fun translate(
        engine: String,
        apiFormat: String,
        apiUrl: String,
        model: String,
        apiKey: String,
        text: String,
        targetLang: String
    ): Result<String> = withContext(Dispatchers.IO) {
        val cleaned = text.trim()
        if (cleaned.isEmpty()) {
            return@withContext Result.failure(IllegalArgumentException("TRANSLATE_EMPTY"))
        }
        val lang = normalizeTargetLang(targetLang)
        if (normalizeEngine(engine) == ENGINE_GOOGLE) {
            return@withContext translateGoogleChain(cleaned, lang)
        }

        val fmt = normalizeApiFormat(apiFormat)
        val modelName = model.trim().ifBlank { defaultModelForFormat(fmt) }
        val endpoint = normalizeChatUrl(fmt, apiUrl, modelName).getOrElse {
            return@withContext Result.failure(IllegalArgumentException("TRANSLATE_INVALID_URL"))
        }
        val key = apiKey.trim()
        if (key.isEmpty() && !isLocalEndpoint(endpoint)) {
            return@withContext Result.failure(IllegalStateException("TRANSLATE_API_KEY_EMPTY"))
        }

        getCached("$fmt|$endpoint", modelName, lang, cleaned)?.let { return@withContext Result.success(it) }

        val payloadStr = when (fmt) {
            FORMAT_ANTHROPIC -> buildAnthropicPayload(modelName, cleaned, lang).toString()
            FORMAT_GEMINI -> buildGeminiPayload(cleaned, lang).toString()
            else -> buildPayload(endpoint, modelName, cleaned, lang).toString()
        }
        val reqBody = payloadStr.toRequestBody(JSON_MEDIA)

        var lastErr = "TRANSLATE_FAILED"
        for (attempt in 1..3) {
            val builder = Request.Builder()
                .url(endpoint)
                .header("Content-Type", "application/json")
                .post(reqBody)
            when (fmt) {
                FORMAT_ANTHROPIC -> {
                    builder.header("anthropic-version", ANTHROPIC_VERSION)
                    if (key.isNotEmpty()) builder.header("x-api-key", key)
                }
                FORMAT_GEMINI -> {
                    if (key.isNotEmpty()) builder.header("x-goog-api-key", key)
                }
                else -> {
                    if (key.isNotEmpty()) builder.header("Authorization", "Bearer $key")
                }
            }
            val callRes = runCatching {
                HttpClients.shared.newCall(builder.build()).execute().use { resp ->
                    resp.code to resp.body?.string().orEmpty()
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
                val parsed = when (fmt) {
                    FORMAT_ANTHROPIC -> parseAnthropicResponse(body)
                    FORMAT_GEMINI -> parseGeminiResponse(body)
                    else -> parseResponse(body)
                }
                parsed.onSuccess { putCached("$fmt|$endpoint", modelName, lang, cleaned, it) }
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

    suspend fun listModels(
        apiFormat: String,
        apiUrl: String,
        apiKey: String
    ): Result<List<String>> = withContext(Dispatchers.IO) {
        val fmt = normalizeApiFormat(apiFormat)
        val modelsUrl = normalizeModelsUrl(fmt, apiUrl).getOrElse {
            return@withContext Result.failure(IllegalArgumentException("TRANSLATE_INVALID_URL"))
        }
        val key = apiKey.trim()
        if (key.isEmpty() && !isLocalEndpoint(modelsUrl)) {
            return@withContext Result.failure(IllegalStateException("TRANSLATE_API_KEY_EMPTY"))
        }
        val builder = Request.Builder().url(modelsUrl).get()
        when (fmt) {
            FORMAT_ANTHROPIC -> {
                builder.header("anthropic-version", ANTHROPIC_VERSION)
                if (key.isNotEmpty()) builder.header("x-api-key", key)
            }
            FORMAT_GEMINI -> {
                if (key.isNotEmpty()) builder.header("x-goog-api-key", key)
            }
            else -> {
                if (key.isNotEmpty()) builder.header("Authorization", "Bearer $key")
            }
        }
        val callRes = runCatching {
            HttpClients.shared.newCall(builder.build()).execute().use { resp ->
                resp.code to resp.body?.string().orEmpty()
            }
        }
        val pair = callRes.getOrElse {
            return@withContext Result.failure(IllegalStateException(it.message ?: "NETWORK_ERROR"))
        }
        val (status, body) = pair
        if (status !in 200..299) {
            return@withContext Result.failure(IllegalStateException(mapError(status, body)))
        }
        parseModelsResponse(fmt, body)
    }
}
