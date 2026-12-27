package com.takedalive.app.net

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import okhttp3.Request
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

data class ParsedAndroidUpdate(
    val version: String,
    val versionCode: Int?,
    val notes: String,
    val publishedAt: String?,
    val downloadUrl: String?,
    val releasePage: String?,
    val assetName: String?,
    val expectedSha256: String?
)

data class GitHubWebAsset(
    val name: String,
    val downloadUrl: String,
    val digest: String?
)

data class UpdateUiState(
    val currentVersion: String = "1.5.3",
    val status: String = "idle",
    val latestVersion: String? = null,
    val releaseNotes: String = "",
    val publishedAt: String? = null,
    val downloadUrl: String? = null,
    val releasePage: String? = null,
    val assetName: String? = null,
    val expectedSha256: String? = null,
    val downloadedBytes: Long = 0L,
    val totalBytes: Long = 0L,
    val progressPct: Int = 0,
    val apkPath: String? = null,
    val message: String = ""
)

enum class InstallResult {
    LAUNCHED,
    NEED_PERMISSION,
    ERROR
}

object AppUpdater {
    const val FIXED_UPDATE_REPO = "Laoshirenxiaohuang/TakedaLive"

    private val _state = MutableStateFlow(UpdateUiState())
    val state: StateFlow<UpdateUiState> = _state.asStateFlow()

    private val cancelFlag = AtomicBoolean(false)
    @Volatile
    var pendingInstallFile: File? = null

    fun summarizeReleaseNotes(raw: String): String {
        val out = mutableListOf<String>()
        for (rawLine in raw.lineSequence()) {
            val line = rawLine.trim()
            if (line.isEmpty() || line.startsWith(">") || line.startsWith("```")) continue
            val lower = line.lowercase(Locale.US)
            if (lower.startsWith("### assets") || lower.startsWith("### sha") || lower.startsWith("## sha")) break
            if (lower.contains("sha256") || line.startsWith("## TakedaLive") || line.startsWith("### Highlights") || line.startsWith("# ")) {
                continue
            }
            val cleaned = line
                .trimStart('#').trim()
                .trimStart('-', '*', '•').trim()
                .replace("**", "")
                .replace("`", "")
            if (cleaned.isEmpty()) continue
            val hasLongHex = cleaned.split(Regex("[^0-9A-Fa-f]+")).any { it.length >= 40 }
            if (hasLongHex) continue
            out.add(cleaned)
            if (out.size >= 3) break
        }
        return out.joinToString("\n")
    }

    fun normalizeUpdateUrl(raw: String): Pair<String, Boolean> {
        val trimmed = raw.trim().trimEnd('/')
        require(trimmed.isNotEmpty()) { "UPDATE_URL_EMPTY" }

        if (trimmed.startsWith("https://api.github.com/repos/")) {
            val apiUrl = if (trimmed.lowercase(Locale.US).endsWith("/releases/latest")) {
                trimmed
            } else {
                "$trimmed/releases/latest"
            }
            return apiUrl to true
        }

        val ghPrefix = when {
            trimmed.startsWith("https://github.com/") -> "https://github.com/"
            trimmed.startsWith("http://github.com/") -> "http://github.com/"
            else -> null
        }
        if (ghPrefix != null) {
            val parts = trimmed.removePrefix(ghPrefix).split('/').filter { it.isNotBlank() }
            if (parts.size >= 2) {
                val owner = parts[0]
                val repo = parts[1].removeSuffix(".git")
                if (owner.isNotEmpty() && repo.isNotEmpty()) {
                    return "https://api.github.com/repos/$owner/$repo/releases/latest" to true
                }
            }
        }

        if (!trimmed.contains("://")) {
            val parts = trimmed.split('/').filter { it.isNotBlank() }
            val validToken = Regex("^[A-Za-z0-9._-]+$")
            if (parts.size == 2 && parts.all { validToken.matches(it) }) {
                return "https://api.github.com/repos/${parts[0]}/${parts[1]}/releases/latest" to true
            }
            throw IllegalArgumentException("INVALID_UPDATE_URL")
        }

        val lower = trimmed.lowercase(Locale.US)
        if (!lower.startsWith("http://") && !lower.startsWith("https://")) {
            throw IllegalArgumentException("INVALID_UPDATE_URL")
        }
        return trimmed to false
    }

    private data class Semver(val major: Long, val minor: Long, val patch: Long, val pre: String?)

    private fun parseSemver(raw: String): Semver? {
        val clean = raw.trim().trimStart('v', 'V').substringBefore('+')
        if (clean.isEmpty()) return null
        val dashIdx = clean.indexOf('-')
        val core = if (dashIdx >= 0) clean.substring(0, dashIdx) else clean
        val pre = if (dashIdx >= 0) clean.substring(dashIdx + 1).trim().ifEmpty { null } else null
        val nums = core.split('.')
        val maj = nums.getOrNull(0)?.toLongOrNull() ?: return null
        val min = nums.getOrNull(1)?.toLongOrNull() ?: 0L
        val pat = nums.getOrNull(2)?.toLongOrNull() ?: 0L
        return Semver(maj, min, pat, pre)
    }

    fun isNewerVersion(
        remoteVer: String,
        currentVer: String,
        remoteCode: Int? = null,
        currentCode: Int = 0
    ): Boolean {
        val r = parseSemver(remoteVer)
        val c = parseSemver(currentVer)
        if (r != null && c != null) {
            val cmp = when {
                r.major != c.major -> r.major.compareTo(c.major)
                r.minor != c.minor -> r.minor.compareTo(c.minor)
                r.patch != c.patch -> r.patch.compareTo(c.patch)
                else -> when {
                    r.pre == null && c.pre != null -> 1
                    r.pre != null && c.pre == null -> -1
                    r.pre != null && c.pre != null -> r.pre.compareTo(c.pre)
                    else -> 0
                }
            }
            if (cmp > 0) return true
            if (cmp < 0) return false
            return remoteCode != null && currentCode > 0 && remoteCode > currentCode
        }
        return remoteCode != null && currentCode > 0 && remoteCode > currentCode
    }

    private fun normalizeSha256(raw: String?): String? {
        if (raw.isNullOrBlank()) return null
        val s = raw.trim()
            .removePrefix("sha256:")
            .removePrefix("SHA256:")
            .trim()
            .lowercase(Locale.US)
        return if (s.length == 64 && s.all { it in '0'..'9' || it in 'a'..'f' }) s else null
    }

    fun extractGitHubOwnerRepo(apiUrl: String): Pair<String, String>? {
        val prefix = "https://api.github.com/repos/"
        if (!apiUrl.startsWith(prefix)) return null
        val parts = apiUrl.removePrefix(prefix).split('/').filter { it.isNotBlank() }
        if (parts.size < 2) return null
        val owner = parts[0].trim()
        val repo = parts[1].trim().removeSuffix(".git")
        if (owner.isEmpty() || repo.isEmpty()) return null
        return owner to repo
    }

    fun parseGitHubLatestTag(body: String, finalUrl: String): String? {
        runCatching {
            val tag = JSONObject(body).optString("tag_name").trim()
            if (tag.isNotEmpty()) return tag
        }
        val marker = "/releases/tag/"
        val idx = finalUrl.indexOf(marker)
        if (idx < 0) return null
        val tail = finalUrl.substring(idx + marker.length)
        val tag = tail.substringBefore('?').substringBefore('#').substringBefore('/').trim()
        return tag.ifEmpty { null }
    }

    private val sha256Pattern = Regex("sha256:([0-9A-Fa-f]{64})", RegexOption.IGNORE_CASE)
    private val hrefPattern = Regex("href=\"([^\"]+)\"")
    private val relativeTimePattern = Regex("<relative-time[^>]*datetime=\"([^\"]+)\"")

    fun parseGitHubExpandedAssetsHtml(
        html: String,
        owner: String,
        repo: String
    ): Pair<List<GitHubWebAsset>, String?> {
        val relPrefix = "/$owner/$repo/releases/download/".lowercase(Locale.US)
        val absPrefix = "https://github.com$relPrefix"
        val assets = mutableListOf<GitHubWebAsset>()
        var publishedAt: String? = null

        val parts = html.split("<li")
        for (i in 1 until parts.size) {
            val seg = parts[i].substringBefore("</li>")
            if (publishedAt == null) {
                publishedAt = relativeTimePattern.find(seg)?.groupValues?.getOrNull(1)?.trim()?.ifEmpty { null }
            }
            var dlUrl: String? = null
            for (m in hrefPattern.findAll(seg)) {
                val href = m.groupValues[1].trim()
                val lower = href.lowercase(Locale.US)
                if (lower.startsWith(relPrefix) && lower.contains("/releases/download/")) {
                    dlUrl = "https://github.com$href"
                    break
                } else if (lower.startsWith(absPrefix) && lower.contains("/releases/download/")) {
                    dlUrl = href
                    break
                }
            }
            if (dlUrl == null) continue
            val rawName = dlUrl.substringBefore('?').substringBefore('#').substringAfterLast('/')
            if (rawName.isBlank()) continue
            val name = runCatching { java.net.URLDecoder.decode(rawName, "UTF-8") }.getOrDefault(rawName)
            val digest = sha256Pattern.find(seg)?.groupValues?.getOrNull(1)?.let { "sha256:${it.lowercase(Locale.US)}" }
            assets.add(GitHubWebAsset(name = name, downloadUrl = dlUrl, digest = digest))
        }
        return assets to publishedAt
    }

    fun pickAndroidApkAsset(assets: List<GitHubWebAsset>): GitHubWebAsset? {
        val apks = assets.filter { it.name.lowercase(Locale.US).endsWith(".apk") }
        return apks.firstOrNull { it.name.lowercase(Locale.US).contains("takedalive") } ?: apks.firstOrNull()
    }

    private fun fetchGitHubWebFallback(
        owner: String,
        repo: String,
        currentVersion: String
    ): ParsedAndroidUpdate {
        val latestUrl = "https://github.com/$owner/$repo/releases/latest"
        val latestReq = Request.Builder()
            .url(latestUrl)
            .header("User-Agent", "TakedaLive/$currentVersion (Android)")
            .header("Accept", "application/json")
            .build()
        val (rawTag, _) = HttpClients.shared.newCall(latestReq).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP_${resp.code}")
            val finalUrl = resp.request.url.toString()
            val body = resp.body?.string().orEmpty()
            val tag = parseGitHubLatestTag(body, finalUrl) ?: throw IllegalStateException("MISSING_VERSION")
            tag to finalUrl
        }
        val version = rawTag.trim().trimStart('v', 'V')
        require(version.isNotEmpty()) { "MISSING_VERSION" }
        val releasePage = "https://github.com/$owner/$repo/releases/tag/$rawTag"

        var downloadUrl: String? = null
        var assetName: String? = null
        var expectedSha: String? = null
        var publishedAt: String? = null

        runCatching {
            val assetsUrl = "https://github.com/$owner/$repo/releases/expanded_assets/$rawTag"
            val assetsReq = Request.Builder()
                .url(assetsUrl)
                .header("User-Agent", "TakedaLive/$currentVersion (Android)")
                .header("Accept", "text/html")
                .build()
            HttpClients.shared.newCall(assetsReq).execute().use { resp ->
                if (resp.isSuccessful) {
                    val html = resp.body?.string().orEmpty()
                    val (assets, pubAt) = parseGitHubExpandedAssetsHtml(html, owner, repo)
                    publishedAt = pubAt
                    val picked = pickAndroidApkAsset(assets)
                    if (picked != null) {
                        downloadUrl = picked.downloadUrl
                        assetName = picked.name
                        expectedSha = normalizeSha256(picked.digest)
                    }
                }
            }
        }

        return ParsedAndroidUpdate(
            version = version,
            versionCode = null,
            notes = "",
            publishedAt = publishedAt,
            downloadUrl = downloadUrl,
            releasePage = releasePage,
            assetName = assetName,
            expectedSha256 = expectedSha
        )
    }

    fun parseUpdatePayload(body: String, isGitHub: Boolean): ParsedAndroidUpdate {
        val json = JSONObject(body)
        if (isGitHub) {
            val rawVer = json.optString("tag_name").ifBlank { json.optString("name") }
            val version = rawVer.trim().trimStart('v', 'V')
            require(version.isNotEmpty()) { "MISSING_VERSION" }

            val assets = json.optJSONArray("assets")
            var bestUrl: String? = null
            var bestName: String? = null
            var bestSha: String? = null
            if (assets != null) {
                var fallbackUrl: String? = null
                var fallbackName: String? = null
                var fallbackSha: String? = null
                for (i in 0 until assets.length()) {
                    val a = assets.optJSONObject(i) ?: continue
                    val name = a.optString("name")
                    val lower = name.lowercase(Locale.US)
                    if (!lower.endsWith(".apk")) continue
                    val dl = a.optString("browser_download_url").ifBlank { null } ?: continue
                    val sha = normalizeSha256(a.optString("digest").ifBlank { null })
                    if (lower.contains("takedalive")) {
                        bestUrl = dl
                        bestName = name
                        bestSha = sha
                        break
                    } else if (fallbackUrl == null) {
                        fallbackUrl = dl
                        fallbackName = name
                        fallbackSha = sha
                    }
                }
                if (bestUrl == null) {
                    bestUrl = fallbackUrl
                    bestName = fallbackName
                    bestSha = fallbackSha
                }
            }
            return ParsedAndroidUpdate(
                version = version,
                versionCode = null,
                notes = json.optString("body"),
                publishedAt = json.optString("published_at").ifBlank { null },
                downloadUrl = bestUrl,
                releasePage = json.optString("html_url").ifBlank { null },
                assetName = bestName,
                expectedSha256 = bestSha
            )
        }

        val androidObj = json.optJSONObject("android")
        val rawVer = androidObj?.optString("version")?.ifBlank { null }
            ?: json.optString("version").ifBlank { null }
            ?: throw IllegalArgumentException("MISSING_VERSION")
        val version = rawVer.trim().trimStart('v', 'V')
        require(version.isNotEmpty()) { "MISSING_VERSION" }

        val verCode = if (androidObj != null && androidObj.has("version_code")) {
            androidObj.optInt("version_code", 0).takeIf { it > 0 }
        } else {
            null
        }
        val dlUrl = androidObj?.optString("url")?.trim()?.ifBlank { null }
        val assetName = androidObj?.optString("asset_name")?.trim()?.ifBlank { null }
            ?: dlUrl?.substringAfterLast('/')?.substringBefore('?')?.ifBlank { null }
            ?: "TakedaLive-Android.apk"
        val notes = androidObj?.optString("notes")?.ifBlank { null }
            ?: json.optString("notes")
        val releasePage = androidObj?.optString("release_page")?.ifBlank { null }
            ?: json.optString("release_page").ifBlank { null }
        val sha = normalizeSha256(androidObj?.optString("sha256")?.ifBlank { null })

        return ParsedAndroidUpdate(
            version = version,
            versionCode = verCode,
            notes = notes,
            publishedAt = json.optString("published_at").ifBlank { null },
            downloadUrl = dlUrl,
            releasePage = releasePage,
            assetName = assetName,
            expectedSha256 = sha
        )
    }

    fun cleanupOldApks(context: Context) {
        runCatching {
            val dir = File(context.cacheDir, "updates")
            if (dir.exists()) dir.deleteRecursively()
        }
    }

    suspend fun checkNow(
        currentVersion: String,
        currentVersionCode: Int
    ): UpdateUiState = withContext(Dispatchers.IO) {
        val (normUrl, isGitHub) = normalizeUpdateUrl(FIXED_UPDATE_REPO)

        _state.value = UpdateUiState(
            currentVersion = currentVersion,
            status = "checking"
        )

        val reqBuilder = Request.Builder()
            .url(normUrl)
            .header("User-Agent", "TakedaLive/$currentVersion (Android)")
        if (isGitHub) {
            reqBuilder.header("Accept", "application/vnd.github+json")
        }

        var primaryRateLimited = false
        val parsedResult = runCatching {
            HttpClients.shared.newCall(reqBuilder.build()).execute().use { resp ->
                if (!resp.isSuccessful) {
                    val rlZero = resp.header("X-RateLimit-Remaining")?.trim() == "0"
                    if (resp.code == 403 || resp.code == 429 || rlZero) {
                        primaryRateLimited = true
                        throw IllegalStateException("UPDATE_RATE_LIMIT")
                    }
                    throw IllegalStateException("HTTP_${resp.code}")
                }
                val body = resp.body?.string().orEmpty()
                parseUpdatePayload(body, isGitHub)
            }
        }
        val parsed = parsedResult.getOrNull() ?: run {
            val primaryErr = parsedResult.exceptionOrNull()
            val ownerRepo = if (isGitHub) extractGitHubOwnerRepo(normUrl) else null
            if (ownerRepo != null) {
                val fbResult = runCatching {
                    fetchGitHubWebFallback(ownerRepo.first, ownerRepo.second, currentVersion)
                }
                val fbParsed = fbResult.getOrNull()
                if (fbParsed != null) {
                    fbParsed
                } else {
                    val fbMsg = fbResult.exceptionOrNull()?.message ?: primaryErr?.message ?: "CHECK_FAILED"
                    val msg = if (primaryRateLimited && (fbMsg.contains("HTTP_403") || fbMsg.contains("HTTP_429") || fbMsg.contains("UPDATE_RATE_LIMIT"))) {
                        "UPDATE_RATE_LIMIT"
                    } else {
                        fbMsg
                    }
                    val st = UpdateUiState(
                        currentVersion = currentVersion,
                        status = "error",
                        message = msg
                    )
                    _state.value = st
                    return@withContext st
                }
            } else {
                val st = UpdateUiState(
                    currentVersion = currentVersion,
                    status = "error",
                    message = primaryErr?.message ?: "CHECK_FAILED"
                )
                _state.value = st
                return@withContext st
            }
        }

        val newer = isNewerVersion(parsed.version, currentVersion, parsed.versionCode, currentVersionCode)
        val st = UpdateUiState(
            currentVersion = currentVersion,
            status = if (newer) "available" else "up_to_date",
            latestVersion = parsed.version,
            releaseNotes = summarizeReleaseNotes(parsed.notes),
            publishedAt = parsed.publishedAt,
            downloadUrl = parsed.downloadUrl,
            releasePage = parsed.releasePage,
            assetName = parsed.assetName,
            expectedSha256 = parsed.expectedSha256
        )
        _state.value = st
        st
    }

    fun cancelDownload() {
        cancelFlag.set(true)
    }

    suspend fun downloadApk(context: Context): UpdateUiState = withContext(Dispatchers.IO) {
        val cur = _state.value
        val dlUrl = cur.downloadUrl
        if (dlUrl.isNullOrBlank()) {
            val st = cur.copy(status = "error", message = "UPDATE_NO_ASSET")
            _state.value = st
            return@withContext st
        }
        if (cur.status == "downloading") return@withContext cur

        cancelFlag.set(false)
        val updatesDir = File(context.cacheDir, "updates").apply { mkdirs() }
        val apkFile = File(updatesDir, "TakedaLive-update.apk")
        if (apkFile.exists()) apkFile.delete()

        _state.value = cur.copy(
            status = "downloading",
            downloadedBytes = 0L,
            totalBytes = 0L,
            progressPct = 0,
            apkPath = null,
            message = ""
        )

        val req = Request.Builder()
            .url(dlUrl)
            .header("User-Agent", "TakedaLive/${cur.currentVersion} (Android)")
            .build()

        val downloadClient = HttpClients.shared.newBuilder()
            .readTimeout(java.time.Duration.ZERO)
            .build()
        val result = runCatching {
            downloadClient.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) throw IllegalStateException("HTTP_${resp.code}")
                val body = resp.body ?: throw IllegalStateException("EMPTY_BODY")
                val total = body.contentLength().coerceAtLeast(0L)
                val digest = MessageDigest.getInstance("SHA-256")
                val head = ByteArray(4)
                var headLen = 0
                var downloaded = 0L
                var lastEmit = System.currentTimeMillis()
                val buf = ByteArray(16 * 1024)

                FileOutputStream(apkFile).use { out ->
                    body.byteStream().use { inp ->
                        while (true) {
                            if (cancelFlag.get()) {
                                throw InterruptedException("UPDATE_CANCELLED")
                            }
                            val n = inp.read(buf)
                            if (n <= 0) break
                            if (headLen < 4) {
                                val take = minOf(4 - headLen, n)
                                System.arraycopy(buf, 0, head, headLen, take)
                                headLen += take
                            }
                            digest.update(buf, 0, n)
                            out.write(buf, 0, n)
                            downloaded += n
                            val now = System.currentTimeMillis()
                            if (now - lastEmit >= 200L) {
                                lastEmit = now
                                val pct = if (total > 0L) ((downloaded * 100L) / total).toInt().coerceIn(0, 100) else 0
                                _state.value = _state.value.copy(
                                    status = "downloading",
                                    downloadedBytes = downloaded,
                                    totalBytes = total,
                                    progressPct = pct
                                )
                            }
                        }
                    }
                    out.flush()
                }

                val isZip = headLen == 4 &&
                    head[0] == 0x50.toByte() &&
                    head[1] == 0x4B.toByte() &&
                    head[2] == 0x03.toByte() &&
                    head[3] == 0x04.toByte()
                if (!isZip) {
                    apkFile.delete()
                    throw IllegalStateException("UPDATE_INVALID_APK")
                }

                val actualSha = digest.digest().joinToString("") { "%02x".format(it) }
                val expected = cur.expectedSha256
                if (!expected.isNullOrBlank() && !actualSha.equals(expected, ignoreCase = true)) {
                    apkFile.delete()
                    throw IllegalStateException("UPDATE_SHA256_MISMATCH")
                }

                _state.value.copy(
                    status = "ready_to_install",
                    downloadedBytes = downloaded,
                    totalBytes = if (total > 0L) total else downloaded,
                    progressPct = 100,
                    apkPath = apkFile.absolutePath,
                    message = ""
                )
            }
        }

        val finalState = result.getOrElse { err ->
            if (apkFile.exists()) apkFile.delete()
            if (err is InterruptedException) {
                cur.copy(
                    status = "available",
                    downloadedBytes = 0L,
                    progressPct = 0,
                    apkPath = null,
                    message = "UPDATE_CANCELLED"
                )
            } else {
                cur.copy(
                    status = "error",
                    downloadedBytes = 0L,
                    progressPct = 0,
                    apkPath = null,
                    message = err.message ?: "DOWNLOAD_FAILED"
                )
            }
        }
        _state.value = finalState
        finalState
    }

    fun installApk(activity: Activity, apkFile: File): InstallResult {
        if (!apkFile.isFile) return InstallResult.ERROR
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
            !activity.packageManager.canRequestPackageInstalls()
        ) {
            pendingInstallFile = apkFile
            return InstallResult.NEED_PERMISSION
        }
        return runCatching {
            val uri = FileProvider.getUriForFile(
                activity,
                "${activity.packageName}.fileprovider",
                apkFile
            )
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            activity.startActivity(intent)
            InstallResult.LAUNCHED
        }.getOrElse { InstallResult.ERROR }
    }

    fun buildUnknownSourcesIntent(context: Context): Intent =
        Intent(
            Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
            Uri.parse("package:${context.packageName}")
        )
}
