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
}
