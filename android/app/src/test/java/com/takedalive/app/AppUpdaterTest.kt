package com.takedalive.app

import com.takedalive.app.net.AppUpdater
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AppUpdaterTest {

    @Test
    fun normalizeUpdateUrlHandlesGithubAndCustom() {
        val (u1, gh1) = AppUpdater.normalizeUpdateUrl("owner/takedalive")
        assertTrue(gh1)
        assertEquals("https://api.github.com/repos/owner/takedalive/releases/latest", u1)

        val (u2, gh2) = AppUpdater.normalizeUpdateUrl("https://github.com/foo/bar/")
        assertTrue(gh2)
        assertEquals("https://api.github.com/repos/foo/bar/releases/latest", u2)

        val (u3, gh3) = AppUpdater.normalizeUpdateUrl("https://example.com/update.json")
        assertFalse(gh3)
        assertEquals("https://example.com/update.json", u3)
    }

    @Test
    fun semverAndVersionCodeComparisonWorks() {
        assertTrue(AppUpdater.isNewerVersion("1.2.0", "1.1.0"))
        assertTrue(AppUpdater.isNewerVersion("v2.0.0", "1.9.9"))
        assertTrue(AppUpdater.isNewerVersion("1.1.0", "1.1.0", remoteCode = 3, currentCode = 2))
        assertFalse(AppUpdater.isNewerVersion("1.1.0", "1.1.0", remoteCode = 2, currentCode = 2))
        assertFalse(AppUpdater.isNewerVersion("1.0.9", "1.1.0"))
    }

    @Test
    fun parseManifestJsonExtractsAndroidTarget() {
        val body = """
            {
              "version": "1.2.0",
              "published_at": "2026-12-24",
              "notes": "Global notes",
              "android": {
                "version_code": 3,
                "url": "https://cdn.example.com/TakedaLive-Android-1.2.0.apk",
                "sha256": "SHA256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "notes": "Android notes"
              }
            }
        """.trimIndent()
        val parsed = AppUpdater.parseUpdatePayload(body, isGitHub = false)
        assertEquals("1.2.0", parsed.version)
        assertEquals(3, parsed.versionCode)
        assertEquals("Android notes", parsed.notes)
        assertEquals("TakedaLive-Android-1.2.0.apk", parsed.assetName)
        assertEquals("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", parsed.expectedSha256)
    }

    @Test
    fun parseGithubReleaseSelectsApkAsset() {
        val body = """
            {
              "tag_name": "v1.4.0",
              "body": "Release body",
              "html_url": "https://github.com/o/r/releases/tag/v1.4.0",
              "assets": [
                { "name": "TakedaLive.exe", "browser_download_url": "https://example.com/TakedaLive.exe" },
                { "name": "TakedaLive-Android.apk", "browser_download_url": "https://example.com/TakedaLive-Android.apk", "digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" }
              ]
            }
        """.trimIndent()
        val parsed = AppUpdater.parseUpdatePayload(body, isGitHub = true)
        assertEquals("1.4.0", parsed.version)
        assertEquals("TakedaLive-Android.apk", parsed.assetName)
        assertEquals("https://example.com/TakedaLive-Android.apk", parsed.downloadUrl)
        assertEquals("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", parsed.expectedSha256)
    }

    @Test
    fun fixedRepoAndNotesSummarizerStripShaBoilerplate() {
        assertEquals("Laoshirenxiaohuang/TakedaLive", AppUpdater.FIXED_UPDATE_REPO)
        val raw = """
            ## TakedaLive v1.2.0

            ### Highlights
            - **Fix**: Language switch crash resolved
            - **UI**: Compact offline overlay

            ### Assets & SHA-256
            - `TakedaLive-Android.apk` — `C27B574F0BCDA737193598D8CBDC2184F300ABB2EF547E09CF14A54DA0E93419`
            > Windows note
        """.trimIndent()
        val summary = AppUpdater.summarizeReleaseNotes(raw)
        assertTrue(summary.contains("Language switch crash resolved"))
        assertTrue(summary.contains("Compact offline overlay"))
        assertFalse(summary.contains("C27B574F0BCDA7371935"))
        assertFalse(summary.contains("Windows note"))
    }
}
