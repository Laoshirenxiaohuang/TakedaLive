use anyhow::{anyhow, Context, Result};
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tokio::time::{interval, sleep, Duration, Instant};
use tokio_tungstenite::tungstenite::{self, Message};

use crate::proxy::{connect_ws_with_proxy, DynamicProxy};
use crate::util::{next_id, now_hms, now_ymd, now_ymd_dash, unix_secs_to_local_hms};

const MAX_HISTORY: usize = 2000;
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub timestamp: String,
    pub user_name: String,
    pub text: String,
    pub anonymous: bool,
    pub is_system: bool,
    pub color: String,
    pub size: String,
    pub user_hash: Option<String>,
    pub sys_code: Option<String>,
    pub sys_arg: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fc2ChatState {
    pub domain: String,
    pub room_id: String,
    pub status: String, // "disconnected" | "connecting" | "waiting_online" | "connected" | "error"
    pub status_detail: String,
    pub room_title: String,
    pub room_info: String,
    pub host_name: String,
    pub is_publish: bool,
    pub user_count: u64,
    pub connected_ws: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OutgoingComment {
    pub comment: String,
    pub user_name: Option<String>,
    pub anonymous: Option<bool>,
    pub lang: Option<String>,
    pub size: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug)]
pub enum ChatCommand {
    Send(OutgoingComment, tokio::sync::oneshot::Sender<Result<()>>),
    SwitchRoom { domain: String, room_id: String },
    Reconnect,
}

pub struct Fc2ChatHandle {
    pub state: Arc<RwLock<Fc2ChatState>>,
    pub history: Arc<RwLock<VecDeque<ChatMessage>>>,
    pub auto_save_chat: Arc<AtomicBool>,
    pub cmd_tx: mpsc::Sender<ChatCommand>,
}

impl Fc2ChatHandle {
    pub fn spawn(
        http: Client,
        domain: String,
        room_id: String,
        proxy: DynamicProxy,
        chat_logs_dir: PathBuf,
        auto_save_chat: Arc<AtomicBool>,
        event_tx: broadcast::Sender<serde_json::Value>,
    ) -> Self {
        let state = Arc::new(RwLock::new(Fc2ChatState {
            domain: domain.clone(),
            room_id: room_id.clone(),
            status: "connecting".into(),
            status_detail: "初始化 FC2 聊天室连接...".into(),
            room_title: String::new(),
            room_info: String::new(),
            host_name: String::new(),
            is_publish: false,
            user_count: 0,
            connected_ws: false,
        }));
        let history = Arc::new(RwLock::new(VecDeque::with_capacity(MAX_HISTORY)));
        let (cmd_tx, cmd_rx) = mpsc::channel::<ChatCommand>(64);

        let st = state.clone();
        let hist = history.clone();
        let auto_save_task = auto_save_chat.clone();
        tokio::spawn(async move {
            run_chat_supervisor(
                http,
                domain,
                room_id,
                proxy,
                chat_logs_dir,
                auto_save_task,
                st,
                hist,
                cmd_rx,
                event_tx,
            )
            .await;
        });

        Self {
            state,
            history,
            auto_save_chat,
            cmd_tx,
        }
    }

    pub async fn send_comment(&self, msg: OutgoingComment) -> Result<()> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.cmd_tx
            .send(ChatCommand::Send(msg, tx))
            .await
            .map_err(|_| anyhow!("FC2_NOT_RUNNING"))?;
        match tokio::time::timeout(Duration::from_secs(10), rx).await {
            Ok(Ok(res)) => res,
            Ok(Err(_)) => Err(anyhow!("FC2_DISCONNECTED")),
            Err(_) => {
                log_warn!("FC2 send_comment timed out after 10s; triggering reconnect");
                let _ = self.cmd_tx.try_send(ChatCommand::Reconnect);
                Err(anyhow!("FC2_SEND_TIMEOUT"))
            }
        }
    }

    pub async fn switch_room(&self, domain: String, room_id: String) -> Result<()> {
        self.cmd_tx
            .send(ChatCommand::SwitchRoom { domain, room_id })
            .await
            .map_err(|_| anyhow!("聊天室后台任务未运行"))
    }

    pub async fn reconnect(&self) -> Result<()> {
        self.cmd_tx
            .send(ChatCommand::Reconnect)
            .await
            .map_err(|_| anyhow!("聊天室后台任务未运行"))
    }
}

struct MemberInfo {
    title: String,
    info: String,
    host_name: String,
    is_publish: bool,
    channel_version: String,
    orz: String,
    user_count: u64,
}

async fn fetch_member_api(http: &Client, domain: &str, room_id: &str) -> Result<MemberInfo> {
    let url = format!("{}/api/memberApi.php", domain.trim_end_matches('/'));
    let resp = http
        .post(&url)
        .header("User-Agent", UA)
        .header("Referer", format!("{}/{}/", domain.trim_end_matches('/'), room_id))
        .form(&[
            ("channel", "1"),
            ("profile", "1"),
            ("user", "1"),
            ("streamid", room_id),
        ])
        .send()
        .await
        .context("请求 memberApi.php 失败")?;

    let val: serde_json::Value = resp.json().await.context("解析 memberApi.php JSON 失败")?;
    let data = val.get("data").cloned().unwrap_or(serde_json::Value::Null);
    let ch = data.get("channel_data").cloned().unwrap_or(serde_json::Value::Null);
    let prof = data.get("profile_data").cloned().unwrap_or(serde_json::Value::Null);
    let user = data.get("user_data").cloned().unwrap_or(serde_json::Value::Null);

    let title = ch.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let info = ch.get("info").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let host_name = prof.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let is_publish = ch
        .get("is_publish")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0)
        == 1;
    let channel_version = ch
        .get("version")
        .and_then(|v| v.as_str().map(|s| s.to_string()).or_else(|| v.as_i64().map(|n| n.to_string())))
        .unwrap_or_else(|| "00000000".to_string());
    let orz = user.get("orz").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let user_count = ch
        .get("count")
        .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0);

    Ok(MemberInfo {
        title,
        info,
        host_name,
        is_publish,
        channel_version,
        orz,
        user_count,
    })
}

#[derive(Debug, Deserialize)]
struct ControlServerResp {
    status: i64,
    message: Option<String>,
    url: Option<String>,
    control_token: Option<String>,
    orz: Option<String>,
}

async fn fetch_control_server(
    http: &Client,
    domain: &str,
    room_id: &str,
    member: &MemberInfo,
    orz: &str,
) -> Result<ControlServerResp> {
    let url = format!("{}/api/getControlServer.php", domain.trim_end_matches('/'));
    let resp = http
        .post(&url)
        .header("User-Agent", UA)
        .header("Referer", format!("{}/{}/", domain.trim_end_matches('/'), room_id))
        .header("Origin", domain.trim_end_matches('/'))
        .form(&[
            ("channel_id", room_id),
            ("mode", "play"),
            ("orz", orz),
            ("channel_version", member.channel_version.as_str()),
            ("client_version", "2.2.1 [1]"),
            ("client_type", "pc"),
            ("client_app", "browser_hls"),
            ("ipv6", ""),
            ("comment", "2"),
        ])
        .send()
        .await
        .context("请求 getControlServer.php 失败")?;

    let parsed: ControlServerResp = resp
        .json()
        .await
        .context("解析 getControlServer.php JSON 失败")?;
    Ok(parsed)
}

pub fn sanitize_room_slug(room_id: &str) -> String {
    let s: String = room_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(40)
        .collect();
    if s.is_empty() {
        "room".to_string()
    } else {
        s
    }
}

pub fn is_archivable_message(msg: &ChatMessage) -> bool {
    !msg.is_system || msg.sys_code.as_deref() == Some("admin_notice")
}

pub fn format_chat_line(msg: &ChatMessage) -> String {
    let clean_text = msg
        .text
        .replace('\r', " ")
        .replace('\n', " ")
        .trim()
        .to_string();
    if msg.is_system {
        if msg.sys_code.as_deref() == Some("admin_notice") {
            return format!("[{}] [FC2公告] {}", msg.timestamp, clean_text);
        }
        return format!("[{}] [{}] {}", msg.timestamp, msg.user_name.trim(), clean_text);
    }
    let name = msg.user_name.trim();
    if msg.anonymous {
        if name.is_empty() {
            format!("[{}] [匿名] {}", msg.timestamp, clean_text)
        } else {
            format!("[{}] [匿名/{}] {}", msg.timestamp, name, clean_text)
        }
    } else {
        format!("[{}] {}: {}", msg.timestamp, name, clean_text)
    }
}

pub fn append_chat_log_line(dir: &Path, room_id: &str, msg: &ChatMessage) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).context("create chat_logs dir")?;
    let file_name = format!("fc2_{}_{}_auto.txt", sanitize_room_slug(room_id), now_ymd());
    let path = dir.join(file_name);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .context("open chat auto-log file")?;
    let is_empty = file.metadata().map(|m| m.len() == 0).unwrap_or(false);
    if is_empty {
        let header = format!(
            "# TakedaLive FC2 Chat Auto-Log | Room: {} | Date: {}\n",
            room_id,
            now_ymd_dash()
        );
        file.write_all(header.as_bytes())
            .context("write chat auto-log header")?;
    }
    let line = format!("{}\n", format_chat_line(msg));
    file.write_all(line.as_bytes())
        .context("write chat auto-log line")?;
    file.flush().context("flush chat auto-log file")?;
    Ok(path)
}

async fn push_chat_message(
    history: &Arc<RwLock<VecDeque<ChatMessage>>>,
    event_tx: &broadcast::Sender<serde_json::Value>,
    chat_logs_dir: &Path,
    room_id: &str,
    auto_save_chat: &AtomicBool,
    msg: ChatMessage,
) {
    if auto_save_chat.load(Ordering::Relaxed) && is_archivable_message(&msg) {
        if let Err(e) = append_chat_log_line(chat_logs_dir, room_id, &msg) {
            log_warn!("Failed to append chat auto-log: {}", e);
        }
    }
    {
        let mut h = history.write().await;
        if h.len() >= MAX_HISTORY {
            h.pop_front();
        }
        h.push_back(msg.clone());
    }
    let _ = event_tx.send(serde_json::json!({
        "type": "chat_message",
        "data": msg
    }));
}

async fn broadcast_chat_state(
    state: &Arc<RwLock<Fc2ChatState>>,
    event_tx: &broadcast::Sender<serde_json::Value>,
) {
    let snapshot = state.read().await.clone();
    let _ = event_tx.send(serde_json::json!({
        "type": "chat_state",
        "data": snapshot
    }));
}

#[derive(Debug, PartialEq, Eq)]
enum WsExit {
    Reconnect,
    SwitchRoom,
    Shutdown,
}

async fn send_comment_frame<W>(
    write: &mut W,
    msg_id: &mut u64,
    outgoing: OutgoingComment,
    reply: tokio::sync::oneshot::Sender<Result<()>>,
    pending_replies: &mut std::collections::HashMap<u64, tokio::sync::oneshot::Sender<Result<()>>>,
) -> bool
where
    W: Sink<Message, Error = tungstenite::Error> + Unpin,
{
    let sent_id = *msg_id;
    let payload = match build_send_comment_payload(sent_id, &outgoing) {
        Ok(p) => p,
        Err(e) => {
            let _ = reply.send(Err(e));
            return true;
        }
    };
    *msg_id += 1;
    let is_anon = outgoing.anonymous.unwrap_or(true);
    let lang = normalize_lang(outgoing.lang.as_deref());
    let chars = outgoing.comment.trim().chars().count();
    log_info!(
        "FC2 sending comment id={} anon={} lang={} chars={}",
        sent_id, is_anon, lang, chars
    );
    if let Err(e) = write.send(Message::Text(payload.to_string())).await {
        log_warn!("FC2 send_comment WS write error: {}", e);
        let _ = reply.send(Err(anyhow!("FC2_DISCONNECTED:{}", e)));
        return false;
    }
    pending_replies.insert(sent_id, reply);
    true
}

async fn drive_ws_session<S>(
    ws_stream: S,
    domain: &mut String,
    room_id: &mut String,
    chat_logs_dir: &Path,
    auto_save_chat: &AtomicBool,
    state: &Arc<RwLock<Fc2ChatState>>,
    history: &Arc<RwLock<VecDeque<ChatMessage>>>,
    cmd_rx: &mut mpsc::Receiver<ChatCommand>,
    event_tx: &broadcast::Sender<serde_json::Value>,
    hb_interval: Duration,
    hb_timeout: Duration,
) -> WsExit
where
    S: Stream<Item = Result<Message, tungstenite::Error>>
        + Sink<Message, Error = tungstenite::Error>
        + Unpin,
{
    let current_room = room_id.clone();
    let (mut write, mut read) = ws_stream.split();
    let mut msg_id: u64 = 1;
    let mut connect_complete = false;
    let mut pc_users: u64 = 0;
    let mut mobile_users: u64 = 0;
    let mut pending_hb: Option<(u64, Instant)> = None;
    let mut pending_replies: std::collections::HashMap<
        u64,
        tokio::sync::oneshot::Sender<Result<()>>,
    > = std::collections::HashMap::new();
    let mut queued_sends: Vec<(OutgoingComment, tokio::sync::oneshot::Sender<Result<()>>)> =
        Vec::new();
    let mut hb_timer = interval(hb_interval);
    hb_timer.tick().await; // consume initial tick
    let check_period = (hb_timeout / 2)
        .min(Duration::from_secs(2))
        .max(Duration::from_millis(20));
    let mut hb_check = interval(check_period);
    hb_check.tick().await; // consume initial tick

    let mut exit = WsExit::Reconnect;

    loop {
        tokio::select! {
            _ = hb_timer.tick() => {
                if let Some((hid, _)) = pending_hb {
                    log_warn!("FC2 previous heartbeat unacknowledged (id={}), reconnecting...", hid);
                    break;
                }
                let hb_id = msg_id;
                msg_id += 1;
                let hb = serde_json::json!({
                    "id": hb_id,
                    "name": "heartbeat",
                    "arguments": {}
                });
                if let Err(e) = write.send(Message::Text(hb.to_string())).await {
                    log_warn!("FC2 heartbeat send error: {}", e);
                    break;
                }
                pending_hb = Some((hb_id, Instant::now()));
            }
            _ = hb_check.tick() => {
                if let Some((hid, sent_at)) = pending_hb {
                    if sent_at.elapsed() > hb_timeout {
                        log_warn!("FC2 heartbeat timeout (id={}), reconnecting...", hid);
                        break;
                    }
                }
            }
            cmd = cmd_rx.recv() => {
                match cmd {
                    Some(ChatCommand::Send(outgoing, reply)) => {
                        if !connect_complete {
                            queued_sends.push((outgoing, reply));
                            continue;
                        }
                        if !send_comment_frame(
                            &mut write,
                            &mut msg_id,
                            outgoing,
                            reply,
                            &mut pending_replies,
                        ).await {
                            break;
                        }
                    }
                    Some(ChatCommand::SwitchRoom { domain: new_d, room_id: new_r }) => {
                        *domain = new_d;
                        *room_id = new_r;
                        exit = WsExit::SwitchRoom;
                        let _ = write.close().await;
                        break;
                    }
                    Some(ChatCommand::Reconnect) => {
                        exit = WsExit::Reconnect;
                        let _ = write.close().await;
                        break;
                    }
                    None => {
                        exit = WsExit::Shutdown;
                        break;
                    }
                }
            }
            incoming = read.next() => {
                match incoming {
                    Some(Ok(Message::Text(txt))) => {
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&txt) {
                            let name = val.get("name").and_then(|v| v.as_str()).unwrap_or("");
                            let args = val.get("arguments").cloned().unwrap_or(serde_json::Value::Null);
                            match name {
                                "_response_" => {
                                    let id = val.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                                    if pending_hb.map(|(hid, _)| hid) == Some(id) {
                                        pending_hb = None;
                                    }
                                    let status = args.get("status").and_then(|v| v.as_i64()).unwrap_or(-1);
                                    if let Some(reply) = pending_replies.remove(&id) {
                                        if status == 0 {
                                            log_info!("FC2 send_comment ok (id={})", id);
                                            let _ = reply.send(Ok(()));
                                        } else {
                                            log_warn!("FC2 send_comment rejected (id={}, status={}, args={})", id, status, args);
                                            let _ = reply.send(Err(anyhow!("FC2_SEND_REJECTED:{}", status)));
                                        }
                                    } else if status != 0 {
                                        log_warn!("FC2 _response_ id={} status={} args={}", id, status, args);
                                    }
                                }
                                "initial_connect" => {
                                    log_info!("FC2 initial_connect for room {}", current_room);
                                }
                                "connect_complete" => {
                                    connect_complete = true;
                                    log_info!("FC2 connect_complete for room {}", current_room);
                                    let mut write_failed = false;
                                    for (outgoing, reply) in queued_sends.drain(..) {
                                        if !send_comment_frame(
                                            &mut write,
                                            &mut msg_id,
                                            outgoing,
                                            reply,
                                            &mut pending_replies,
                                        ).await {
                                            write_failed = true;
                                            break;
                                        }
                                    }
                                    if write_failed {
                                        break;
                                    }
                                }
                                "comment" => {
                                    if let Some(comments) = args.get("comments").and_then(|v| v.as_array()) {
                                        for c in comments {
                                            let parsed = parse_fc2_comment(c);
                                            push_chat_message(history, event_tx, chat_logs_dir, &current_room, auto_save_chat, parsed).await;
                                        }
                                    } else if args.get("comment").is_some() {
                                        let parsed = parse_fc2_comment(&args);
                                        push_chat_message(history, event_tx, chat_logs_dir, &current_room, auto_save_chat, parsed).await;
                                    }
                                }
                                "user_count" | "connect_data" => {
                                    let pc = args.get("pc_user_count").and_then(|v| v.as_u64());
                                    let mobile = args.get("mobile_user_count").and_then(|v| v.as_u64());
                                    let mut updated = false;
                                    if pc.is_some() || mobile.is_some() {
                                        if let Some(v) = pc {
                                            pc_users = v;
                                        }
                                        if let Some(v) = mobile {
                                            mobile_users = v;
                                        }
                                        let mut st = state.write().await;
                                        st.user_count = pc_users + mobile_users;
                                        updated = true;
                                    } else if let Some(c) = args
                                        .get("user_count")
                                        .or_else(|| args.get("count"))
                                        .and_then(|v| v.as_u64())
                                    {
                                        let mut st = state.write().await;
                                        st.user_count = c;
                                        updated = true;
                                    }
                                    if updated {
                                        broadcast_chat_state(state, event_tx).await;
                                    }
                                }
                                "admin_message" => {
                                    if let Some(m) = args.get("message").and_then(|v| v.as_str()) {
                                        push_chat_message(
                                            history,
                                            event_tx,
                                            chat_logs_dir,
                                            &current_room,
                                            auto_save_chat,
                                            ChatMessage {
                                                id: next_id(),
                                                timestamp: now_hms(),
                                                user_name: "FC2".into(),
                                                text: decode_html_entities(m),
                                                anonymous: false,
                                                is_system: true,
                                                color: "black".into(),
                                                size: "middle".into(),
                                                user_hash: None,
                                                sys_code: Some("admin_notice".into()),
                                                sys_arg: None,
                                            },
                                        ).await;
                                    }
                                }
                                "move_server" => {
                                    log_info!("FC2 server requested move_server, reconnecting...");
                                    break;
                                }
                                _ => {}
                            }
                        }
                    }
                    Some(Ok(Message::Ping(p))) => {
                        let _ = write.send(Message::Pong(p)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        log_warn!("FC2 WS closed, will reconnect...");
                        break;
                    }
                    Some(Err(e)) => {
                        log_warn!("FC2 WS error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    for (_, reply) in pending_replies.drain() {
        let _ = reply.send(Err(anyhow!("FC2_DISCONNECTED")));
    }
    for (_, reply) in queued_sends.drain(..) {
        let _ = reply.send(Err(anyhow!("FC2_DISCONNECTED")));
    }

    exit
}

async fn run_chat_supervisor(
    http: Client,
    mut domain: String,
    mut room_id: String,
    proxy: DynamicProxy,
    chat_logs_dir: PathBuf,
    auto_save_chat: Arc<AtomicBool>,
    state: Arc<RwLock<Fc2ChatState>>,
    history: Arc<RwLock<VecDeque<ChatMessage>>>,
    mut cmd_rx: mpsc::Receiver<ChatCommand>,
    event_tx: broadcast::Sender<serde_json::Value>,
) {
    let mut persisted_orz = String::new();

    loop {
        let prev_room = room_id.clone();
        {
            let mut st = state.write().await;
            st.domain = domain.clone();
            st.room_id = room_id.clone();
            st.status = "connecting".into();
            st.status_detail = format!("正在查询房间 {} 信息...", room_id);
            st.connected_ws = false;
        }
        broadcast_chat_state(&state, &event_tx).await;

        // 1) Fetch room metadata
        let member = match fetch_member_api(&http, &domain, &room_id).await {
            Ok(m) => {
                let mut st = state.write().await;
                st.room_title = m.title.clone();
                st.room_info = m.info.clone();
                st.host_name = m.host_name.clone();
                st.is_publish = m.is_publish;
                st.user_count = m.user_count;
                m
            }
            Err(e) => {
                log_warn!("FC2 memberApi failed: {}", e);
                {
                    let mut st = state.write().await;
                    st.status = "error".into();
                    st.status_detail = format!("获取聊天室信息失败: {}", e);
                    st.connected_ws = false;
                }
                broadcast_chat_state(&state, &event_tx).await;
                if wait_or_handle_idle_cmd(&mut cmd_rx, &mut domain, &mut room_id, Duration::from_secs(10)).await {
                    if room_id != prev_room {
                        persisted_orz.clear();
                    }
                    continue;
                }
                continue;
            }
        };
        broadcast_chat_state(&state, &event_tx).await;

        // 2) Request WebSocket control server token
        let orz_to_use = if !persisted_orz.is_empty() {
            persisted_orz.as_str()
        } else {
            member.orz.as_str()
        };
        let ctrl = match fetch_control_server(&http, &domain, &room_id, &member, orz_to_use).await {
            Ok(c) => c,
            Err(e) => {
                log_warn!("FC2 getControlServer failed: {}", e);
                {
                    let mut st = state.write().await;
                    st.status = "error".into();
                    st.status_detail = format!("获取聊天室 WS 令牌失败: {}", e);
                }
                broadcast_chat_state(&state, &event_tx).await;
                let _ = wait_or_handle_idle_cmd(&mut cmd_rx, &mut domain, &mut room_id, Duration::from_secs(10)).await;
                if room_id != prev_room {
                    persisted_orz.clear();
                }
                continue;
            }
        };

        if ctrl.status != 0 {
            persisted_orz.clear();
            let reason = ctrl.message.unwrap_or_else(|| format!("status={}", ctrl.status));
            log_warn!(
                "FC2 getControlServer rejected room {}: status={} msg={}",
                room_id, ctrl.status, reason
            );
            let is_offline = ctrl.status == 11 || reason.to_lowercase().contains("no channel");
            {
                let mut st = state.write().await;
                st.status = if is_offline { "waiting_online".into() } else { "error".into() };
                st.status_detail = if is_offline {
                    format!("聊天室 {} 当前未开播（{}），每 10 秒自动重连...", room_id, reason)
                } else {
                    format!("聊天室拒绝连接: {} (status={})", reason, ctrl.status)
                };
                st.connected_ws = false;
            }
            broadcast_chat_state(&state, &event_tx).await;
            let _ = wait_or_handle_idle_cmd(&mut cmd_rx, &mut domain, &mut room_id, Duration::from_secs(10)).await;
            continue;
        }

        if let Some(ref o) = ctrl.orz {
            if !o.is_empty() {
                persisted_orz = o.clone();
            }
        }

        let (Some(ws_base), Some(token)) = (ctrl.url, ctrl.control_token) else {
            let _ = wait_or_handle_idle_cmd(&mut cmd_rx, &mut domain, &mut room_id, Duration::from_secs(10)).await;
            if room_id != prev_room {
                persisted_orz.clear();
            }
            continue;
        };

        let ws_url = format!("{}?control_token={}", ws_base, urlencoding::encode(&token));
        log_info!("Connecting FC2 chat WebSocket for room {}", room_id);

        let cur_proxy = proxy.get();
        let ws_stream = match connect_ws_with_proxy(
            &ws_url,
            domain.trim_end_matches('/'),
            UA,
            cur_proxy.as_deref(),
        )
        .await
        {
            Ok(s) => s,
            Err(e) => {
                log_warn!("FC2 WS connect failed: {}", e);
                {
                    let mut st = state.write().await;
                    st.status = "error".into();
                    st.status_detail = format!("WebSocket 握手失败: {}", e);
                    st.connected_ws = false;
                }
                broadcast_chat_state(&state, &event_tx).await;
                let _ = wait_or_handle_idle_cmd(&mut cmd_rx, &mut domain, &mut room_id, Duration::from_secs(8)).await;
                if room_id != prev_room {
                    persisted_orz.clear();
                }
                continue;
            }
        };

        {
            let mut st = state.write().await;
            st.status = "connected".into();
            st.status_detail = format!("已接入房间 {}（支持匿名聊天）", room_id);
            st.connected_ws = true;
            st.is_publish = true;
        }
        broadcast_chat_state(&state, &event_tx).await;

        push_chat_message(
            &history,
            &event_tx,
            &chat_logs_dir,
            &room_id,
            &auto_save_chat,
            ChatMessage {
                id: next_id(),
                timestamp: now_hms(),
                user_name: "System".into(),
                text: format!("已成功接入 FC2 聊天室 {}（匿名模式就绪）", room_id),
                anonymous: false,
                is_system: true,
                color: "black".into(),
                size: "middle".into(),
                user_hash: None,
                sys_code: Some("connected".into()),
                sys_arg: Some(room_id.clone()),
            },
        )
        .await;

        let exit = drive_ws_session(
            ws_stream,
            &mut domain,
            &mut room_id,
            &chat_logs_dir,
            &auto_save_chat,
            &state,
            &history,
            &mut cmd_rx,
            &event_tx,
            Duration::from_secs(30),
            Duration::from_secs(10),
        )
        .await;

        match exit {
            WsExit::Shutdown => return,
            WsExit::SwitchRoom => {
                persisted_orz.clear();
                {
                    let mut st = state.write().await;
                    st.connected_ws = false;
                    st.status = "connecting".into();
                    st.status_detail = format!("正在切换至房间 {}...", room_id);
                }
                broadcast_chat_state(&state, &event_tx).await;
                continue;
            }
            WsExit::Reconnect => {
                {
                    let mut st = state.write().await;
                    st.connected_ws = false;
                    st.status = "connecting".into();
                    st.status_detail = "连接已断开，正在重连...".into();
                }
                broadcast_chat_state(&state, &event_tx).await;
                sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

async fn wait_or_handle_idle_cmd(
    cmd_rx: &mut mpsc::Receiver<ChatCommand>,
    domain: &mut String,
    room_id: &mut String,
    wait: Duration,
) -> bool {
    let sleep_fut = sleep(wait);
    tokio::pin!(sleep_fut);

    loop {
        tokio::select! {
            _ = &mut sleep_fut => return false,
            cmd = cmd_rx.recv() => {
                match cmd {
                    Some(ChatCommand::Send(_, reply)) => {
                        log_warn!("FC2 send_comment rejected: room offline/waiting");
                        let _ = reply.send(Err(anyhow!("FC2_OFFLINE")));
                    }
                    Some(ChatCommand::SwitchRoom { domain: d, room_id: r }) => {
                        *domain = d;
                        *room_id = r;
                        return true;
                    }
                    Some(ChatCommand::Reconnect) => {
                        return true;
                    }
                    None => return false,
                }
            }
        }
    }
}

fn normalize_size(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim) {
        Some("small") | Some("0") => "small",
        Some("large") | Some("2") => "large",
        _ => "middle",
    }
}

fn normalize_color(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim) {
        Some("red") | Some("1") => "red",
        Some("pink") | Some("2") => "pink",
        Some("orange") | Some("3") => "orange",
        Some("yellow") | Some("4") => "yellow",
        Some("green") | Some("5") => "green",
        Some("cyan") | Some("6") => "cyan",
        Some("blue") | Some("7") => "blue",
        Some("purple") | Some("8") => "purple",
        _ => "black",
    }
}

fn normalize_lang(raw: Option<&str>) -> &'static str {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("zh") | Some("zh-cn") | Some("zh-hans") | Some("cn") => "cn",
        Some("zh-tw") | Some("zh-hk") | Some("zh-hant") | Some("tw") => "tw",
        Some("en") | Some("en-us") | Some("en-gb") => "en",
        Some("ko") | Some("kr") => "ko",
        Some("es") => "es",
        _ => "ja",
    }
}

fn escape_fc2_text(input: &str) -> String {
    input.replace('&', "&amp;").replace('<', "&lt;")
}

fn build_send_comment_payload(msg_id: u64, outgoing: &OutgoingComment) -> Result<serde_json::Value> {
    let raw_text = outgoing.comment.trim();
    if raw_text.is_empty() {
        return Err(anyhow!("FC2_EMPTY_COMMENT"));
    }
    let is_anon = outgoing.anonymous.unwrap_or(true);
    let raw_nick = outgoing
        .user_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("匿名");
    let size = normalize_size(outgoing.size.as_deref());
    let color = normalize_color(outgoing.color.as_deref());
    let lang = normalize_lang(outgoing.lang.as_deref());

    Ok(serde_json::json!({
        "id": msg_id,
        "name": "send_comment",
        "arguments": {
            "user_name": escape_fc2_text(raw_nick),
            "comment": escape_fc2_text(raw_text),
            "lang": lang,
            "size": size,
            "color": color,
            "image": "",
            "anonymous": if is_anon { 1 } else { 0 }
        }
    }))
}

fn parse_fc2_comment(c: &serde_json::Value) -> ChatMessage {
    let raw_user = c
        .get("user_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let is_anon_placeholder = raw_user.eq_ignore_ascii_case("[anonymous]");
    let anon = c
        .get("anonymous")
        .and_then(|v| v.as_i64().map(|n| n != 0).or_else(|| v.as_bool()))
        .unwrap_or(raw_user.is_empty() || is_anon_placeholder);
    let user_name = if raw_user.is_empty() || is_anon_placeholder {
        String::new()
    } else {
        decode_html_entities(raw_user)
    };
    let raw_text = c.get("comment").and_then(|v| v.as_str()).unwrap_or("");
    let text = decode_html_entities(raw_text);
    let is_system = c.get("system_comment").map(|v| !v.is_null()).unwrap_or(false);
    let color = normalize_color(c.get("color").and_then(|v| v.as_str())).to_string();
    let size = normalize_size(c.get("size").and_then(|v| v.as_str())).to_string();
    let user_hash = c
        .get("hash")
        .or_else(|| c.get("user_id_hash"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let timestamp = c
        .get("timestamp")
        .and_then(|v| v.as_i64())
        .map(|ts| {
            let secs = if ts > 10_000_000_000 { ts / 1000 } else { ts };
            unix_secs_to_local_hms(secs)
        })
        .unwrap_or_else(now_hms);

    ChatMessage {
        id: next_id(),
        timestamp,
        user_name,
        text,
        anonymous: anon,
        is_system,
        color,
        size,
        user_hash,
        sys_code: None,
        sys_arg: None,
    }
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_comment_uses_string_size_and_color_and_escapes() {
        let outgoing = OutgoingComment {
            comment: "A & B <test>".into(),
            user_name: Some("Anon<1>".into()),
            anonymous: Some(true),
            lang: Some("ja".into()),
            size: None,
            color: None,
        };
        let payload = build_send_comment_payload(7, &outgoing).unwrap();
        assert_eq!(payload["id"], 7);
        assert_eq!(payload["name"], "send_comment");
        let args = &payload["arguments"];
        assert_eq!(args["size"], "middle");
        assert_eq!(args["color"], "black");
        assert_eq!(args["anonymous"], 1);
        assert_eq!(args["image"], "");
        assert_eq!(args["lang"], "ja");
        assert_eq!(args["user_name"], "Anon&lt;1>");
        assert_eq!(args["comment"], "A &amp; B &lt;test>");
    }

    #[test]
    fn empty_comment_rejected() {
        let outgoing = OutgoingComment {
            comment: "   ".into(),
            user_name: None,
            anonymous: Some(true),
            lang: None,
            size: Some("large".into()),
            color: Some("blue".into()),
        };
        assert!(build_send_comment_payload(1, &outgoing).is_err());
    }

    #[test]
    fn normalize_lang_maps_chinese_to_fc2_codes() {
        assert_eq!(normalize_lang(Some("zh")), "cn");
        assert_eq!(normalize_lang(Some("zh-CN")), "cn");
        assert_eq!(normalize_lang(Some("zh-Hans")), "cn");
        assert_eq!(normalize_lang(Some("cn")), "cn");
        assert_eq!(normalize_lang(Some("zh-TW")), "tw");
        assert_eq!(normalize_lang(Some("ja")), "ja");
        assert_eq!(normalize_lang(Some("en")), "en");
        assert_eq!(normalize_lang(Some("ko")), "ko");
        assert_eq!(normalize_lang(Some("es")), "es");
        assert_eq!(normalize_lang(None), "ja");
    }

    #[test]
    fn parse_fc2_comment_strips_anonymous_placeholder() {
        let raw = serde_json::json!({
            "user_name": "[anonymous]",
            "comment": "hello",
            "anonymous": 1,
            "color": "black",
            "size": "middle",
            "timestamp": 1797695303244i64
        });
        let parsed = parse_fc2_comment(&raw);
        assert_eq!(parsed.user_name, "");
        assert!(parsed.anonymous);
        assert_eq!(parsed.text, "hello");
    }

    fn test_state() -> (
        Arc<RwLock<Fc2ChatState>>,
        Arc<RwLock<VecDeque<ChatMessage>>>,
        mpsc::Sender<ChatCommand>,
        mpsc::Receiver<ChatCommand>,
        broadcast::Sender<serde_json::Value>,
    ) {
        let st = Arc::new(RwLock::new(Fc2ChatState {
            domain: "http://127.0.0.1".into(),
            room_id: "63167738".into(),
            status: "connected".into(),
            status_detail: String::new(),
            room_title: String::new(),
            room_info: String::new(),
            host_name: String::new(),
            is_publish: true,
            user_count: 0,
            connected_ws: true,
        }));
        let hist = Arc::new(RwLock::new(VecDeque::new()));
        let (cmd_tx, cmd_rx) = mpsc::channel(16);
        let (event_tx, _) = broadcast::channel(64);
        (st, hist, cmd_tx, cmd_rx, event_tx)
    }

    #[test]
    fn mock_ws_send_comment_ack_echo_and_reject() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();

            let server_task = tokio::spawn(async move {
                let (tcp, _) = listener.accept().await.unwrap();
                let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();

                ws.send(Message::Text(
                    serde_json::json!({
                        "name": "initial_connect",
                        "arguments": { "publish": true }
                    })
                    .to_string(),
                ))
                .await
                .unwrap();
                ws.send(Message::Text(
                    serde_json::json!({
                        "name": "connect_complete",
                        "arguments": {}
                    })
                    .to_string(),
                ))
                .await
                .unwrap();
                ws.send(Message::Text(
                    serde_json::json!({
                        "name": "user_count",
                        "arguments": { "pc_user_count": 62, "mobile_user_count": 7 }
                    })
                    .to_string(),
                ))
                .await
                .unwrap();

                // Receive first send_comment
                let first_txt = match ws.next().await.unwrap().unwrap() {
                    Message::Text(t) => t,
                    other => panic!("unexpected frame: {:?}", other),
                };
                let first: serde_json::Value = serde_json::from_str(&first_txt).unwrap();
                assert_eq!(first["name"], "send_comment");
                assert_eq!(first["arguments"]["lang"], "cn");
                assert_eq!(first["arguments"]["size"], "middle");
                assert_eq!(first["arguments"]["color"], "black");
                assert_eq!(first["arguments"]["anonymous"], 1);
                let first_id = first["id"].as_u64().unwrap();

                ws.send(Message::Text(
                    serde_json::json!({
                        "id": first_id,
                        "name": "_response_",
                        "arguments": { "status": 0 }
                    })
                    .to_string(),
                ))
                .await
                .unwrap();
                ws.send(Message::Text(
                    serde_json::json!({
                        "name": "comment",
                        "arguments": {
                            "comments": [{
                                "user_name": "[anonymous]",
                                "comment": first["arguments"]["comment"],
                                "anonymous": 1,
                                "size": "middle",
                                "color": "black",
                                "timestamp": 1797695303244i64
                            }]
                        }
                    })
                    .to_string(),
                ))
                .await
                .unwrap();

                // Receive second send_comment and reject with 98
                let second_txt = match ws.next().await.unwrap().unwrap() {
                    Message::Text(t) => t,
                    other => panic!("unexpected frame: {:?}", other),
                };
                let second: serde_json::Value = serde_json::from_str(&second_txt).unwrap();
                let second_id = second["id"].as_u64().unwrap();
                ws.send(Message::Text(
                    serde_json::json!({
                        "id": second_id,
                        "name": "_response_",
                        "arguments": { "status": 98 }
                    })
                    .to_string(),
                ))
                .await
                .unwrap();

                // Wait for client close
                let _ = ws.next().await;
            });

            let (ws_stream, _) =
                tokio_tungstenite::connect_async(format!("ws://{}", addr))
                    .await
                    .unwrap();
            let (st, hist, cmd_tx, mut cmd_rx, event_tx) = test_state();
            let mut ev_rx = event_tx.subscribe();
            let st_drive = st.clone();
            let hist_drive = hist.clone();
            let ev_drive = event_tx.clone();

            let drive_task = tokio::spawn(async move {
                let mut d = "http://127.0.0.1".to_string();
                let mut r = "63167738".to_string();
                let log_dir = std::env::temp_dir();
                let auto_save = AtomicBool::new(false);
                drive_ws_session(
                    ws_stream,
                    &mut d,
                    &mut r,
                    &log_dir,
                    &auto_save,
                    &st_drive,
                    &hist_drive,
                    &mut cmd_rx,
                    &ev_drive,
                    Duration::from_secs(30),
                    Duration::from_secs(10),
                )
                .await
            });

            // 1) Send Chinese comment (queued or direct) and verify ack + echo
            let (tx1, rx1) = tokio::sync::oneshot::channel();
            cmd_tx
                .send(ChatCommand::Send(
                    OutgoingComment {
                        comment: "你好测试".into(),
                        user_name: Some("匿名".into()),
                        anonymous: Some(true),
                        lang: Some("zh".into()),
                        size: Some("middle".into()),
                        color: Some("black".into()),
                    },
                    tx1,
                ))
                .await
                .unwrap();
            let res1 = tokio::time::timeout(Duration::from_secs(3), rx1)
                .await
                .unwrap()
                .unwrap();
            assert!(res1.is_ok(), "expected ok, got {:?}", res1);

            // Wait for echoed chat_message event
            let mut saw_echo = false;
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline && !saw_echo {
                if let Ok(Ok(ev)) =
                    tokio::time::timeout(Duration::from_millis(300), ev_rx.recv()).await
                {
                    if ev["type"] == "chat_message" && ev["data"]["text"] == "你好测试" {
                        assert_eq!(ev["data"]["user_name"], "");
                        assert_eq!(ev["data"]["anonymous"], true);
                        saw_echo = true;
                    }
                }
            }
            assert!(saw_echo, "did not receive echoed chat_message event");
            assert_eq!(st.read().await.user_count, 69);
            assert_eq!(hist.read().await.len(), 1);

            // 2) Send second comment and verify status 98 rejection
            let (tx2, rx2) = tokio::sync::oneshot::channel();
            cmd_tx
                .send(ChatCommand::Send(
                    OutgoingComment {
                        comment: "second".into(),
                        user_name: None,
                        anonymous: Some(true),
                        lang: Some("ja".into()),
                        size: None,
                        color: None,
                    },
                    tx2,
                ))
                .await
                .unwrap();
            let res2 = tokio::time::timeout(Duration::from_secs(3), rx2)
                .await
                .unwrap()
                .unwrap();
            let err_msg = res2.unwrap_err().to_string();
            assert!(
                err_msg.contains("FC2_SEND_REJECTED:98"),
                "expected FC2_SEND_REJECTED:98, got {}",
                err_msg
            );

            // Trigger clean exit
            cmd_tx.send(ChatCommand::Reconnect).await.unwrap();
            let exit = tokio::time::timeout(Duration::from_secs(3), drive_task)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(exit, WsExit::Reconnect);
            server_task.await.unwrap();
        });
    }

    #[test]
    fn mock_ws_heartbeat_timeout_triggers_reconnect() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();

            let server_task = tokio::spawn(async move {
                let (tcp, _) = listener.accept().await.unwrap();
                let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
                // Silently swallow all incoming frames without sending _response_
                while let Some(Ok(_)) = ws.next().await {}
            });

            let (ws_stream, _) =
                tokio_tungstenite::connect_async(format!("ws://{}", addr))
                    .await
                    .unwrap();
            let (st, hist, _cmd_tx, mut cmd_rx, event_tx) = test_state();
            let mut d = "http://127.0.0.1".to_string();
            let mut r = "63167738".to_string();

            let log_dir = std::env::temp_dir();
            let auto_save = AtomicBool::new(false);

            let exit = tokio::time::timeout(
                Duration::from_secs(2),
                drive_ws_session(
                    ws_stream,
                    &mut d,
                    &mut r,
                    &log_dir,
                    &auto_save,
                    &st,
                    &hist,
                    &mut cmd_rx,
                    &event_tx,
                    Duration::from_millis(100),
                    Duration::from_millis(200),
                ),
            )
            .await
            .expect("heartbeat timeout should exit within 2s");

            assert_eq!(exit, WsExit::Reconnect);
            server_task.abort();
        });
    }

    #[test]
    fn format_chat_line_covers_anon_named_and_admin() {
        let anon_empty = ChatMessage {
            id: "1".into(),
            timestamp: "12:00:01".into(),
            user_name: "".into(),
            text: "hello\nworld".into(),
            anonymous: true,
            is_system: false,
            color: "black".into(),
            size: "middle".into(),
            user_hash: None,
            sys_code: None,
            sys_arg: None,
        };
        assert_eq!(format_chat_line(&anon_empty), "[12:00:01] [匿名] hello world");

        let anon_named = ChatMessage {
            user_name: "Alice".into(),
            ..anon_empty.clone()
        };
        assert_eq!(format_chat_line(&anon_named), "[12:00:01] [匿名/Alice] hello world");

        let regular = ChatMessage {
            user_name: "Host".into(),
            anonymous: false,
            ..anon_empty.clone()
        };
        assert_eq!(format_chat_line(&regular), "[12:00:01] Host: hello world");

        let admin = ChatMessage {
            user_name: "FC2".into(),
            anonymous: false,
            is_system: true,
            sys_code: Some("admin_notice".into()),
            text: "Maintenance soon".into(),
            ..anon_empty
        };
        assert_eq!(format_chat_line(&admin), "[12:00:01] [FC2公告] Maintenance soon");
        assert!(is_archivable_message(&admin));
    }

    #[test]
    fn append_chat_log_line_writes_header_and_messages() {
        let dir = std::env::temp_dir().join(format!("takedalive_chatlog_test_{}", next_id()));
        let _ = std::fs::remove_dir_all(&dir);
        let msg1 = ChatMessage {
            id: "1".into(),
            timestamp: "01:02:03".into(),
            user_name: "".into(),
            text: "first".into(),
            anonymous: true,
            is_system: false,
            color: "black".into(),
            size: "middle".into(),
            user_hash: None,
            sys_code: None,
            sys_arg: None,
        };
        let msg2 = ChatMessage {
            id: "2".into(),
            timestamp: "01:02:04".into(),
            user_name: "Bob".into(),
            text: "second".into(),
            anonymous: false,
            is_system: false,
            color: "black".into(),
            size: "middle".into(),
            user_hash: None,
            sys_code: None,
            sys_arg: None,
        };
        let path = append_chat_log_line(&dir, "63167738", &msg1).unwrap();
        let path2 = append_chat_log_line(&dir, "63167738", &msg2).unwrap();
        assert_eq!(path, path2);
        let content = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("# TakedaLive FC2 Chat Auto-Log | Room: 63167738 | Date: "));
        assert_eq!(lines[1], "[01:02:03] [匿名] first");
        assert_eq!(lines[2], "[01:02:04] Bob: second");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
