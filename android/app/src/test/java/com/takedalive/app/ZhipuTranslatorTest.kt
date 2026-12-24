package com.takedalive.app

import com.takedalive.app.net.ZhipuTranslator
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ZhipuTranslatorTest {
    @Test
    fun payloadDisablesThinkingAndTargetsLanguage() {
        val zh = ZhipuTranslator.buildPayload("こんにちは", "zh")
        assertEquals("glm-4.7-flash", zh.getString("model"))
        assertEquals("disabled", zh.getJSONObject("thinking").getString("type"))
        assertTrue(zh.getJSONArray("messages").getJSONObject(0).getString("content").contains("简体中文"))

        val en = ZhipuTranslator.buildPayload("こんにちは", "en")
        assertTrue(en.getJSONArray("messages").getJSONObject(0).getString("content").contains("English"))
    }

    @Test
    fun parseResponseExtractsAndUnquotes() {
        val raw = """{"choices":[{"message":{"content":"\"你好，正在画画。\""}}]}"""
        assertEquals("你好，正在画画。", ZhipuTranslator.parseResponse(raw).getOrThrow())
    }

    @Test
    fun errorMappingCoversRateLimitAndAuth() {
        assertEquals("ZHIPU_RATE_LIMIT", ZhipuTranslator.mapError(429, """{"error":{"code":"1305"}}"""))
        assertEquals("ZHIPU_AUTH_FAILED", ZhipuTranslator.mapError(401, """{"error":{"code":"1002"}}"""))
        assertEquals("ZHIPU_AUTH_FAILED", ZhipuTranslator.mapError(403, ""))
        assertEquals("ZHIPU_RATE_LIMIT", ZhipuTranslator.mapError(429, ""))
    }

    @Test
    fun cacheStoresAndReturnsByLanguage() {
        ZhipuTranslator.putCached("zh", "テスト", "测试")
        ZhipuTranslator.putCached("en", "テスト", "test")
        assertEquals("测试", ZhipuTranslator.getCached("zh", "テスト"))
        assertEquals("test", ZhipuTranslator.getCached("en", "テスト"))
    }
}
