package com.takedalive.app

import com.takedalive.app.net.ChatMessage
import com.takedalive.app.net.Fc2ChatClient
import com.takedalive.app.storage.ChatLogStore
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.nio.file.Files

class Fc2ChatTest {

    @Test
    fun buildSendCommentPayloadUsesFixedJaAndEscapes() {
        val p = Fc2ChatClient.buildSendCommentPayload(
            msgId = 7L,
            comment = "A & B <test>",
            userName = "Nick<1>",
            anonymous = true
        )
        assertEquals(7L, p.getLong("id"))
        assertEquals("send_comment", p.getString("name"))
        val args = p.getJSONObject("arguments")
        assertEquals("ja", args.getString("lang"))
        assertEquals("middle", args.getString("size"))
        assertEquals("black", args.getString("color"))
        assertEquals(1, args.getInt("anonymous"))
        assertEquals("A &amp; B &lt;test>", args.getString("comment"))
        assertEquals("Nick&lt;1>", args.getString("user_name"))
    }

    @Test
    fun parseFc2CommentStripsAnonymousPlaceholderAndDecodesEntities() {
        val raw = JSONObject(
            """{"user_name":"[anonymous]","comment":"hello &amp; world","anonymous":1,"timestamp":1797695303244}"""
        )
        val msg = Fc2ChatClient.parseFc2Comment("1", raw)
        assertEquals("", msg.userName)
        assertTrue(msg.anonymous)
        assertEquals("hello & world", msg.text)
    }

    @Test
    fun formatChatLineAndAutoLogStoreRoundtrip() {
        val anon = ChatMessage("1", "01:02:03", "", "hi\nthere", anonymous = true, isSystem = false)
        val host = ChatMessage("2", "01:02:04", "Takeda", "welcome", anonymous = false, isSystem = false)
        val sysConn = ChatMessage("3", "01:02:05", "System", "63167738", anonymous = false, isSystem = true, sysCode = "connected")
        val admin = ChatMessage("4", "01:02:06", "FC2", "notice", anonymous = false, isSystem = true, sysCode = "admin_notice")

        assertEquals("[01:02:03] [匿名] hi there", Fc2ChatClient.formatChatLine(anon))
        assertEquals("[01:02:04] Takeda: welcome", Fc2ChatClient.formatChatLine(host))
        assertEquals("[01:02:06] [FC2公告] notice", Fc2ChatClient.formatChatLine(admin))
        assertFalse(Fc2ChatClient.isArchivableMessage(sysConn))
        assertTrue(Fc2ChatClient.isArchivableMessage(admin))
        assertTrue(Fc2ChatClient.isHostMessage(host, "Takeda"))
        assertFalse(Fc2ChatClient.isHostMessage(anon, "Takeda"))
        assertFalse(Fc2ChatClient.isHostMessage(host, "Other"))

        val tmpDir = Files.createTempDirectory("takedalive_android_logtest").toFile()
        try {
            val store = ChatLogStore(tmpDir)
            val f1 = store.appendAutoLog("63167738", anon).getOrThrow()
            val f2 = store.appendAutoLog("63167738", host).getOrThrow()
            assertEquals(f1, f2)
            val lines = f1.readLines(Charsets.UTF_8)
            assertEquals(3, lines.size)
            assertTrue(lines[0].startsWith("# TakedaLive FC2 Chat Auto-Log | Room: 63167738"))

            val exported = store.exportHistory("63167738", "Live", "https://guangdongvideo.com", listOf(anon, host, sysConn), "json").getOrThrow()
            val jsonText = store.readLog(exported.fileName)!!
            val parsed = JSONObject(jsonText)
            assertEquals(2, parsed.getInt("count"))
            assertEquals(2, store.listLogs().size)
            assertTrue(store.deleteLog(exported.fileName))
            assertEquals(1, store.listLogs().size)
        } finally {
            tmpDir.deleteRecursively()
        }
    }
}
