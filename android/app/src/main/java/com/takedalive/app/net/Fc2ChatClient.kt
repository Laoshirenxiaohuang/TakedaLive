package com.takedalive.app.net

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import okhttp3.FormBody
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject
import java.net.URLEncoder
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicLong

data class ChatMessage(
    val id: String,
    val timestamp: String,
    val userName: String,
    val text: String,
    val anonymous: Boolean,
    val isSystem: Boolean,
    val color: String = "black",
    val size: String = "middle",
    val userHash: String? = null,
    val sysCode: String? = null,
    val sysArg: String? = null
)

data class Fc2ChatState(
    val domain: String,
    val roomId: String,
    val status: String, // "disconnected" | "connecting" | "waiting_online" | "connected" | "error"
    val statusDetail: String,
    val roomTitle: String = "",
    val roomInfo: String = "",
    val hostName: String = "",
    val isPublish: Boolean = false,
    val userCount: Long = 0,
    val connectedWs: Boolean = false
)

private data class MemberInfo(
    val title: String,
    val info: String,
    val hostName: String,
    val isPublish: Boolean,
    val channelVersion: String,
    val orz: String,
    val userCount: Long
)

private data class ControlServerResp(
    val status: Int,
    val message: String?,
    val url: String?,
    val controlToken: String?,
    val orz: String?
)

class Fc2ChatClient(
    initialDomain: String,
    initialRoomId: String,
    private val onArchivableMessage: ((roomId: String, msg: ChatMessage) -> Unit)? = null
) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val seq = AtomicLong(1L)
    private val msgIdGen = AtomicLong(1L)

    @Volatile private var domain: String = initialDomain.trimEnd('/')
    @Volatile private var roomId: String = initialRoomId.trim()
    @Volatile private var persistedOrz: String = ""
    @Volatile private var activeWs: WebSocket? = null
    @Volatile private var connectComplete: Boolean = false
    @Volatile private var pcUsers: Long = 0L
    @Volatile private var mobileUsers: Long = 0L
    @Volatile private var pendingHbId: Long? = null
    @Volatile private var pendingHbSentAt: Long = 0L
    @Volatile private var supervisorJob: Job? = null
    @Volatile private var hbJob: Job? = null
    @Volatile private var sessionSignal: CompletableDeferred<Unit>? = null

    private val pendingReplies = ConcurrentHashMap<Long, CompletableDeferred<Result<Unit>>>()
    private val queuedSends = mutableListOf<Pair<JSONObject, CompletableDeferred<Result<Unit>>>>()
    private val historyLock = Any()
    private val historyList = ArrayDeque<ChatMessage>(MAX_HISTORY)

    private val _state = MutableStateFlow(
        Fc2ChatState(
            domain = domain,
            roomId = roomId,
            status = "connecting",
            statusDetail = ""
        )
    )
    val state: StateFlow<Fc2ChatState> = _state.asStateFlow()

    private val _messages = MutableStateFlow<List<ChatMessage>>(emptyList())
    val messages: StateFlow<List<ChatMessage>> = _messages.asStateFlow()

    fun start() {
        if (supervisorJob?.isActive == true) return
        supervisorJob = scope.launch { runSupervisorLoop() }
    }

    fun switchRoom(newDomain: String, newRoomId: String) {
        val cleanDomain = newDomain.trim().trimEnd('/').ifBlank { "https://guangdongvideo.com" }
        val cleanRoom = newRoomId.trim()
        if (cleanRoom.isEmpty()) return
        domain = cleanDomain
        roomId = cleanRoom
        persistedOrz = ""
        synchronized(historyLock) {
            historyList.clear()
            _messages.value = emptyList()
        }
        reconnect()
    }

    fun reconnect() {
        runCatching { activeWs?.cancel() }
        sessionSignal?.complete(Unit)
    }

    fun getAllMessages(): List<ChatMessage> = synchronized(historyLock) {
        historyList.toList()
    }

    fun shutdown() {
        runCatching { activeWs?.cancel() }
        scope.cancel()
    }

    suspend fun sendComment(
        comment: String,
        userName: String?,
        anonymous: Boolean
    ): Result<Unit> {
        val text = comment.trim()
        if (text.isEmpty()) return Result.failure(IllegalArgumentException("FC2_EMPTY_COMMENT"))
        if (!_state.value.connectedWs) {
            return Result.failure(IllegalStateException("FC2_OFFLINE"))
        }

        val id = msgIdGen.getAndIncrement()
        val payload = buildSendCommentPayload(
            msgId = id,
            comment = text,
            userName = userName,
            anonymous = anonymous,
            lang = "ja",
            size = "middle",
            color = "black"
        )
        val deferred = CompletableDeferred<Result<Unit>>()

        val ws = activeWs
        if (ws == null) {
            return Result.failure(IllegalStateException("FC2_DISCONNECTED"))
        }
        if (!connectComplete) {
            synchronized(queuedSends) {
                queuedSends.add(payload to deferred)
            }
        } else {
            pendingReplies[id] = deferred
            if (!ws.send(payload.toString())) {
                pendingReplies.remove(id)
                reconnect()
                return Result.failure(IllegalStateException("FC2_DISCONNECTED"))
            }
        }

        val result = withTimeoutOrNull(10_000L) { deferred.await() }
        if (result == null) {
            pendingReplies.remove(id)
            reconnect()
            return Result.failure(IllegalStateException("FC2_SEND_TIMEOUT"))
        }
        return result
    }

    private suspend fun runSupervisorLoop() {
        while (scope.isActive) {
            val curDomain = domain
            val curRoom = roomId

            _state.value = _state.value.copy(
                domain = curDomain,
                roomId = curRoom,
                status = "connecting",
                statusDetail = curRoom,
                connectedWs = false
            )

            // 1) Fetch memberApi.php
            val memberRes = runCatching { fetchMemberApi(curDomain, curRoom) }
            val member = memberRes.getOrNull()
            if (member == null) {
                _state.value = _state.value.copy(
                    status = "error",
                    statusDetail = memberRes.exceptionOrNull()?.message.orEmpty(),
                    connectedWs = false
                )
                waitReconnect(10_000L)
                continue
            }

            _state.value = _state.value.copy(
                roomTitle = member.title,
                roomInfo = member.info,
                hostName = member.hostName,
                isPublish = member.isPublish,
                userCount = member.userCount
            )

            // 2) Fetch getControlServer.php
            val orzToUse = persistedOrz.ifBlank { member.orz }
            val ctrlRes = runCatching {
                fetchControlServer(curDomain, curRoom, member, orzToUse)
            }
            val ctrl = ctrlRes.getOrNull()
            if (ctrl == null) {
                _state.value = _state.value.copy(
                    status = "error",
                    statusDetail = ctrlRes.exceptionOrNull()?.message.orEmpty(),
                    connectedWs = false
                )
                waitReconnect(10_000L)
                continue
            }

            if (ctrl.status != 0) {
                persistedOrz = ""
                val reason = ctrl.message ?: "status=${ctrl.status}"
                val isOffline = ctrl.status == 11 || reason.lowercase(Locale.US).contains("no channel")
                _state.value = _state.value.copy(
                    status = if (isOffline) "waiting_online" else "error",
                    statusDetail = reason,
                    connectedWs = false
                )
                waitReconnect(10_000L)
                continue
            }

            if (!ctrl.orz.isNullOrBlank()) {
                persistedOrz = ctrl.orz
            }

            val wsBase = ctrl.url
            val token = ctrl.controlToken
            if (wsBase.isNullOrBlank() || token.isNullOrBlank()) {
                waitReconnect(10_000L)
                continue
            }

            val encodedToken = URLEncoder.encode(token, "UTF-8")
            val wsUrl = "$wsBase?control_token=$encodedToken"
            val signal = CompletableDeferred<Unit>()
            sessionSignal = signal
            connectComplete = false
            pendingHbId = null
            pcUsers = 0L
            mobileUsers = 0L
            msgIdGen.set(1L)

            val wsReq = Request.Builder()
                .url(wsUrl)
                .header("Origin", curDomain)
                .header("User-Agent", HttpClients.DESKTOP_UA)
                .build()

            val ws = HttpClients.ws.newWebSocket(wsReq, object : WebSocketListener() {
                override fun onOpen(webSocket: WebSocket, response: Response) {
                    if (sessionSignal !== signal) return
                    activeWs = webSocket
                    _state.value = _state.value.copy(
                        status = "connected",
                        statusDetail = curRoom,
                        connectedWs = true,
                        isPublish = true
                    )
                    pushMessage(
                        curRoom,
                        ChatMessage(
                            id = nextId(),
                            timestamp = nowHms(),
                            userName = "System",
                            text = curRoom,
                            anonymous = false,
                            isSystem = true,
                            sysCode = "connected",
                            sysArg = curRoom
                        )
                    )
                    startHeartbeat(webSocket, signal)
                }

                override fun onMessage(webSocket: WebSocket, text: String) {
                    if (sessionSignal !== signal) return
                    handleIncomingFrame(webSocket, curRoom, text)
                }

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                    if (sessionSignal === signal) {
                        signal.complete(Unit)
                    }
                }

                override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                    if (sessionSignal === signal) {
                        signal.complete(Unit)
                    }
                }
            })
            activeWs = ws

            signal.await()
            hbJob?.cancel()
            hbJob = null
            activeWs = null
            connectComplete = false
            failAllPending()

            if (curRoom != roomId || curDomain != domain) {
                continue
            }

            _state.value = _state.value.copy(
                connectedWs = false,
                status = "connecting",
                statusDetail = roomId
            )
            delay(3_000L)
        }
    }

    private suspend fun waitReconnect(ms: Long) {
        val sig = CompletableDeferred<Unit>()
        sessionSignal = sig
        withTimeoutOrNull(ms) { sig.await() }
    }

    private fun startHeartbeat(ws: WebSocket, signal: CompletableDeferred<Unit>) {
        hbJob?.cancel()
        hbJob = scope.launch {
            var nextHbAt = System.currentTimeMillis() + 30_000L
            while (isActive && !signal.isCompleted) {
                delay(2_000L)
                val now = System.currentTimeMillis()
                val waitingId = pendingHbId
                if (waitingId != null && now - pendingHbSentAt > 10_000L) {
                    runCatching { ws.cancel() }
                    signal.complete(Unit)
                    break
                }
                if (now >= nextHbAt) {
                    if (pendingHbId != null) {
                        runCatching { ws.cancel() }
                        signal.complete(Unit)
                        break
                    }
                    val hid = msgIdGen.getAndIncrement()
                    val hb = JSONObject()
                        .put("id", hid)
                        .put("name", "heartbeat")
                        .put("arguments", JSONObject())
                    if (!ws.send(hb.toString())) {
                        signal.complete(Unit)
                        break
                    }
                    pendingHbId = hid
                    pendingHbSentAt = now
                    nextHbAt = now + 30_000L
                }
            }
        }
    }

    private fun handleIncomingFrame(ws: WebSocket, curRoom: String, raw: String) {
        val root = runCatching { JSONObject(raw) }.getOrNull() ?: return
        val name = root.optString("name")
        val args = root.optJSONObject("arguments") ?: JSONObject()

        when (name) {
            "_response_" -> {
                val id = root.optLong("id", 0L)
                if (pendingHbId == id) pendingHbId = null
                val status = args.optInt("status", -1)
                val reply = pendingReplies.remove(id)
                if (reply != null) {
                    if (status == 0) {
                        reply.complete(Result.success(Unit))
                    } else {
                        reply.complete(Result.failure(IllegalStateException("FC2_SEND_REJECTED:$status")))
                    }
                }
            }
            "connect_complete" -> {
                connectComplete = true
                val toFlush = synchronized(queuedSends) {
                    val copy = queuedSends.toList()
                    queuedSends.clear()
                    copy
                }
                for ((payload, reply) in toFlush) {
                    val pid = payload.optLong("id", 0L)
                    pendingReplies[pid] = reply
                    if (!ws.send(payload.toString())) {
                        pendingReplies.remove(pid)
                        reply.complete(Result.failure(IllegalStateException("FC2_DISCONNECTED")))
                        reconnect()
                        break
                    }
                }
            }
            "comment" -> {
                val arr = args.optJSONArray("comments")
                if (arr != null) {
                    for (i in 0 until arr.length()) {
                        val c = arr.optJSONObject(i) ?: continue
                        pushMessage(curRoom, parseFc2Comment(nextId(), c))
                    }
                } else if (args.has("comment")) {
                    pushMessage(curRoom, parseFc2Comment(nextId(), args))
                }
            }
            "user_count", "connect_data" -> {
                val hasPc = args.has("pc_user_count")
                val hasMob = args.has("mobile_user_count")
                if (hasPc || hasMob) {
                    if (hasPc) pcUsers = args.optLong("pc_user_count", pcUsers)
                    if (hasMob) mobileUsers = args.optLong("mobile_user_count", mobileUsers)
                    _state.value = _state.value.copy(userCount = pcUsers + mobileUsers)
                } else if (args.has("user_count")) {
                    _state.value = _state.value.copy(userCount = args.optLong("user_count", 0L))
                } else if (args.has("count")) {
                    _state.value = _state.value.copy(userCount = args.optLong("count", 0L))
                }
            }
            "admin_message" -> {
                val m = args.optString("message")
                if (m.isNotBlank()) {
                    pushMessage(
                        curRoom,
                        ChatMessage(
                            id = nextId(),
                            timestamp = nowHms(),
                            userName = "FC2",
                            text = decodeHtmlEntities(m),
                            anonymous = false,
                            isSystem = true,
                            sysCode = "admin_notice"
                        )
                    )
                }
            }
            "move_server" -> {
                reconnect()
            }
        }
    }

    private fun pushMessage(curRoom: String, msg: ChatMessage) {
        if (isArchivableMessage(msg)) {
            onArchivableMessage?.invoke(curRoom, msg)
        }
        synchronized(historyLock) {
            while (historyList.size >= MAX_HISTORY) {
                historyList.removeFirst()
            }
            historyList.addLast(msg)
            _messages.value = historyList.toList()
        }
    }

    private fun failAllPending() {
        val err = Result.failure<Unit>(IllegalStateException("FC2_DISCONNECTED"))
        pendingReplies.values.forEach { it.complete(err) }
        pendingReplies.clear()
        synchronized(queuedSends) {
            queuedSends.forEach { it.second.complete(err) }
            queuedSends.clear()
        }
    }

    private fun fetchMemberApi(curDomain: String, curRoom: String): MemberInfo {
        val url = "$curDomain/api/memberApi.php"
        val body = FormBody.Builder()
            .add("channel", "1")
            .add("profile", "1")
            .add("user", "1")
            .add("streamid", curRoom)
            .build()
        val req = Request.Builder()
            .url(url)
            .header("User-Agent", HttpClients.DESKTOP_UA)
            .header("Referer", "$curDomain/$curRoom/")
            .post(body)
            .build()
        HttpClients.shared.newCall(req).execute().use { resp ->
            val text = resp.body?.string().orEmpty()
            val data = JSONObject(text).optJSONObject("data") ?: JSONObject()
            val ch = data.optJSONObject("channel_data") ?: JSONObject()
            val prof = data.optJSONObject("profile_data") ?: JSONObject()
            val user = data.optJSONObject("user_data") ?: JSONObject()

            val publishRaw = ch.opt("is_publish")?.toString() ?: "0"
            val countRaw = ch.opt("count")?.toString() ?: "0"
            return MemberInfo(
                title = ch.optString("title", ""),
                info = ch.optString("info", ""),
                hostName = prof.optString("name", ""),
                isPublish = publishRaw == "1",
                channelVersion = ch.opt("version")?.toString()?.ifBlank { "00000000" } ?: "00000000",
                orz = user.optString("orz", ""),
                userCount = countRaw.toLongOrNull() ?: 0L
            )
        }
    }

    private fun fetchControlServer(
        curDomain: String,
        curRoom: String,
        member: MemberInfo,
        orz: String
    ): ControlServerResp {
        val url = "$curDomain/api/getControlServer.php"
        val body = FormBody.Builder()
            .add("channel_id", curRoom)
            .add("mode", "play")
            .add("orz", orz)
            .add("channel_version", member.channelVersion)
            .add("client_version", "2.2.1 [1]")
            .add("client_type", "pc")
            .add("client_app", "browser_hls")
            .add("ipv6", "")
            .add("comment", "2")
            .build()
        val req = Request.Builder()
            .url(url)
            .header("User-Agent", HttpClients.DESKTOP_UA)
            .header("Referer", "$curDomain/$curRoom/")
            .header("Origin", curDomain)
            .post(body)
            .build()
        HttpClients.shared.newCall(req).execute().use { resp ->
            val text = resp.body?.string().orEmpty()
            val j = JSONObject(text)
            return ControlServerResp(
                status = j.optInt("status", -1),
                message = j.optString("message").takeIf { it.isNotBlank() && it != "null" },
                url = j.optString("url").takeIf { it.isNotBlank() && it != "null" },
                controlToken = j.optString("control_token").takeIf { it.isNotBlank() && it != "null" },
                orz = j.optString("orz").takeIf { it.isNotBlank() && it != "null" }
            )
        }
    }

    private fun nextId(): String = seq.getAndIncrement().toString()

    companion object {
        const val MAX_HISTORY = 2000

        fun nowHms(): String =
            SimpleDateFormat("HH:mm:ss", Locale.US).format(Date())

        fun unixToLocalHms(rawTs: Long): String {
            val ms = if (rawTs > 10_000_000_000L) rawTs else rawTs * 1000L
            return SimpleDateFormat("HH:mm:ss", Locale.US).format(Date(ms))
        }

        fun escapeFc2Text(input: String): String =
            input.replace("&", "&amp;").replace("<", "&lt;")

        fun decodeHtmlEntities(input: String): String = input
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#039;", "'")
            .replace("&#39;", "'")

        fun sanitizeRoomSlug(roomId: String): String {
            val s = roomId.filter { it.isLetterOrDigit() && it.code < 128 || it == '_' || it == '-' }.take(40)
            return s.ifEmpty { "room" }
        }

        fun isArchivableMessage(msg: ChatMessage): Boolean =
            !msg.isSystem || msg.sysCode == "admin_notice"

        fun isHostMessage(msg: ChatMessage, hostName: String): Boolean =
            !msg.isSystem && !msg.anonymous && hostName.isNotBlank() && msg.userName == hostName

        fun formatChatLine(msg: ChatMessage): String {
            val cleanText = msg.text.replace('\r', ' ').replace('\n', ' ').trim()
            if (msg.isSystem) {
                if (msg.sysCode == "admin_notice") {
                    return "[${msg.timestamp}] [FC2公告] $cleanText"
                }
                return "[${msg.timestamp}] [${msg.userName.trim()}] $cleanText"
            }
            val name = msg.userName.trim()
            return if (msg.anonymous) {
                if (name.isEmpty()) "[${msg.timestamp}] [匿名] $cleanText"
                else "[${msg.timestamp}] [匿名/$name] $cleanText"
            } else {
                "[${msg.timestamp}] $name: $cleanText"
            }
        }

        fun buildSendCommentPayload(
            msgId: Long,
            comment: String,
            userName: String? = null,
            anonymous: Boolean = true,
            lang: String = "ja",
            size: String = "middle",
            color: String = "black"
        ): JSONObject {
            val cleanText = comment.trim()
            require(cleanText.isNotEmpty()) { "FC2_EMPTY_COMMENT" }
            val nick = userName?.trim().takeUnless { it.isNullOrEmpty() } ?: "匿名"
            val args = JSONObject()
                .put("user_name", escapeFc2Text(nick))
                .put("comment", escapeFc2Text(cleanText))
                .put("lang", lang)
                .put("size", size)
                .put("color", color)
                .put("image", "")
                .put("anonymous", if (anonymous) 1 else 0)
            return JSONObject()
                .put("id", msgId)
                .put("name", "send_comment")
                .put("arguments", args)
        }

        fun parseFc2Comment(id: String, c: JSONObject): ChatMessage {
            val rawUser = c.optString("user_name", "").trim()
            val isAnonPlaceholder = rawUser.equals("[anonymous]", ignoreCase = true)
            val anon = when {
                c.has("anonymous") -> {
                    val v = c.opt("anonymous")
                    when (v) {
                        is Boolean -> v
                        is Number -> v.toInt() != 0
                        else -> v?.toString()?.toIntOrNull()?.let { it != 0 } ?: (rawUser.isEmpty() || isAnonPlaceholder)
                    }
                }
                else -> rawUser.isEmpty() || isAnonPlaceholder
            }
            val userName = if (rawUser.isEmpty() || isAnonPlaceholder) "" else decodeHtmlEntities(rawUser)
            val text = decodeHtmlEntities(c.optString("comment", ""))
            val isSystem = c.has("system_comment") && !c.isNull("system_comment")
            val ts = if (c.has("timestamp") && !c.isNull("timestamp")) {
                unixToLocalHms(c.optLong("timestamp", 0L))
            } else {
                nowHms()
            }
            val hash = when {
                c.has("hash") && !c.isNull("hash") -> c.optString("hash")
                c.has("user_id_hash") && !c.isNull("user_id_hash") -> c.optString("user_id_hash")
                else -> null
            }
            return ChatMessage(
                id = id,
                timestamp = ts,
                userName = userName,
                text = text,
                anonymous = anon,
                isSystem = isSystem,
                color = c.optString("color", "black").ifBlank { "black" },
                size = c.optString("size", "middle").ifBlank { "middle" },
                userHash = hash
            )
        }
    }
}
