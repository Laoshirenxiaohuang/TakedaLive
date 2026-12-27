package com.takedalive.app

import com.takedalive.app.net.ChatTranslator
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatTranslatorTest {
    @Test
    fun normalizeApiUrlCompletesCommonBases() {
        assertEquals(ChatTranslator.DEFAULT_ENDPOINT, ChatTranslator.normalizeApiUrl("").getOrThrow())
        assertEquals(
            "https://api.deepseek.com/v1/chat/completions",
            ChatTranslator.normalizeApiUrl("https://api.deepseek.com").getOrThrow()
        )
        assertEquals(
            "https://api.openai.com/v1/chat/completions",
            ChatTranslator.normalizeApiUrl("https://api.openai.com/v1").getOrThrow()
        )
        assertEquals(
            "https://open.bigmodel.cn/api/paas/v4/chat/completions",
            ChatTranslator.normalizeApiUrl("https://open.bigmodel.cn/api/paas/v4").getOrThrow()
        )
        assertTrue(ChatTranslator.normalizeApiUrl("ftp://bad.host").isFailure)
    }

    @Test
    fun payloadSwitchesBuiltinPromptAndThinkingFlag() {
        val zhipu = ChatTranslator.buildPayload(ChatTranslator.DEFAULT_ENDPOINT, "glm-4.7-flash", "こんにちは", "zh")
        assertEquals("glm-4.7-flash", zhipu.getString("model"))
        assertEquals("disabled", zhipu.getJSONObject("thinking").getString("type"))
        assertTrue(zhipu.getJSONArray("messages").getJSONObject(0).getString("content").contains("简体中文"))

        val openai = ChatTranslator.buildPayload(
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "こんにちは",
            "en"
        )
        assertFalse(openai.has("thinking"))
        assertTrue(openai.getJSONArray("messages").getJSONObject(0).getString("content").contains("English"))

        val ja = ChatTranslator.buildPayload(
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "晚上好",
            "ja"
        )
        assertTrue(ja.getJSONArray("messages").getJSONObject(0).getString("content").contains("日本語"))
        assertEquals("ja", ChatTranslator.normalizeTargetLang("JP"))
    }

    @Test
    fun parseResponseStripsThinkTagsAndQuotes() {
        val raw = """{"choices":[{"message":{"content":"<think>check</think>\"你好，正在画画。\""}}]}"""
        assertEquals("你好，正在画画。", ChatTranslator.parseResponse(raw).getOrThrow())
    }

    @Test
    fun localEndpointAndErrorMapping() {
        assertTrue(ChatTranslator.isLocalEndpoint("http://127.0.0.1:11434/v1/chat/completions"))
        assertFalse(ChatTranslator.isLocalEndpoint("https://api.openai.com/v1/chat/completions"))
        assertEquals("TRANSLATE_RATE_LIMIT", ChatTranslator.mapError(429, """{"error":{"code":"1305"}}"""))
        assertEquals("TRANSLATE_AUTH_FAILED", ChatTranslator.mapError(401, """{"error":{"code":"1002"}}"""))
        assertEquals("TRANSLATE_ENDPOINT_NOT_FOUND", ChatTranslator.mapError(404, ""))
    }

    @Test
    fun cacheStoresByEndpointModelAndLang() {
        ChatTranslator.putCached("https://a/v1/chat/completions", "m1", "zh", "テスト", "测试")
        ChatTranslator.putCached("https://a/v1/chat/completions", "m1", "en", "テスト", "test")
        ChatTranslator.putCached("https://a/v1/chat/completions", "m1", "ja", "测试", "テスト")
        assertEquals("测试", ChatTranslator.getCached("https://a/v1/chat/completions", "m1", "zh", "テスト"))
        assertEquals("test", ChatTranslator.getCached("https://a/v1/chat/completions", "m1", "en", "テスト"))
        assertEquals("テスト", ChatTranslator.getCached("https://a/v1/chat/completions", "m1", "ja", "测试"))
    }

    @Test
    fun multiProtocolUrlsAndModelsDiscovery() {
        assertEquals(
            "https://api.openai.com/v1/models",
            ChatTranslator.normalizeModelsUrl("openai", "https://api.openai.com/v1/chat/completions").getOrThrow()
        )
        assertEquals(
            "https://api.deepseek.com/v1/models",
            ChatTranslator.normalizeModelsUrl("openai", "https://api.deepseek.com").getOrThrow()
        )
        assertEquals(
            "https://api.anthropic.com/v1/messages",
            ChatTranslator.normalizeChatUrl("anthropic", "https://api.anthropic.com", "claude-3-5-haiku-latest").getOrThrow()
        )
        assertEquals(
            "https://api.anthropic.com/v1/models",
            ChatTranslator.normalizeModelsUrl("anthropic", "https://api.anthropic.com/v1/messages").getOrThrow()
        )
        assertEquals(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent",
            ChatTranslator.normalizeChatUrl("gemini", "https://generativelanguage.googleapis.com/v1beta", "models/gemini-2.0-flash").getOrThrow()
        )
        assertEquals(
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=200",
            ChatTranslator.normalizeModelsUrl("gemini", "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent").getOrThrow()
        )

        val oaModels = """{"data":[{"id":"gpt-4o-mini"},{"id":"text-embedding-3-small"},{"id":"whisper-1"},{"id":"deepseek-chat"}]}"""
        assertEquals(listOf("deepseek-chat", "gpt-4o-mini"), ChatTranslator.parseModelsResponse("openai", oaModels).getOrThrow())

        val gemModels = """{"models":[{"name":"models/gemini-2.0-flash","supportedGenerationMethods":["generateContent"]},{"name":"models/text-embedding-004","supportedGenerationMethods":["embedContent"]}]}"""
        assertEquals(listOf("gemini-2.0-flash"), ChatTranslator.parseModelsResponse("gemini", gemModels).getOrThrow())

        assertEquals(listOf("custom-embed-v1"), ChatTranslator.filterChatModels(listOf("custom-embed-v1")))
    }

    @Test
    fun parseGoogleMyMemoryAnthropicAndGeminiResponses() {
        val gtx = """[[["你好，","こんにちは、",null,null,10],["画画。","お絵描き。",null,null,10]],null,"ja"]"""
        assertEquals("你好，画画。", ChatTranslator.parseGoogleGtxResponse(gtx).getOrThrow())
        assertEquals("Hello!", ChatTranslator.parseGoogleClients5Response("""["Hello!"]""").getOrThrow())
        assertEquals("Hello!", ChatTranslator.parseGoogleClients5Response("""[["Hello!","ja"]]""").getOrThrow())
        assertEquals(
            "Good evening",
            ChatTranslator.parseMyMemoryResponse("""{"responseStatus":200,"responseData":{"translatedText":"Good evening"}}""").getOrThrow()
        )
        assertTrue(
            ChatTranslator.parseMyMemoryResponse("""{"responseStatus":200,"responseData":{"translatedText":"MYMEMORY WARNING"}}""").isFailure
        )
        assertEquals("ja", ChatTranslator.detectSourceLang("こんにちは", "zh"))
        assertEquals("zh-CN", ChatTranslator.detectSourceLang("晚上好", "ja"))
        assertEquals("en", ChatTranslator.detectSourceLang("nice sketch", "zh"))

        val anth = """{"content":[{"type":"text","text":"「辛苦了！」"}]}"""
        assertEquals("辛苦了！", ChatTranslator.parseAnthropicResponse(anth).getOrThrow())
        val gem = """{"candidates":[{"content":{"parts":[{"text":"Doodling "},{"text":"now."}]}}]}"""
        assertEquals("Doodling now.", ChatTranslator.parseGeminiResponse(gem).getOrThrow())
    }
}
