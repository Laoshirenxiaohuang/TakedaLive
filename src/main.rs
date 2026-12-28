#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod util;

mod cli;
mod config;
mod fc2_chat;
mod hardware;
mod picarto;
mod proxy;
mod recorder;
mod translator;
mod tray;
mod updater;

use axum::{
    body::Body,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        DefaultBodyLimit, Path as AxumPath, Query, State,
    },
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, WindowBuilder},
};
use tokio::sync::{broadcast, RwLock};
use tokio::time::{sleep, Duration};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};
#[cfg(windows)]
use wry::WebViewBuilderExtWindows;

use crate::config::{AppConfig, CompressionSettings};
use crate::fc2_chat::{Fc2ChatHandle, OutgoingComment};
use crate::hardware::{detect_hardware, HardwareReport};
use crate::picarto::{fetch_picarto_status, rewrite_m3u8, PicartoStatus, SegmentPrefetchCache};
use crate::proxy::DynamicProxy;
use crate::recorder::MediaManager;
use crate::translator::ChatTranslator;
use crate::tray::{TrayAction, TrayHandle};

const INDEX_HTML_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/index.html.gz"));
const DESIGN_CSS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/design.css.gz"));
const HLS_JS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/hls.min.js.gz"));
const I18N_JS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/i18n.js.gz"));
const APP_JS_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/app.js.gz"));
const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_32.rgba");
const AVATAR_PNG: &[u8] = include_bytes!("../assets/avatar_160.png");

#[derive(Debug, Clone)]
enum UserEvent {
    ShowWindow,
    HideToTray,
    ToggleVisible,
    SetAlwaysOnTop(bool),
    ToggleAlwaysOnTop,
    CheckLiveNow,
    SwitchToCli,
    Quit,
}

struct AppState {
    base_dir: PathBuf,
    http: Client,
    stream_http: Client,
    mp4_http: Client,
    dynamic_proxy: DynamicProxy,
    seg_cache: Arc<SegmentPrefetchCache>,
    config: Arc<RwLock<AppConfig>>,
    picarto_status: Arc<RwLock<Option<PicartoStatus>>>,
    manual_stopped_live_channel: Arc<RwLock<Option<String>>>,
    media: Arc<MediaManager>,
    chat: Arc<Fc2ChatHandle>,
    translator: Arc<ChatTranslator>,
    event_tx: broadcast::Sender<serde_json::Value>,
    snapshots_dir: PathBuf,
    chat_logs_dir: PathBuf,
    updater: Arc<updater::UpdateManager>,
    tray: Option<Arc<TrayHandle>>,
    ui_proxy: Option<EventLoopProxy<UserEvent>>,
}

#[derive(Deserialize)]
struct TranslateChatReq {
    text: String,
    target_lang: Option<String>,
    engine: Option<String>,
    api_format: Option<String>,
    api_url: Option<String>,
    model: Option<String>,
    api_key: Option<String>,
}

#[derive(Deserialize)]
struct ListModelsReq {
    api_format: Option<String>,
    api_url: Option<String>,
    api_key: Option<String>,
}

#[derive(Deserialize)]
struct SetAlwaysOnTopReq {
    always_on_top: Option<bool>,
}

#[derive(Deserialize)]
struct ExportChatLogReq {
    format: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct ChatLogEntry {
    file_name: String,
    size_bytes: u64,
    modified: String,
    format: String,
}

#[derive(Deserialize)]
struct CancelCompressReq {
    job_id: Option<String>,
}

#[derive(Deserialize)]
struct SnapshotQuery {
    channel: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct SnapshotEntry {
    file_name: String,
    size_bytes: u64,
    modified: String,
}

#[derive(Deserialize)]
struct ProxyQuery {
    url: String,
}

#[derive(Deserialize)]
struct SwitchChannelReq {
    channel: String,
}

#[derive(Deserialize)]
struct SwitchChatReq {
    domain: Option<String>,
    room_id: String,
}

#[derive(Deserialize)]
struct CompressFileReq {
    file_name: String,
    compression: Option<CompressionSettings>,
}

#[derive(Deserialize)]
struct CloseDecisionReq {
    action: String,
    remember: Option<bool>,
}

#[derive(Deserialize)]
struct UpdateSettingsReq {
    auto_record_on_live: Option<bool>,
    close_to_tray: Option<bool>,
    close_action: Option<String>,
    notify_on_live: Option<bool>,
    always_on_top: Option<bool>,
    auto_save_chat: Option<bool>,
    host_msg_sound: Option<bool>,
    weak_network_mode: Option<bool>,
    auto_check_update: Option<bool>,
    copy_snapshot_to_clipboard: Option<bool>,
    auto_translate_host: Option<bool>,
    bookmarks: Option<Vec<config::ChannelBookmark>>,
    preferred_edge: Option<String>,
    translate_engine: Option<String>,
    translate_api_format: Option<String>,
    translate_api_url: Option<String>,
    translate_model: Option<String>,
    translate_api_key: Option<String>,
    zhipu_api_key: Option<String>,
    ui_lang: Option<String>,
    compression: Option<CompressionSettings>,
}

#[derive(Serialize)]
struct ApiError {
    error: String,
}

fn err_resp(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(ApiError { error: msg.into() })).into_response()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunMode {
    Gui,
    Headless,
    Cli,
}

fn parse_cli_args(base_dir: &Path) -> (AppConfig, RunMode, bool) {
    let mut cfg = AppConfig::load_from_dir(base_dir);
    let mut mode = RunMode::Gui;
    let mut wait_mutex = false;
    let mut explicit_addr = false;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--addr" | "--listen" if i + 1 < args.len() => {
                cfg.listen_addr = args[i + 1].clone();
                explicit_addr = true;
                i += 2;
            }
            "--port" if i + 1 < args.len() => {
                cfg.listen_addr = format!("127.0.0.1:{}", args[i + 1]);
                explicit_addr = true;
                i += 2;
            }
            "--channel" if i + 1 < args.len() => {
                cfg.picarto_channel = args[i + 1].clone();
                i += 2;
            }
            "--room" | "--chat-room" if i + 1 < args.len() => {
                cfg.fc2_room_id = args[i + 1].clone();
                i += 2;
            }
            "--recordings-dir" if i + 1 < args.len() => {
                cfg.recordings_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--auto-record" => {
                cfg.auto_record_on_live = true;
                i += 1;
            }
            "--headless" => {
                mode = RunMode::Headless;
                i += 1;
            }
            "--cli" => {
                mode = RunMode::Cli;
                i += 1;
            }
            "--wait-mutex" => {
                wait_mutex = true;
                i += 1;
            }
            "--no-open" => {
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    if mode == RunMode::Gui && !explicit_addr {
        cfg.listen_addr = "127.0.0.1:0".to_string();
    }
    (cfg, mode, wait_mutex)
}

fn resolve_app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from(r"D:\takedalive"))
}

type BackendReady = (SocketAddr, Arc<AppState>, tokio::runtime::Handle);

async fn run_backend(
    cfg: AppConfig,
    tray: Option<Arc<TrayHandle>>,
    ui_proxy: Option<EventLoopProxy<UserEvent>>,
    ready_tx: Option<std::sync::mpsc::Sender<BackendReady>>,
) -> anyhow::Result<()> {
    log_info!("TakedaLive starting...");
    log_info!(
        "Picarto channel: {} | FC2 chat: {}/{}/",
        cfg.picarto_channel, cfg.fc2_domain, cfg.fc2_room_id
    );

    let initial_proxy = proxy::detect_system_proxy();
    if let Some(ref p) = initial_proxy {
        log_info!("Detected system proxy: {}", p);
    }
    let dynamic_proxy = DynamicProxy::new(initial_proxy);

    let proxy_for_http = dynamic_proxy.clone();
    let http = Client::builder()
        .timeout(Duration::from_secs(20))
        .proxy(reqwest::Proxy::custom(move |_url| proxy_for_http.get()))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()?;

    let proxy_for_stream = dynamic_proxy.clone();
    let stream_http = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .read_timeout(Duration::from_secs(12))
        .tcp_nodelay(true)
        .tcp_keepalive(Some(Duration::from_secs(30)))
        .pool_idle_timeout(Some(Duration::from_secs(90)))
        .pool_max_idle_per_host(8)
        .proxy(reqwest::Proxy::custom(move |_url| proxy_for_stream.get()))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .unwrap_or_else(|_| http.clone());

    let proxy_for_mp4 = dynamic_proxy.clone();
    let mp4_http = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .read_timeout(Duration::from_secs(20))
        .tcp_nodelay(true)
        .tcp_keepalive(Some(Duration::from_secs(30)))
        .proxy(reqwest::Proxy::custom(move |_url| proxy_for_mp4.get()))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .unwrap_or_else(|_| stream_http.clone());

    let (event_tx, _) = broadcast::channel::<serde_json::Value>(1024);

    // Initialize with instant pending report so window opens in <300ms; detect hardware asynchronously.
    let hardware_lock = Arc::new(RwLock::new(HardwareReport::pending()));
    let media = Arc::new(MediaManager::new(
        hardware_lock.clone(),
        cfg.recordings_dir.clone(),
        dynamic_proxy.clone(),
        event_tx.clone(),
    ));
    media.spawn_compress_worker();

    {
        let hw_lock = hardware_lock.clone();
        let tx = event_tx.clone();
        tokio::spawn(async move {
            match tokio::task::spawn_blocking(detect_hardware).await {
                Ok(report) => {
                    log_info!(
                        "Hardware detected: GPU={} (discrete={}), FFmpeg={:?}, H264={}, HEVC={}",
                        report.detected_gpu_vendor,
                        report.has_discrete_gpu,
                        report.ffmpeg_path,
                        report.recommended_h264,
                        report.recommended_hevc
                    );
                    *hw_lock.write().await = report.clone();
                    let _ = tx.send(serde_json::json!({
                        "type": "hardware_ready",
                        "data": report
                    }));
                }
                Err(e) => {
                    log_warn!("Background hardware detection failed: {}", e);
                }
            }
        });
    }

    // Periodically refresh system proxy settings so VPN/proxy toggles take effect without restarting.
    {
        let dyn_proxy = dynamic_proxy.clone();
        tokio::spawn(async move {
            loop {
                sleep(Duration::from_secs(20)).await;
                let p = dyn_proxy.clone();
                let _ = tokio::task::spawn_blocking(move || p.refresh()).await;
            }
        });
    }

    if let Some(ref t) = tray {
        t.set_lang(&cfg.ui_lang);
        t.set_always_on_top(cfg.always_on_top);
    }

    let chat_logs_dir = cfg.chat_logs_dir.clone();
    let auto_save_chat_flag = Arc::new(AtomicBool::new(cfg.auto_save_chat));

    let chat = Arc::new(Fc2ChatHandle::spawn(
        http.clone(),
        cfg.fc2_domain.clone(),
        cfg.fc2_room_id.clone(),
        dynamic_proxy.clone(),
        chat_logs_dir.clone(),
        auto_save_chat_flag,
        event_tx.clone(),
    ));

    let translator = Arc::new(ChatTranslator::new(http.clone()));

    let base_dir = resolve_app_dir();
    let updater = Arc::new(updater::UpdateManager::new(
        base_dir.clone(),
        http.clone(),
        stream_http.clone(),
        event_tx.clone(),
    ));
    updater.cleanup_stale_staging();

    let listen_addr_str = cfg.listen_addr.clone();
    let snapshots_dir = cfg.snapshots_dir.clone();
    let state = Arc::new(AppState {
        base_dir,
        http,
        stream_http,
        mp4_http,
        dynamic_proxy: dynamic_proxy.clone(),
        seg_cache: Arc::new(SegmentPrefetchCache::new()),
        config: Arc::new(RwLock::new(cfg)),
        picarto_status: Arc::new(RwLock::new(None)),
        manual_stopped_live_channel: Arc::new(RwLock::new(None)),
        media: media.clone(),
        chat,
        translator,
        event_tx,
        snapshots_dir,
        chat_logs_dir,
        updater: updater.clone(),
        tray,
        ui_proxy,
    });

    // Background Picarto live status poller, tray tooltip & auto-record supervisor
    spawn_picarto_poller(state.clone());

    // One-shot startup auto-update check against fixed official repo
    {
        let st_upd = state.clone();
        tokio::spawn(async move {
            sleep(Duration::from_secs(4)).await;
            let enabled = st_upd.config.read().await.auto_check_update;
            if enabled {
                log_info!("Running startup update check against {}", updater::FIXED_UPDATE_REPO);
                let _ = st_upd.updater.check_now(updater::FIXED_UPDATE_REPO).await;
            }
        });
    }

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/assets/hls.min.js", get(serve_hls_js))
        .route("/assets/design.css", get(serve_design_css))
        .route("/assets/i18n.js", get(serve_i18n_js))
        .route("/assets/app.js", get(serve_app_js))
        .route("/assets/avatar.png", get(serve_avatar_png))
        .route("/assets/ui-font.woff2", get(serve_ui_font))
        .route("/ws/events", get(ws_events_handler))
        .route("/api/bootstrap", get(api_bootstrap))
        .route("/api/hardware", get(api_hardware))
        .route("/api/picarto/status", get(api_picarto_status))
        .route("/api/picarto/channel", post(api_switch_channel))
        .route("/api/picarto/edge/probe", post(api_probe_edges))
        .route("/api/stream/ws-mp4", get(api_proxy_ws_mp4))
        .route("/api/stream/live.m3u8", get(api_live_m3u8))
        .route("/api/stream/m3u8", get(api_proxy_m3u8))
        .route("/api/stream/proxy", get(api_proxy_segment))
        .route("/api/stream/mp4", get(api_proxy_mp4))
        .route("/api/settings", post(api_update_settings))
        .route("/api/record/start", post(api_record_start))
        .route("/api/record/stop", post(api_record_stop))
        .route("/api/compress", post(api_compress_file))
        .route("/api/compress/cancel", post(api_compress_cancel))
        .route("/api/compress/clear-queue", post(api_compress_clear_queue))
        .route("/api/recordings", get(api_list_recordings))
        .route("/api/recordings/open-dir", post(api_open_recordings_dir))
        .route("/api/recordings/file/:name", get(api_serve_recording))
        .route("/api/recordings/file/:name", delete(api_delete_recording))
        .route(
            "/api/snapshots",
            get(api_list_snapshots)
                .post(api_save_snapshot)
                .layer(DefaultBodyLimit::max(25 * 1024 * 1024)),
        )
        .route("/api/snapshots/open-dir", post(api_open_snapshots_dir))
        .route("/api/snapshots/file/:name", get(api_serve_snapshot))
        .route("/api/snapshots/file/:name", delete(api_delete_snapshot))
        .route("/api/window/hide-to-tray", post(api_hide_to_tray))
        .route("/api/window/always-on-top", post(api_set_always_on_top))
        .route("/api/notify/test", post(api_notify_test))
        .route("/api/app/quit", post(api_app_quit))
        .route("/api/app/close-decision", post(api_app_close_decision))
        .route("/api/app/switch-cli", post(api_app_switch_cli))
        .route("/api/update/status", get(api_update_status))
        .route("/api/update/check", post(api_update_check))
        .route("/api/update/download", post(api_update_download))
        .route("/api/update/apply", post(api_update_apply))
        .route("/api/update/cancel", post(api_update_cancel))
        .route("/api/chat/state", get(api_chat_state))
        .route("/api/chat/send", post(api_chat_send))
        .route("/api/chat/translate", post(api_chat_translate))
        .route("/api/chat/models", post(api_chat_models))
        .route("/api/chat/room", post(api_chat_switch))
        .route("/api/chat/reconnect", post(api_chat_reconnect))
        .route("/api/chat/export", post(api_export_chat_log))
        .route("/api/chat/logs", get(api_list_chat_logs))
        .route("/api/chat/logs/open-dir", post(api_open_chat_logs_dir))
        .route("/api/chat/logs/file/:name", get(api_serve_chat_log))
        .route("/api/chat/logs/file/:name", delete(api_delete_chat_log))
        .with_state(state.clone());

    let addr: SocketAddr = listen_addr_str.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let bound_addr = listener.local_addr()?;
    log_info!("Local backend ready at http://{}", bound_addr);

    if let Some(tx) = ready_tx {
        let _ = tx.send((bound_addr, state, tokio::runtime::Handle::current()));
    }

    axum::serve(listener, app).await?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let base_dir = resolve_app_dir();
    let is_headless_arg = std::env::args().any(|a| a == "--headless");
    let is_cli_arg = std::env::args().any(|a| a == "--cli");
    if is_cli_arg {
        let _ = cli::attach_or_alloc_console();
    }
    util::init_logging(&base_dir, is_headless_arg);
    let (cfg, mode, wait_mutex) = parse_cli_args(&base_dir);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    if mode == RunMode::Headless {
        return rt.block_on(run_backend(cfg, None, None, None));
    }

    let wait_ms = if wait_mutex { 5000 } else { 0 };
    let mut single_guard = match tray::acquire_single_instance_with_wait(wait_ms) {
        Some(g) => Some(g),
        None => {
            log_info!("Another TakedaLive instance is already running; brought it to foreground.");
            return Ok(());
        }
    };

    if mode == RunMode::Cli {
        return rt.block_on(cli::run_cli_mode(cfg, base_dir, single_guard.take()));
    }

    let initial_always_on_top = cfg.always_on_top;

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let tray_proxy = proxy.clone();
    let tray = match TrayHandle::spawn(move |action| {
        let ev = match action {
            TrayAction::ShowWindow => UserEvent::ShowWindow,
            TrayAction::ToggleVisible => UserEvent::ToggleVisible,
            TrayAction::ToggleAlwaysOnTop => UserEvent::ToggleAlwaysOnTop,
            TrayAction::CheckLiveNow => UserEvent::CheckLiveNow,
            TrayAction::Quit => UserEvent::Quit,
        };
        let _ = tray_proxy.send_event(ev);
    }) {
        Ok(t) => Some(t),
        Err(e) => {
            log_warn!("Tray init failed (continuing without tray): {}", e);
            None
        }
    };

    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let tray_for_backend = tray.clone();
    let proxy_for_backend = Some(proxy.clone());
    std::thread::spawn(move || {
        if let Err(e) = rt.block_on(run_backend(
            cfg,
            tray_for_backend,
            proxy_for_backend,
            Some(ready_tx),
        )) {
            log_error!("Backend error: {}", e);
        }
    });

    let (bound_addr, app_state, rt_handle) = ready_rx
        .recv()
        .map_err(|_| anyhow::anyhow!("后端服务初始化失败，请查看 takedalive.log"))?;

    let window_icon = Icon::from_rgba(ICON_RGBA.to_vec(), 32, 32).ok();
    let mut wb = WindowBuilder::new()
        .with_title("TakedaLive - Picarto Live & FC2 Chat")
        .with_inner_size(LogicalSize::new(1380.0, 840.0))
        .with_min_inner_size(LogicalSize::new(960.0, 620.0))
        .with_always_on_top(initial_always_on_top);
    if let Some(icon) = window_icon {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop)?;

    let webview_data_dir = base_dir.join("webview_data");
    let _ = std::fs::create_dir_all(&webview_data_dir);
    let mut web_context = WebContext::new(Some(webview_data_dir));

    let url = format!("http://{}", bound_addr);
    let mut webview_builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(&url)
        .with_autoplay(true)
        .with_devtools(cfg!(debug_assertions))
        .with_new_window_req_handler(|req_url, _features| {
            if req_url.starts_with("http://") || req_url.starts_with("https://") {
                let _ = crate::util::hidden_cmd("cmd")
                    .args(["/C", "start", "", &req_url])
                    .spawn();
            }
            NewWindowResponse::Deny
        });
    #[cfg(windows)]
    {
        webview_builder = webview_builder.with_additional_browser_args(
            "--disk-cache-size=10485760 --media-cache-size=10485760 --disable-component-update",
        );
    }
    let webview = webview_builder.build(&window)?;

    let window_visible = AtomicBool::new(true);
    let notified_tray_once = AtomicBool::new(false);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let _keep = (&webview, &window);

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let (close_action, is_en, is_rec, is_comp) = rt_handle.block_on(async {
                    let cfg = app_state.config.read().await;
                    let rec = app_state.media.recorder_state.read().await.is_recording;
                    let comp = app_state.media.is_compressing().await;
                    (
                        config::normalize_close_action(&cfg.close_action),
                        cfg.ui_lang.eq_ignore_ascii_case("en"),
                        rec,
                        comp,
                    )
                });
                if close_action == "tray" && tray.is_some() {
                    window.set_visible(false);
                    window_visible.store(false, Ordering::Relaxed);
                    if !notified_tray_once.swap(true, Ordering::Relaxed) {
                        if let Some(ref t) = tray {
                            if is_en {
                                t.notify(
                                    "TakedaLive minimized to tray",
                                    "Monitoring live status in background. Right-click the tray icon to quit.",
                                );
                            } else {
                                t.notify(
                                    "TakedaLive 已转入托盘后台蹲播",
                                    "主播开播时将自动弹窗提醒，右键托盘图标可退出",
                                );
                            }
                        }
                    }
                } else if close_action == "quit" || tray.is_none() {
                    rt_handle.block_on(async {
                        if app_state.media.recorder_state.read().await.is_recording {
                            let _ = app_state.media.stop_recording().await;
                        }
                        app_state.media.clear_compression_queue().await;
                        let _ = app_state.media.cancel_compression(None).await;
                    });
                    if let Some(ref t) = tray {
                        t.shutdown();
                    }
                    *control_flow = ControlFlow::Exit;
                } else {
                    window.set_minimized(false);
                    window.set_visible(true);
                    window.set_focus();
                    window_visible.store(true, Ordering::Relaxed);
                    let _ = app_state.event_tx.send(serde_json::json!({
                        "type": "close_requested",
                        "data": {
                            "is_recording": is_rec,
                            "is_compressing": is_comp,
                            "has_tray": tray.is_some()
                        }
                    }));
                }
            }
            Event::UserEvent(ev) => match ev {
                UserEvent::ShowWindow => {
                    window.set_minimized(false);
                    window.set_visible(true);
                    window.set_focus();
                    window_visible.store(true, Ordering::Relaxed);
                }
                UserEvent::HideToTray => {
                    window.set_visible(false);
                    window_visible.store(false, Ordering::Relaxed);
                    if !notified_tray_once.swap(true, Ordering::Relaxed) {
                        if let Some(ref t) = tray {
                            let is_en = rt_handle.block_on(async {
                                app_state.config.read().await.ui_lang.eq_ignore_ascii_case("en")
                            });
                            if is_en {
                                t.notify(
                                    "TakedaLive minimized to tray",
                                    "Monitoring live status in background. Click the tray icon to restore.",
                                );
                            } else {
                                t.notify(
                                    "TakedaLive 已转入托盘后台蹲播",
                                    "主播开播时将自动弹窗提醒，点击托盘图标可恢复窗口",
                                );
                            }
                        }
                    }
                }
                UserEvent::ToggleVisible => {
                    if window_visible.load(Ordering::Relaxed) {
                        window.set_visible(false);
                        window_visible.store(false, Ordering::Relaxed);
                    } else {
                        window.set_minimized(false);
                        window.set_visible(true);
                        window.set_focus();
                        window_visible.store(true, Ordering::Relaxed);
                    }
                }
                UserEvent::SetAlwaysOnTop(top) => {
                    window.set_always_on_top(top);
                }
                UserEvent::ToggleAlwaysOnTop => {
                    let next = rt_handle.block_on(async {
                        let mut cfg = app_state.config.write().await;
                        cfg.always_on_top = !cfg.always_on_top;
                        let val = cfg.always_on_top;
                        if let Err(e) = cfg.save_to_dir(&app_state.base_dir) {
                            log_warn!("Failed to persist config.json: {}", e);
                        }
                        val
                    });
                    window.set_always_on_top(next);
                    if let Some(ref t) = tray {
                        t.set_always_on_top(next);
                    }
                    let _ = app_state.event_tx.send(serde_json::json!({
                        "type": "window_state",
                        "data": { "always_on_top": next }
                    }));
                }
                UserEvent::CheckLiveNow => {
                    let st = app_state.clone();
                    rt_handle.spawn(async move {
                        let (ch, pref_edge) = {
                            let cfg = st.config.read().await;
                            (cfg.picarto_channel.clone(), cfg.preferred_edge.clone())
                        };
                        if let Ok(status) = fetch_picarto_status(&st.http, &ch, &pref_edge).await {
                            *st.picarto_status.write().await = Some(status.clone());
                            let _ = st.event_tx.send(serde_json::json!({
                                "type": "picarto_status",
                                "data": status
                            }));
                        }
                    });
                }
                UserEvent::SwitchToCli => {
                    rt_handle.block_on(async {
                        if app_state.media.recorder_state.read().await.is_recording {
                            let _ = app_state.media.stop_recording().await;
                        }
                        app_state.media.clear_compression_queue().await;
                        let _ = app_state.media.cancel_compression(None).await;
                    });
                    if let Some(ref t) = tray {
                        t.shutdown();
                    }
                    drop(single_guard.take());
                    if let Ok(exe) = std::env::current_exe() {
                        let mut cmd = std::process::Command::new(exe);
                        cmd.args(["--cli", "--wait-mutex"]);
                        #[cfg(windows)]
                        {
                            use std::os::windows::process::CommandExt;
                            cmd.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE
                        }
                        if let Err(e) = cmd.spawn() {
                            log_error!("Failed to launch CLI mode: {}", e);
                        }
                    }
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::Quit => {
                    rt_handle.block_on(async {
                        if app_state.media.recorder_state.read().await.is_recording {
                            let _ = app_state.media.stop_recording().await;
                        }
                        app_state.media.clear_compression_queue().await;
                        let _ = app_state.media.cancel_compression(None).await;
                    });
                    if let Some(ref t) = tray {
                        t.shutdown();
                    }
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}

fn spawn_picarto_poller(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut last_channel = String::new();
        let mut was_live: Option<bool> = None;

        loop {
            let (channel, pref_edge, auto_record, notify_on_live, is_en, comp_settings) = {
                let cfg = state.config.read().await;
                (
                    cfg.picarto_channel.clone(),
                    cfg.preferred_edge.clone(),
                    cfg.auto_record_on_live,
                    cfg.notify_on_live,
                    cfg.ui_lang.eq_ignore_ascii_case("en"),
                    cfg.compression.clone(),
                )
            };

            if channel != last_channel {
                last_channel = channel.clone();
                was_live = None;
                *state.manual_stopped_live_channel.write().await = None;
            }

            match fetch_picarto_status(&state.http, &channel, &pref_edge).await {
                Ok(status) => {
                    let is_live = status.online || status.streaming;
                    let stream_url = status.hls_url.clone().or_else(|| status.mp4_url.clone());
                    if !is_live {
                        *state.manual_stopped_live_channel.write().await = None;
                    }

                    {
                        let mut st = state.picarto_status.write().await;
                        *st = Some(status.clone());
                    }
                    let _ = state.event_tx.send(serde_json::json!({
                        "type": "picarto_status",
                        "data": status
                    }));

                    if let Some(ref tray) = state.tray {
                        let tip = if is_live {
                            if is_en {
                                format!("TakedaLive · LIVE: {} ({} viewers)", channel, status.viewers)
                            } else {
                                format!("TakedaLive · LIVE: {} ({} 观看)", channel, status.viewers)
                            }
                        } else if is_en {
                            format!("TakedaLive · Watching: {}", channel)
                        } else {
                            format!("TakedaLive · 待机蹲播: {}", channel)
                        };
                        tray.set_tooltip(&tip);
                    }

                    if was_live == Some(false) && is_live {
                        log_info!("Live transition detected for {}", channel);
                        if notify_on_live {
                            if let Some(ref tray) = state.tray {
                                let (title, body) = if is_en {
                                    let b = if auto_record {
                                        format!("{} (auto-recording started)", status.title)
                                    } else {
                                        format!("{} — Click to open window", status.title)
                                    };
                                    (format!("{} is LIVE!", channel), b)
                                } else {
                                    let b = if auto_record {
                                        format!("{}（已触发自动录制）", status.title)
                                    } else {
                                        format!("{} — 点击通知打开窗口观看", status.title)
                                    };
                                    (format!("{} 已开播！", channel), b)
                                };
                                tray.notify(&title, &body);
                            }
                        }
                        let _ = state.event_tx.send(serde_json::json!({
                            "type": "live_alert",
                            "data": {
                                "channel": channel,
                                "title": status.title,
                                "auto_record": auto_record
                            }
                        }));
                    }
                    was_live = Some(is_live);

                    if auto_record && is_live {
                        let manually_stopped = state
                            .manual_stopped_live_channel
                            .read()
                            .await
                            .as_deref()
                            .map(|c| c.eq_ignore_ascii_case(&channel))
                            .unwrap_or(false);
                        let already = state.media.recorder_state.read().await.is_recording;
                        if !already && !manually_stopped {
                            if let Some(u) = stream_url {
                                log_info!("Auto-record triggered for live channel {}", channel);
                                if let Err(e) = state
                                    .media
                                    .start_recording(channel.clone(), u, comp_settings)
                                    .await
                                {
                                    log_warn!("Auto-record failed: {}", e);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    log_warn!("Picarto poll error: {}", e);
                }
            }

            sleep(Duration::from_secs(12)).await;
        }
    });
}

fn serve_gz(bytes: &'static [u8], content_type: &'static str, cache: &'static str) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_ENCODING, "gzip")
        .header(header::VARY, "Accept-Encoding")
        .header(header::CACHE_CONTROL, cache)
        .body(Body::from(bytes))
        .unwrap()
}

async fn serve_index() -> Response {
    serve_gz(INDEX_HTML_GZ, "text/html; charset=utf-8", "no-cache")
}

async fn serve_hls_js() -> Response {
    serve_gz(
        HLS_JS_GZ,
        "application/javascript; charset=utf-8",
        "public, max-age=86400",
    )
}

async fn serve_design_css() -> Response {
    serve_gz(
        DESIGN_CSS_GZ,
        "text/css; charset=utf-8",
        "public, max-age=86400",
    )
}

async fn serve_i18n_js() -> Response {
    serve_gz(
        I18N_JS_GZ,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_app_js() -> Response {
    serve_gz(
        APP_JS_GZ,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_avatar_png() -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from(AVATAR_PNG))
        .unwrap()
}

async fn serve_ui_font() -> Response {
    let primary = resolve_app_dir().join("assets").join("ui-font.woff2");
    let path = if primary.is_file() {
        primary
    } else if let Some(cwd_path) = std::env::current_dir()
        .ok()
        .map(|d| d.join("assets").join("ui-font.woff2"))
        .filter(|p| p.is_file())
    {
        cwd_path
    } else {
        return err_resp(StatusCode::NOT_FOUND, "ui-font.woff2 not found");
    };

    match tokio::fs::read(&path).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "font/woff2")
            .header(header::CACHE_CONTROL, "public, max-age=604800")
            .body(Body::from(bytes))
            .unwrap(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_bootstrap(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let config = state.config.read().await.clone();
    let mut picarto = state.picarto_status.read().await.clone();
    if picarto.is_none() {
        if let Ok(fresh) = fetch_picarto_status(&state.http, &config.picarto_channel, &config.preferred_edge).await {
            let mut st = state.picarto_status.write().await;
            *st = Some(fresh.clone());
            picarto = Some(fresh);
        }
    }
    let hardware = state.media.hardware.read().await.clone();
    let recorder = state.media.recorder_state.read().await.clone();
    let compression = state.media.compression_state.read().await.clone();
    let compression_queue = state.media.list_compression_queue().await;

    let media_for_list = state.media.clone();
    let snaps_dir = state.snapshots_dir.clone();
    let logs_dir = state.chat_logs_dir.clone();
    let (recordings, snapshots, chat_logs) = tokio::task::spawn_blocking(move || {
        (
            media_for_list.list_recordings(),
            list_snapshots(&snaps_dir),
            list_chat_logs(&logs_dir),
        )
    })
    .await
    .unwrap_or_default();

    let chat_state = state.chat.state.read().await.clone();
    let chat_history: Vec<_> = {
        let h = state.chat.history.read().await;
        let skip = h.len().saturating_sub(300);
        h.iter().skip(skip).cloned().collect()
    };
    let update_state = state.updater.get_state().await;

    Json(serde_json::json!({
        "app_version": updater::APP_VERSION,
        "update": update_state,
        "config": config,
        "hardware": hardware,
        "picarto": picarto,
        "recorder": recorder,
        "compression": compression,
        "compression_queue": compression_queue,
        "recordings": recordings,
        "recordings_dir": state.media.recordings_dir.to_string_lossy(),
        "snapshots": snapshots,
        "snapshots_dir": state.snapshots_dir.to_string_lossy(),
        "chat_logs": chat_logs,
        "chat_logs_dir": state.chat_logs_dir.to_string_lossy(),
        "chat_state": chat_state,
        "chat_history": chat_history
    }))
}

async fn api_hardware(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.media.hardware.read().await.clone())
}

async fn api_picarto_status(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let (ch, pref_edge) = {
        let cfg = state.config.read().await;
        let c = if let Some(c) = params.get("channel").filter(|s| !s.trim().is_empty()) {
            c.trim().to_string()
        } else {
            cfg.picarto_channel.clone()
        };
        (c, cfg.preferred_edge.clone())
    };

    match fetch_picarto_status(&state.http, &ch, &pref_edge).await {
        Ok(status) => {
            if ch.eq_ignore_ascii_case(&state.config.read().await.picarto_channel) {
                let mut st = state.picarto_status.write().await;
                *st = Some(status.clone());
            }
            Json(status).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, format!("查询 Picarto 失败: {}", e)),
    }
}

async fn api_switch_channel(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SwitchChannelReq>,
) -> Response {
    let ch = req.channel.trim().to_string();
    if ch.is_empty() {
        return err_resp(StatusCode::BAD_REQUEST, "频道名不能为空");
    }
    let pref_edge = {
        let mut cfg = state.config.write().await;
        cfg.picarto_channel = ch.clone();
        if let Err(e) = cfg.save_to_dir(&state.base_dir) {
            log_warn!("Failed to persist config.json: {}", e);
        }
        cfg.preferred_edge.clone()
    };
    picarto::clear_edge_cache();
    match fetch_picarto_status(&state.http, &ch, &pref_edge).await {
        Ok(status) => {
            {
                let mut st = state.picarto_status.write().await;
                *st = Some(status.clone());
            }
            let _ = state.event_tx.send(serde_json::json!({
                "type": "picarto_status",
                "data": status
            }));
            Json(status).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, format!("切换频道失败: {}", e)),
    }
}

async fn api_probe_edges(State(state): State<Arc<AppState>>) -> Response {
    let (channel, stream_name) = {
        let ch = state.config.read().await.picarto_channel.clone();
        let sn = state
            .picarto_status
            .read()
            .await
            .as_ref()
            .and_then(|s| s.stream_name.clone())
            .unwrap_or_else(|| format!("golive+{}", ch));
        (ch, sn)
    };
    picarto::clear_edge_cache();
    let results = picarto::probe_edges(&state.http, &stream_name).await;
    let pref_edge = state.config.read().await.preferred_edge.clone();
    let mut active_edge: Option<String> = None;
    let mut edge_latency_ms: Option<u64> = None;
    if let Ok(fresh) = fetch_picarto_status(&state.http, &channel, &pref_edge).await {
        active_edge = fresh.edge_origin.clone();
        edge_latency_ms = fresh.edge_latency_ms;
        *state.picarto_status.write().await = Some(fresh.clone());
        let _ = state.event_tx.send(serde_json::json!({
            "type": "picarto_status",
            "data": fresh
        }));
    } else if let Some(best) = results.iter().find(|r| r.ok) {
        active_edge = Some(best.edge.clone());
        edge_latency_ms = best.latency_ms;
    }
    Json(serde_json::json!({
        "ok": true,
        "results": results,
        "active_edge": active_edge,
        "edge_latency_ms": edge_latency_ms
    }))
    .into_response()
}

async fn api_proxy_ws_mp4(
    State(state): State<Arc<AppState>>,
    ws: WebSocketUpgrade,
) -> Response {
    let (channel, pref_edge) = {
        let cfg = state.config.read().await;
        (cfg.picarto_channel.clone(), cfg.preferred_edge.clone())
    };
    let ws_url = {
        let cached = state.picarto_status.read().await.clone();
        cached.and_then(|s| s.ws_mp4_url)
    };
    let ws_url = match ws_url {
        Some(u) => u,
        None => match fetch_picarto_status(&state.http, &channel, &pref_edge).await {
            Ok(s) => {
                let u = s.ws_mp4_url.clone();
                *state.picarto_status.write().await = Some(s);
                match u {
                    Some(x) => x,
                    None => return err_resp(StatusCode::NOT_FOUND, "主播当前未开播，无可用 WS-MP4 流"),
                }
            }
            Err(e) => return err_resp(StatusCode::BAD_GATEWAY, format!("获取 WS-MP4 流失败: {}", e)),
        },
    };
    let proxy_url = state.dynamic_proxy.get();
    ws.on_upgrade(move |client_ws| handle_ws_mp4_proxy(client_ws, ws_url, proxy_url))
}

async fn handle_ws_mp4_proxy(
    client_ws: WebSocket,
    upstream_url: String,
    proxy_url: Option<String>,
) {
    use tokio_tungstenite::tungstenite::Message as TsMessage;
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    let upstream_ws = match proxy::connect_ws_with_proxy(
        &upstream_url,
        "https://picarto.tv",
        ua,
        proxy_url.as_deref(),
    )
    .await
    {
        Ok(s) => s,
        Err(e) => {
            log_warn!("WS-MP4 upstream connect failed ({}): {}", upstream_url, e);
            let (mut c_tx, _) = client_ws.split();
            let _ = c_tx.send(Message::Close(None)).await;
            return;
        }
    };

    let (mut c_tx, mut c_rx) = client_ws.split();
    let (mut u_tx, mut u_rx) = upstream_ws.split();

    let c_to_u = async {
        while let Some(Ok(msg)) = c_rx.next().await {
            let out = match msg {
                Message::Text(t) => TsMessage::Text(t),
                Message::Binary(b) => TsMessage::Binary(b),
                Message::Ping(p) => TsMessage::Ping(p),
                Message::Pong(p) => TsMessage::Pong(p),
                Message::Close(_) => {
                    let _ = u_tx.send(TsMessage::Close(None)).await;
                    break;
                }
            };
            if u_tx.send(out).await.is_err() {
                break;
            }
        }
    };

    let u_to_c = async {
        while let Some(Ok(msg)) = u_rx.next().await {
            let out = match msg {
                TsMessage::Text(t) => Message::Text(t),
                TsMessage::Binary(b) => Message::Binary(b),
                TsMessage::Ping(p) => Message::Ping(p),
                TsMessage::Pong(p) => Message::Pong(p),
                TsMessage::Close(_) => {
                    let _ = c_tx.send(Message::Close(None)).await;
                    break;
                }
                TsMessage::Frame(_) => continue,
            };
            if c_tx.send(out).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = c_to_u => {},
        _ = u_to_c => {},
    }
}

async fn api_live_m3u8(State(state): State<Arc<AppState>>) -> Response {
    let (channel, pref_edge) = {
        let cfg = state.config.read().await;
        (cfg.picarto_channel.clone(), cfg.preferred_edge.clone())
    };
    let hls_url = {
        let cached = state.picarto_status.read().await.clone();
        cached.and_then(|s| s.hls_url)
    };
    let hls_url = match hls_url {
        Some(u) => u,
        None => match fetch_picarto_status(&state.http, &channel, &pref_edge).await {
            Ok(s) => {
                let u = s.hls_url.clone();
                *state.picarto_status.write().await = Some(s);
                match u {
                    Some(x) => x,
                    None => return err_resp(StatusCode::NOT_FOUND, "主播当前未开播，无可用 HLS 流"),
                }
            }
            Err(e) => return err_resp(StatusCode::BAD_GATEWAY, format!("获取直播流失败: {}", e)),
        },
    };
    proxy_m3u8_internal(&state.stream_http, &state.seg_cache, &hls_url).await
}

async fn api_proxy_m3u8(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ProxyQuery>,
) -> Response {
    if !is_allowed_picarto_url(&q.url) {
        return err_resp(StatusCode::FORBIDDEN, "仅允许代理 Picarto 流媒体域名");
    }
    proxy_m3u8_internal(&state.stream_http, &state.seg_cache, &q.url).await
}

fn is_transient_status(status: reqwest::StatusCode) -> bool {
    matches!(
        status.as_u16(),
        429 | 502 | 503 | 504
    )
}

async fn fetch_with_retry(
    client: &Client,
    url: &str,
    referer: &str,
    max_attempts: usize,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut attempt = 0usize;
    loop {
        attempt += 1;
        match client.get(url).header("Referer", referer).send().await {
            Ok(resp) if is_transient_status(resp.status()) && attempt < max_attempts => {
                let backoff_ms = if attempt == 1 { 250 } else { 600 };
                log_warn!(
                    "Upstream transient {} for {}, retry {}/{} in {}ms",
                    resp.status(), url, attempt, max_attempts, backoff_ms
                );
                sleep(Duration::from_millis(backoff_ms)).await;
            }
            Ok(resp) => return Ok(resp),
            Err(e) if attempt < max_attempts => {
                let backoff_ms = if attempt == 1 { 250 } else { 600 };
                log_warn!(
                    "Upstream fetch error ({}) for {}, retry {}/{} in {}ms",
                    e, url, attempt, max_attempts, backoff_ms
                );
                sleep(Duration::from_millis(backoff_ms)).await;
            }
            Err(e) => return Err(e),
        }
    }
}

async fn proxy_m3u8_internal(
    http: &Client,
    seg_cache: &Arc<SegmentPrefetchCache>,
    url: &str,
) -> Response {
    match fetch_with_retry(http, url, "https://picarto.tv/", 3).await {
        Ok(resp) if resp.status().is_success() => {
            let final_url = resp.url().to_string();
            match resp.text().await {
                Ok(text) => {
                    let tail_segs = picarto::extract_segment_urls(&final_url, &text, 3);
                    if !tail_segs.is_empty() {
                        seg_cache.prefetch_many(http.clone(), tail_segs);
                    }
                    match rewrite_m3u8(&final_url, &text) {
                        Ok(rewritten) => Response::builder()
                            .status(StatusCode::OK)
                            .header(header::CONTENT_TYPE, "application/vnd.apple.mpegurl; charset=utf-8")
                            .header(header::CACHE_CONTROL, "no-cache")
                            .body(Body::from(rewritten))
                            .unwrap(),
                        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
                    }
                }
                Err(e) => err_resp(StatusCode::BAD_GATEWAY, e.to_string()),
            }
        }
        Ok(resp) => err_resp(
            StatusCode::BAD_GATEWAY,
            format!("上游 m3u8 返回状态码 {}", resp.status()),
        ),
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, format!("请求上游 m3u8 失败: {}", e)),
    }
}

async fn api_proxy_segment(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ProxyQuery>,
) -> Response {
    if !is_allowed_picarto_url(&q.url) {
        return err_resp(StatusCode::FORBIDDEN, "仅允许代理 Picarto 流媒体域名");
    }
    if let Some((data, ct)) = state
        .seg_cache
        .get_or_await_inflight(&q.url, Duration::from_secs(10))
        .await
    {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, ct)
            .header(header::CACHE_CONTROL, "no-cache")
            .header(header::CONTENT_LENGTH, data.len())
            .header("X-Cache", "HIT")
            .body(Body::from(data))
            .unwrap();
    }
    match fetch_with_retry(&state.stream_http, &q.url, "https://picarto.tv/", 3).await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::OK);
            let ct = resp
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("video/mp2t")
                .to_string();
            if status.is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    let len = bytes.len();
                    if len > 0 && len <= 8 * 1024 * 1024 {
                        state.seg_cache.put(q.url.clone(), bytes.clone(), ct.clone()).await;
                    }
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, ct)
                        .header(header::CACHE_CONTROL, "no-cache")
                        .header(header::CONTENT_LENGTH, len)
                        .header("X-Cache", "MISS")
                        .body(Body::from(bytes))
                        .unwrap();
                }
                return err_resp(StatusCode::BAD_GATEWAY, "读取上游分片数据失败");
            }
            let content_len = resp.headers().get(header::CONTENT_LENGTH).cloned();
            let stream = resp.bytes_stream();
            let mut builder = Response::builder()
                .status(status)
                .header(header::CONTENT_TYPE, ct)
                .header(header::CACHE_CONTROL, "no-cache");
            if let Some(cl) = content_len {
                builder = builder.header(header::CONTENT_LENGTH, cl);
            }
            builder.body(Body::from_stream(stream)).unwrap()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, format!("代理分片失败: {}", e)),
    }
}

async fn api_proxy_mp4(State(state): State<Arc<AppState>>) -> Response {
    let mp4_url = state
        .picarto_status
        .read()
        .await
        .as_ref()
        .and_then(|s| s.mp4_url.clone());
    let Some(url) = mp4_url else {
        return err_resp(StatusCode::NOT_FOUND, "当前无可用 MP4 直播流");
    };
    match state
        .mp4_http
        .get(&url)
        .header("Referer", "https://picarto.tv/")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "video/mp4")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from_stream(resp.bytes_stream()))
            .unwrap(),
        Ok(resp) => err_resp(
            StatusCode::BAD_GATEWAY,
            format!("上游 MP4 返回 {}", resp.status()),
        ),
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, format!("代理 MP4 失败: {}", e)),
    }
}

fn is_allowed_picarto_url(raw: &str) -> bool {
    url::Url::parse(raw)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
        .map(|h| h == "picarto.tv" || h.ends_with(".picarto.tv"))
        .unwrap_or(false)
}

async fn api_update_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateSettingsReq>,
) -> impl IntoResponse {
    let mut cfg = state.config.write().await;
    if let Some(ar) = req.auto_record_on_live {
        cfg.auto_record_on_live = ar;
    }
    if let Some(ca) = req.close_action {
        let norm = config::normalize_close_action(&ca);
        cfg.close_action = norm.clone();
        cfg.close_to_tray = norm == "tray";
    } else if let Some(ct) = req.close_to_tray {
        cfg.close_to_tray = ct;
        cfg.close_action = if ct { "tray".to_string() } else { "quit".to_string() };
    }
    if let Some(nl) = req.notify_on_live {
        cfg.notify_on_live = nl;
    }
    if let Some(top) = req.always_on_top {
        cfg.always_on_top = top;
        if let Some(ref t) = state.tray {
            t.set_always_on_top(top);
        }
        if let Some(ref proxy) = state.ui_proxy {
            let _ = proxy.send_event(UserEvent::SetAlwaysOnTop(top));
        }
        let _ = state.event_tx.send(serde_json::json!({
            "type": "window_state",
            "data": { "always_on_top": top }
        }));
    }
    if let Some(asc) = req.auto_save_chat {
        cfg.auto_save_chat = asc;
        state.chat.auto_save_chat.store(asc, Ordering::Relaxed);
    }
    if let Some(hs) = req.host_msg_sound {
        cfg.host_msg_sound = hs;
    }
    if let Some(wn) = req.weak_network_mode {
        cfg.weak_network_mode = wn;
    }
    if let Some(acu) = req.auto_check_update {
        cfg.auto_check_update = acu;
    }
    if let Some(csc) = req.copy_snapshot_to_clipboard {
        cfg.copy_snapshot_to_clipboard = csc;
    }
    if let Some(ath) = req.auto_translate_host {
        cfg.auto_translate_host = ath;
    }
    if let Some(bms) = req.bookmarks {
        cfg.bookmarks = bms
            .into_iter()
            .filter_map(|b| {
                let ch = b.picarto_channel.trim().to_string();
                if ch.is_empty() {
                    return None;
                }
                let room = b.fc2_room_id.trim().to_string();
                let name = if b.name.trim().is_empty() {
                    ch.clone()
                } else {
                    b.name.trim().to_string()
                };
                Some(config::ChannelBookmark {
                    name,
                    picarto_channel: ch,
                    fc2_room_id: room,
                })
            })
            .take(20)
            .collect();
    }
    if let Some(edge) = req.preferred_edge {
        let norm = picarto::normalize_edge(&edge);
        if cfg.preferred_edge != norm {
            cfg.preferred_edge = norm;
            picarto::clear_edge_cache();
        }
    }
    if let Some(eng) = req.translate_engine {
        cfg.translate_engine = translator::normalize_engine(&eng).to_string();
    }
    if let Some(fmt) = req.translate_api_format {
        cfg.translate_api_format = translator::normalize_api_format(&fmt).to_string();
    }
    if let Some(url) = req.translate_api_url {
        cfg.translate_api_url = if url.trim().is_empty() {
            translator::DEFAULT_TRANSLATE_URL.to_string()
        } else {
            url.trim().to_string()
        };
    }
    if let Some(model) = req.translate_model {
        cfg.translate_model = if model.trim().is_empty() {
            translator::DEFAULT_TRANSLATE_MODEL.to_string()
        } else {
            model.trim().to_string()
        };
    }
    if let Some(key) = req.translate_api_key.or(req.zhipu_api_key) {
        cfg.translate_api_key = key.trim().to_string();
    }
    if let Some(lang) = req.ui_lang {
        let norm = if lang.eq_ignore_ascii_case("en") { "en" } else { "zh" };
        cfg.ui_lang = norm.to_string();
        if let Some(ref t) = state.tray {
            t.set_lang(norm);
        }
    }
    if let Some(comp) = req.compression {
        cfg.compression = comp;
    }
    if let Err(e) = cfg.save_to_dir(&state.base_dir) {
        log_warn!("Failed to persist config.json: {}", e);
    }
    Json(cfg.clone())
}

fn parse_png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[0..8] != PNG_MAGIC {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h))
}

fn sanitize_slug(raw: &str) -> String {
    let s: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(40)
        .collect();
    if s.is_empty() {
        "stream".to_string()
    } else {
        s
    }
}

fn list_snapshots(dir: &Path) -> Vec<SnapshotEntry> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_png = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("png"))
            .unwrap_or(false);
        if !is_png {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta
            .modified()
            .map(util::system_time_to_local_ymd_hms)
            .unwrap_or_default();
        let file_name = entry.file_name().to_string_lossy().to_string();
        out.push(SnapshotEntry {
            file_name,
            size_bytes: meta.len(),
            modified,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.file_name.cmp(&a.file_name)));
    out
}

async fn api_save_snapshot(
    State(state): State<Arc<AppState>>,
    Query(q): Query<SnapshotQuery>,
    body: bytes::Bytes,
) -> Response {
    let Some((width, height)) = parse_png_dimensions(&body) else {
        return err_resp(StatusCode::BAD_REQUEST, "INVALID_PNG");
    };
    let channel = match q.channel.filter(|s| !s.trim().is_empty()) {
        Some(c) => sanitize_slug(&c),
        None => sanitize_slug(&state.config.read().await.picarto_channel),
    };
    if let Err(e) = tokio::fs::create_dir_all(&state.snapshots_dir).await {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("创建截图目录失败: {}", e));
    }
    let file_name = format!(
        "{}_{}_{}.png",
        channel,
        util::now_filename_ts(),
        util::next_id()
    );
    let path = state.snapshots_dir.join(&file_name);
    if let Err(e) = tokio::fs::write(&path, &body).await {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("保存截图失败: {}", e));
    }
    let size_bytes = body.len() as u64;
    log_info!(
        "Snapshot saved: {} ({}x{}, {} B)",
        file_name, width, height, size_bytes
    );
    Json(serde_json::json!({
        "ok": true,
        "file_name": file_name,
        "size_bytes": size_bytes,
        "width": width,
        "height": height
    }))
    .into_response()
}

async fn api_list_snapshots(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let dir = state.snapshots_dir.clone();
    let list = tokio::task::spawn_blocking(move || list_snapshots(&dir))
        .await
        .unwrap_or_default();
    Json(list)
}

async fn api_open_snapshots_dir(State(state): State<Arc<AppState>>) -> Response {
    let dir = &state.snapshots_dir;
    let _ = std::fs::create_dir_all(dir);
    match std::process::Command::new("explorer.exe").arg(dir).spawn() {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("打开截图目录失败: {}", e)),
    }
}

async fn api_serve_snapshot(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.snapshots_dir.join(&name);
    match tokio::fs::read(&path).await {
        Ok(data) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/png")
            .header(header::CACHE_CONTROL, "public, max-age=3600")
            .body(Body::from(data))
            .unwrap(),
        Err(_) => err_resp(StatusCode::NOT_FOUND, "截图不存在"),
    }
}

async fn api_delete_snapshot(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.snapshots_dir.join(&name);
    match std::fs::remove_file(&path) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_hide_to_tray(State(state): State<Arc<AppState>>) -> Response {
    if let Some(ref proxy) = state.ui_proxy {
        let _ = proxy.send_event(UserEvent::HideToTray);
        Json(serde_json::json!({ "ok": true })).into_response()
    } else {
        err_resp(StatusCode::BAD_REQUEST, "NO_TRAY")
    }
}

async fn api_set_always_on_top(
    State(state): State<Arc<AppState>>,
    body: Option<Json<SetAlwaysOnTopReq>>,
) -> Response {
    let requested = body.and_then(|Json(r)| r.always_on_top);
    let next = {
        let mut cfg = state.config.write().await;
        let val = requested.unwrap_or(!cfg.always_on_top);
        cfg.always_on_top = val;
        if let Err(e) = cfg.save_to_dir(&state.base_dir) {
            log_warn!("Failed to persist config.json: {}", e);
        }
        val
    };
    if let Some(ref t) = state.tray {
        t.set_always_on_top(next);
    }
    if let Some(ref proxy) = state.ui_proxy {
        let _ = proxy.send_event(UserEvent::SetAlwaysOnTop(next));
    }
    let _ = state.event_tx.send(serde_json::json!({
        "type": "window_state",
        "data": { "always_on_top": next }
    }));
    Json(serde_json::json!({
        "ok": true,
        "always_on_top": next,
        "applied": state.ui_proxy.is_some()
    }))
    .into_response()
}

async fn api_notify_test(State(state): State<Arc<AppState>>) -> Response {
    if let Some(ref tray) = state.tray {
        let is_en = state.config.read().await.ui_lang.eq_ignore_ascii_case("en");
        if is_en {
            tray.notify(
                "TakedaLive Desktop Alerts Ready",
                "You will be notified when the channel goes live. Click an alert to focus the window.",
            );
        } else {
            tray.notify(
                "TakedaLive 桌面通知正常",
                "主播开播时将自动弹窗提醒，点击通知可快速唤起窗口",
            );
        }
        Json(serde_json::json!({ "ok": true })).into_response()
    } else {
        err_resp(StatusCode::BAD_REQUEST, "NO_TRAY")
    }
}

async fn api_app_quit(State(state): State<Arc<AppState>>) -> Response {
    if let Some(ref proxy) = state.ui_proxy {
        let _ = proxy.send_event(UserEvent::Quit);
        Json(serde_json::json!({ "ok": true })).into_response()
    } else {
        err_resp(StatusCode::BAD_REQUEST, "NO_GUI")
    }
}

async fn api_app_close_decision(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CloseDecisionReq>,
) -> Response {
    let act = if req.action.eq_ignore_ascii_case("tray") {
        "tray"
    } else {
        "quit"
    };
    if req.remember.unwrap_or(false) {
        let mut cfg = state.config.write().await;
        cfg.close_action = act.to_string();
        cfg.close_to_tray = act == "tray";
        if let Err(e) = cfg.save_to_dir(&state.base_dir) {
            log_warn!("Failed to persist config.json: {}", e);
        }
    }
    if let Some(ref proxy) = state.ui_proxy {
        let ev = if act == "tray" {
            UserEvent::HideToTray
        } else {
            UserEvent::Quit
        };
        let _ = proxy.send_event(ev);
        Json(serde_json::json!({ "ok": true, "action": act })).into_response()
    } else {
        Json(serde_json::json!({ "ok": true, "action": act, "applied": false })).into_response()
    }
}

async fn api_app_switch_cli(State(state): State<Arc<AppState>>) -> Response {
    if let Some(ref proxy) = state.ui_proxy {
        let _ = proxy.send_event(UserEvent::SwitchToCli);
        Json(serde_json::json!({ "ok": true })).into_response()
    } else {
        err_resp(StatusCode::BAD_REQUEST, "NO_GUI")
    }
}

async fn api_record_start(State(state): State<Arc<AppState>>) -> Response {
    let (channel, pref_edge, comp_settings) = {
        let cfg = state.config.read().await;
        (cfg.picarto_channel.clone(), cfg.preferred_edge.clone(), cfg.compression.clone())
    };
    let status = match fetch_picarto_status(&state.http, &channel, &pref_edge).await {
        Ok(s) => {
            *state.picarto_status.write().await = Some(s.clone());
            s
        }
        Err(e) => return err_resp(StatusCode::BAD_GATEWAY, format!("获取直播状态失败: {}", e)),
    };

    if !(status.online || status.streaming) {
        return err_resp(
            StatusCode::CONFLICT,
            format!("主播 {} 当前离线，可开启「开播自动录制」等待开播", channel),
        );
    }

    let Some(stream_url) = status.hls_url.or(status.mp4_url) else {
        return err_resp(StatusCode::NOT_FOUND, "未解析到可用直播流地址");
    };

    *state.manual_stopped_live_channel.write().await = None;
    match state
        .media
        .start_recording(channel, stream_url, comp_settings)
        .await
    {
        Ok(file) => Json(serde_json::json!({ "ok": true, "file": file })).into_response(),
        Err(e) => err_resp(StatusCode::CONFLICT, e.to_string()),
    }
}

async fn api_record_stop(State(state): State<Arc<AppState>>) -> Response {
    let rec_ch = state.media.recorder_state.read().await.channel.clone();
    match state.media.stop_recording().await {
        Ok(()) => {
            if let Some(ch) = rec_ch {
                *state.manual_stopped_live_channel.write().await = Some(ch);
            }
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::CONFLICT, e.to_string()),
    }
}

async fn api_compress_file(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CompressFileReq>,
) -> Response {
    if req.file_name.contains("..") || req.file_name.contains('/') || req.file_name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.media.recordings_dir.join(&req.file_name);
    if !path.is_file() {
        return err_resp(StatusCode::NOT_FOUND, "录播文件不存在");
    }
    let settings = match req.compression {
        Some(c) => c,
        None => state.config.read().await.compression.clone(),
    };
    match state.media.enqueue_compression(path, settings).await {
        Ok(job) => {
            let queue = state.media.list_compression_queue().await;
            Json(serde_json::json!({ "ok": true, "job": job, "queue": queue })).into_response()
        }
        Err(e) => err_resp(StatusCode::CONFLICT, e.to_string()),
    }
}

async fn api_compress_cancel(
    State(state): State<Arc<AppState>>,
    body: Option<Json<CancelCompressReq>>,
) -> Response {
    let job_id = body.and_then(|Json(r)| r.job_id);
    match state.media.cancel_compression(job_id.as_deref()).await {
        Ok(action) => Json(serde_json::json!({ "ok": true, "action": action })).into_response(),
        Err(e) => err_resp(StatusCode::CONFLICT, e.to_string()),
    }
}

async fn api_compress_clear_queue(State(state): State<Arc<AppState>>) -> Response {
    let cleared = state.media.clear_compression_queue().await;
    Json(serde_json::json!({ "ok": true, "cleared": cleared })).into_response()
}

async fn api_list_recordings(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let media = state.media.clone();
    let list = tokio::task::spawn_blocking(move || media.list_recordings())
        .await
        .unwrap_or_default();
    Json(list)
}

async fn api_open_recordings_dir(State(state): State<Arc<AppState>>) -> Response {
    let dir = &state.media.recordings_dir;
    let _ = std::fs::create_dir_all(dir);
    match std::process::Command::new("explorer.exe").arg(dir).spawn() {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("打开目录失败: {}", e)),
    }
}

async fn api_serve_recording(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
    headers: HeaderMap,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.media.recordings_dir.join(&name);
    let Ok(meta) = tokio::fs::metadata(&path).await else {
        return err_resp(StatusCode::NOT_FOUND, "文件不存在");
    };
    let file_len = meta.len();
    let content_type = if name.ends_with(".mp4") {
        "video/mp4"
    } else if name.ends_with(".ts") {
        "video/mp2t"
    } else {
        "application/octet-stream"
    };

    // Support HTTP Range requests so browser video seeking works smoothly on local MP4 recordings
    if let Some(range_val) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some(spec) = range_val.strip_prefix("bytes=") {
            let mut parts = spec.split('-');
            let start: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let end: u64 = parts
                .next()
                .and_then(|s| if s.is_empty() { None } else { s.parse().ok() })
                .unwrap_or_else(|| file_len.saturating_sub(1))
                .min(file_len.saturating_sub(1));
            if start <= end && start < file_len {
                let chunk_len = end - start + 1;
                if let Ok(mut file) = tokio::fs::File::open(&path).await {
                    use tokio::io::{AsyncReadExt, AsyncSeekExt};
                    if file.seek(std::io::SeekFrom::Start(start)).await.is_ok() {
                        let limited = file.take(chunk_len);
                        let stream = tokio_util_reader_stream(limited);
                        return Response::builder()
                            .status(StatusCode::PARTIAL_CONTENT)
                            .header(header::CONTENT_TYPE, content_type)
                            .header(header::ACCEPT_RANGES, "bytes")
                            .header(header::CONTENT_LENGTH, chunk_len)
                            .header(
                                header::CONTENT_RANGE,
                                format!("bytes {}-{}/{}", start, end, file_len),
                            )
                            .body(Body::from_stream(stream))
                            .unwrap();
                    }
                }
            }
        }
    }

    match tokio::fs::File::open(&path).await {
        Ok(file) => {
            let stream = tokio_util_reader_stream(file);
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CONTENT_LENGTH, file_len)
                .body(Body::from_stream(stream))
                .unwrap()
        }
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

fn tokio_util_reader_stream<R>(
    reader: R,
) -> impl futures_util::Stream<Item = Result<bytes::Bytes, std::io::Error>> + Send + 'static
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    futures_util::stream::unfold(reader, |mut r| async move {
        use tokio::io::AsyncReadExt;
        let mut buf = vec![0u8; 64 * 1024];
        match r.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok(bytes::Bytes::from(buf)), r))
            }
            Err(e) => Some((Err(e), r)),
        }
    })
}

async fn api_delete_recording(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.media.recordings_dir.join(&name);
    match std::fs::remove_file(&path) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_chat_state(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let st = state.chat.state.read().await.clone();
    let history: Vec<_> = {
        let h = state.chat.history.read().await;
        let skip = h.len().saturating_sub(300);
        h.iter().skip(skip).cloned().collect()
    };
    Json(serde_json::json!({
        "state": st,
        "history": history
    }))
}

fn list_chat_logs(dir: &Path) -> Vec<ChatLogEntry> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != "txt" && ext != "json" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta
            .modified()
            .map(util::system_time_to_local_ymd_hms)
            .unwrap_or_default();
        let file_name = entry.file_name().to_string_lossy().to_string();
        out.push(ChatLogEntry {
            file_name,
            size_bytes: meta.len(),
            modified,
            format: ext,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.file_name.cmp(&a.file_name)));
    out
}

async fn api_export_chat_log(
    State(state): State<Arc<AppState>>,
    body: Option<Json<ExportChatLogReq>>,
) -> Response {
    let fmt = body
        .and_then(|Json(r)| r.format)
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s == "json")
        .unwrap_or_else(|| "txt".to_string());

    let chat_st = state.chat.state.read().await.clone();
    let msgs: Vec<_> = state
        .chat
        .history
        .read()
        .await
        .iter()
        .filter(|m| fc2_chat::is_archivable_message(m))
        .cloned()
        .collect();

    if msgs.is_empty() {
        return err_resp(StatusCode::CONFLICT, "CHAT_HISTORY_EMPTY");
    }

    if let Err(e) = tokio::fs::create_dir_all(&state.chat_logs_dir).await {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("创建聊天记录目录失败: {}", e));
    }

    let room_slug = fc2_chat::sanitize_room_slug(&chat_st.room_id);
    let file_name = format!("fc2_{}_{}.{}", room_slug, util::now_filename_ts(), fmt);
    let path = state.chat_logs_dir.join(&file_name);
    let exported_at = util::now_ymd_hms();
    let count = msgs.len();

    let payload = if fmt == "json" {
        match serde_json::to_string_pretty(&serde_json::json!({
            "room_id": chat_st.room_id,
            "domain": chat_st.domain,
            "room_title": chat_st.room_title,
            "exported_at": exported_at,
            "count": count,
            "messages": msgs
        })) {
            Ok(s) => s,
            Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        }
    } else {
        let mut out = format!(
            "# TakedaLive FC2 Chat Archive\n# Room: {} | Title: {} | Exported: {} | Count: {}\n\n",
            chat_st.room_id,
            chat_st.room_title.replace('\n', " ").replace('\r', " "),
            exported_at,
            count
        );
        for m in &msgs {
            out.push_str(&fc2_chat::format_chat_line(m));
            out.push('\n');
        }
        out
    };

    if let Err(e) = tokio::fs::write(&path, payload.as_bytes()).await {
        return err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("保存聊天记录失败: {}", e));
    }
    let size_bytes = payload.len() as u64;
    log_info!("Chat log exported: {} ({} msgs, {} B)", file_name, count, size_bytes);
    Json(serde_json::json!({
        "ok": true,
        "file_name": file_name,
        "format": fmt,
        "count": count,
        "size_bytes": size_bytes
    }))
    .into_response()
}

async fn api_list_chat_logs(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let dir = state.chat_logs_dir.clone();
    let list = tokio::task::spawn_blocking(move || list_chat_logs(&dir))
        .await
        .unwrap_or_default();
    Json(list)
}

async fn api_open_chat_logs_dir(State(state): State<Arc<AppState>>) -> Response {
    let dir = &state.chat_logs_dir;
    let _ = std::fs::create_dir_all(dir);
    match std::process::Command::new("explorer.exe").arg(dir).spawn() {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, format!("打开聊天记录目录失败: {}", e)),
    }
}

async fn api_serve_chat_log(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.chat_logs_dir.join(&name);
    let content_type = if name.to_ascii_lowercase().ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "text/plain; charset=utf-8"
    };
    match tokio::fs::read(&path).await {
        Ok(data) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, content_type)
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from(data))
            .unwrap(),
        Err(_) => err_resp(StatusCode::NOT_FOUND, "聊天记录文件不存在"),
    }
}

async fn api_delete_chat_log(
    State(state): State<Arc<AppState>>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return err_resp(StatusCode::BAD_REQUEST, "非法文件名");
    }
    let path = state.chat_logs_dir.join(&name);
    match std::fs::remove_file(&path) {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_update_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.updater.get_state().await)
}

async fn api_update_check(State(state): State<Arc<AppState>>) -> Response {
    let snap = state.updater.check_now(updater::FIXED_UPDATE_REPO).await;
    Json(snap).into_response()
}

async fn api_update_download(State(state): State<Arc<AppState>>) -> Response {
    if state.media.recorder_state.read().await.is_recording {
        return err_resp(StatusCode::CONFLICT, "RECORDING_ACTIVE");
    }
    if state.media.is_compressing().await {
        return err_resp(StatusCode::CONFLICT, "COMPRESSING_ACTIVE");
    }
    match state.updater.download_update().await {
        Ok(snap) => Json(snap).into_response(),
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn api_update_cancel(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    state.updater.cancel_download();
    Json(serde_json::json!({ "ok": true }))
}

async fn api_update_apply(State(state): State<Arc<AppState>>) -> Response {
    if state.media.recorder_state.read().await.is_recording {
        return err_resp(StatusCode::CONFLICT, "RECORDING_ACTIVE");
    }
    if state.media.is_compressing().await {
        return err_resp(StatusCode::CONFLICT, "COMPRESSING_ACTIVE");
    }
    match state.updater.spawn_apply_and_exit().await {
        Ok(()) => {
            if let Some(proxy) = state.ui_proxy.clone() {
                tokio::spawn(async move {
                    sleep(Duration::from_millis(250)).await;
                    let _ = proxy.send_event(UserEvent::Quit);
                });
            }
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn api_chat_send(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OutgoingComment>,
) -> Response {
    match state.chat.send_comment(req).await {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => {
            log_warn!("API /api/chat/send failed: {}", e);
            err_resp(StatusCode::BAD_REQUEST, e.to_string())
        }
    }
}

async fn api_chat_translate(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TranslateChatReq>,
) -> Response {
    let (cfg_engine, cfg_format, cfg_url, cfg_model, cfg_key, cfg_lang) = {
        let cfg = state.config.read().await;
        (
            cfg.translate_engine.clone(),
            cfg.translate_api_format.clone(),
            cfg.translate_api_url.clone(),
            cfg.translate_model.clone(),
            cfg.translate_api_key.clone(),
            cfg.ui_lang.clone(),
        )
    };
    let engine = req
        .engine
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_engine);
    let api_format = req
        .api_format
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_format);
    let api_url = req
        .api_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_url);
    let model = req
        .model
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_model);
    let api_key = req
        .api_key
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_key);
    let target_lang = req
        .target_lang
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_lang);
    match state
        .translator
        .translate(&engine, &api_format, &api_url, &model, &api_key, &req.text, &target_lang)
        .await
    {
        Ok((translated, cached, used_model)) => Json(serde_json::json!({
            "ok": true,
            "translated": translated,
            "cached": cached,
            "engine": translator::normalize_engine(&engine),
            "model": used_model,
            "target_lang": target_lang
        }))
        .into_response(),
        Err(e) => {
            let code = e.to_string();
            let status = if code == "TRANSLATE_API_KEY_EMPTY" || code == "TRANSLATE_INVALID_URL" || code == "TRANSLATE_EMPTY" {
                StatusCode::BAD_REQUEST
            } else if code == "TRANSLATE_RATE_LIMIT" {
                StatusCode::TOO_MANY_REQUESTS
            } else if code == "TRANSLATE_AUTH_FAILED" {
                StatusCode::UNAUTHORIZED
            } else if code == "TRANSLATE_ENDPOINT_NOT_FOUND" {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::BAD_GATEWAY
            };
            err_resp(status, code)
        }
    }
}

async fn api_chat_models(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ListModelsReq>,
) -> Response {
    let (cfg_format, cfg_url, cfg_key) = {
        let cfg = state.config.read().await;
        (
            cfg.translate_api_format.clone(),
            cfg.translate_api_url.clone(),
            cfg.translate_api_key.clone(),
        )
    };
    let api_format = req
        .api_format
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_format);
    let api_url = req
        .api_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_url);
    let api_key = req
        .api_key
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_key);

    match state
        .translator
        .list_models(&api_format, &api_url, &api_key)
        .await
    {
        Ok((models, endpoint)) => Json(serde_json::json!({
            "ok": true,
            "models": models,
            "count": models.len(),
            "endpoint": endpoint,
            "api_format": translator::normalize_api_format(&api_format)
        }))
        .into_response(),
        Err(e) => {
            let code = e.to_string();
            let status = if code == "TRANSLATE_API_KEY_EMPTY" || code == "TRANSLATE_INVALID_URL" {
                StatusCode::BAD_REQUEST
            } else if code == "TRANSLATE_RATE_LIMIT" {
                StatusCode::TOO_MANY_REQUESTS
            } else if code == "TRANSLATE_AUTH_FAILED" {
                StatusCode::UNAUTHORIZED
            } else if code == "TRANSLATE_ENDPOINT_NOT_FOUND" || code == "TRANSLATE_MODELS_EMPTY" {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::BAD_GATEWAY
            };
            err_resp(status, code)
        }
    }
}

async fn api_chat_switch(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SwitchChatReq>,
) -> Response {
    let domain = req
        .domain
        .unwrap_or_else(|| "https://guangdongvideo.com".to_string());
    let room_id = req.room_id.trim().to_string();
    if room_id.is_empty() {
        return err_resp(StatusCode::BAD_REQUEST, "房间号不能为空");
    }
    {
        let mut cfg = state.config.write().await;
        cfg.fc2_domain = domain.clone();
        cfg.fc2_room_id = room_id.clone();
        if let Err(e) = cfg.save_to_dir(&state.base_dir) {
            log_warn!("Failed to persist config.json: {}", e);
        }
    }
    match state.chat.switch_room(domain, room_id).await {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_chat_reconnect(State(state): State<Arc<AppState>>) -> Response {
    match state.chat.reconnect().await {
        Ok(()) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn ws_events_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_client(socket, state))
}

async fn handle_ws_client(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.event_tx.subscribe();

    loop {
        tokio::select! {
            recv_res = rx.recv() => {
                match recv_res {
                    Ok(ev) => {
                        if sender.send(Message::Text(ev.to_string())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        log_warn!("Local /ws/events lagged by {} events", n);
                        continue;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            client_msg = receiver.next() => {
                match client_msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_png_dimensions_valid_and_invalid() {
        let mut hdr = Vec::new();
        hdr.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        hdr.extend_from_slice(&13u32.to_be_bytes());
        hdr.extend_from_slice(b"IHDR");
        hdr.extend_from_slice(&1280u32.to_be_bytes());
        hdr.extend_from_slice(&720u32.to_be_bytes());
        assert_eq!(parse_png_dimensions(&hdr), Some((1280, 720)));
        assert_eq!(parse_png_dimensions(b"not a png file at all 123456"), None);
    }

    #[test]
    fn sanitize_slug_strips_unsafe_chars() {
        assert_eq!(sanitize_slug("Takeda../01?a"), "Takeda01a");
        assert_eq!(sanitize_slug("///"), "stream");
    }

    #[test]
    fn list_chat_logs_filters_txt_and_json_only() {
        let dir = std::env::temp_dir().join(format!("takedalive_logs_list_{}", util::next_id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "hello").unwrap();
        std::fs::write(dir.join("b.json"), "{}").unwrap();
        std::fs::write(dir.join("c.png"), "png").unwrap();
        std::fs::write(dir.join("d.tmp"), "tmp").unwrap();

        let entries = list_chat_logs(&dir);
        let mut names: Vec<&str> = entries.iter().map(|e| e.file_name.as_str()).collect();
        names.sort();
        assert_eq!(names, vec!["a.txt", "b.json"]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn is_transient_status_matches_retryable_codes() {
        assert!(is_transient_status(reqwest::StatusCode::TOO_MANY_REQUESTS));
        assert!(is_transient_status(reqwest::StatusCode::BAD_GATEWAY));
        assert!(is_transient_status(reqwest::StatusCode::SERVICE_UNAVAILABLE));
        assert!(is_transient_status(reqwest::StatusCode::GATEWAY_TIMEOUT));
        assert!(!is_transient_status(reqwest::StatusCode::OK));
        assert!(!is_transient_status(reqwest::StatusCode::NOT_FOUND));
        assert!(!is_transient_status(reqwest::StatusCode::FORBIDDEN));
    }
}
