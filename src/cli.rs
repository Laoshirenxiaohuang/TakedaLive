use anyhow::Result;
use reqwest::Client;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tokio::time::{sleep, Duration};

use crate::config::AppConfig;
use crate::hardware::{detect_hardware, HardwareReport};
use crate::picarto::{fetch_picarto_status, PicartoStatus};
use crate::proxy::{self, DynamicProxy};
use crate::recorder::MediaManager;
use crate::tray::SingleInstanceGuard;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

static CTRL_C_STOP: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    Status,
    ToggleRecord,
    ToggleAutoRecord,
    SwitchChannel(String),
    CheckNow,
    SwitchGui { force: bool },
    Help,
    Quit,
    Unknown(String),
}

pub fn parse_cli_command(line: &str) -> Option<CliCommand> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let head = parts.next().unwrap_or("").to_ascii_lowercase();
    let rest = parts.next().map(str::trim).unwrap_or("");
    let cmd = match head.as_str() {
        "s" | "status" => CliCommand::Status,
        "r" | "rec" | "record" => CliCommand::ToggleRecord,
        "a" | "auto" => CliCommand::ToggleAutoRecord,
        "c" | "channel" => {
            if rest.is_empty() {
                CliCommand::Unknown(trimmed.to_string())
            } else {
                CliCommand::SwitchChannel(rest.to_string())
            }
        }
        "k" | "check" => CliCommand::CheckNow,
        "g" | "gui" => CliCommand::SwitchGui { force: false },
        "g!" | "gui!" => CliCommand::SwitchGui { force: true },
        "h" | "help" | "?" => CliCommand::Help,
        "q" | "quit" | "exit" => CliCommand::Quit,
        _ => CliCommand::Unknown(trimmed.to_string()),
    };
    Some(cmd)
}

#[cfg(windows)]
mod win_console {
    use std::os::raw::c_void;

    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const STD_INPUT_HANDLE: u32 = (-10i32) as u32;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const FILE_TYPE_DISK: u32 = 1;
    const FILE_TYPE_PIPE: u32 = 3;
    const CP_UTF8: u32 = 65001;

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
        fn AllocConsole() -> i32;
        fn SetConsoleCP(w_code_page_id: u32) -> i32;
        fn SetConsoleOutputCP(w_code_page_id: u32) -> i32;
        fn SetConsoleTitleW(lp_console_title: *const u16) -> i32;
        fn GetStdHandle(n_std_handle: u32) -> *mut c_void;
        fn GetFileType(h_file: *mut c_void) -> u32;
        fn SetConsoleCtrlHandler(
            handler_routine: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    unsafe extern "system" fn ctrl_handler(_ctrl_type: u32) -> i32 {
        super::CTRL_C_STOP.store(true, std::sync::atomic::Ordering::SeqCst);
        1
    }

    pub fn attach_or_alloc() -> bool {
        unsafe {
            let h_in = GetStdHandle(STD_INPUT_HANDLE);
            let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
            let in_type = if h_in.is_null() { 0 } else { GetFileType(h_in) };
            let out_type = if h_out.is_null() { 0 } else { GetFileType(h_out) };
            let is_redirected = matches!(in_type, FILE_TYPE_DISK | FILE_TYPE_PIPE)
                || matches!(out_type, FILE_TYPE_DISK | FILE_TYPE_PIPE);

            let ok = if is_redirected {
                true
            } else if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
                true
            } else {
                AllocConsole() != 0
            };

            if !is_redirected && ok {
                SetConsoleCP(CP_UTF8);
                SetConsoleOutputCP(CP_UTF8);
                let title: Vec<u16> = "TakedaLive CLI - Pure Recorder Mode\0"
                    .encode_utf16()
                    .collect();
                SetConsoleTitleW(title.as_ptr());
            }
            let _ = SetConsoleCtrlHandler(Some(ctrl_handler), 1);
            ok
        }
    }
}

pub fn attach_or_alloc_console() -> bool {
    #[cfg(windows)]
    {
        win_console::attach_or_alloc()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

fn fmt_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{} B", bytes);
    }
    let kb = bytes as f64 / 1024.0;
    if kb < 1024.0 {
        return format!("{:.1} KB", kb);
    }
    let mb = kb / 1024.0;
    if mb < 1024.0 {
        return format!("{:.2} MB", mb);
    }
    format!("{:.2} GB", mb / 1024.0)
}

fn fmt_hms(secs: u64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

fn print_help(is_en: bool) {
    if is_en {
        println!("Commands:");
        println!("  s | status          Show channel, recording, queue & encoder status");
        println!("  r | record          Start / stop lossless MPEG-TS recording");
        println!("  a | auto            Toggle auto-record when channel goes live");
        println!("  c <channel>         Switch Picarto channel (saved to config.json)");
        println!("  k | check           Check channel live status now");
        println!("  g | gui             Switch back to GUI window (g! forces stop if recording)");
        println!("  h | help            Show this help");
        println!("  q | quit            Safely stop active recording and exit");
    } else {
        println!("可用命令:");
        println!("  s | status          查看频道、录制、压制队列与硬件编码状态");
        println!("  r | record          手动开始 / 停止无损 MPEG-TS 录制");
        println!("  a | auto            切换开播自动录制开关");
        println!("  c <频道名>          切换 Picarto 频道（自动保存到 config.json）");
        println!("  k | check           立即检测开播状态");
        println!("  g | gui             切回图形界面（录制中可用 g! 强制停止并切回）");
        println!("  h | help            显示帮助");
        println!("  q | quit            安全停止录制并退出");
    }
    let _ = io::stdout().flush();
}

async fn print_status(
    cfg_lock: &Arc<RwLock<AppConfig>>,
    status_lock: &Arc<RwLock<Option<PicartoStatus>>>,
    media: &Arc<MediaManager>,
    hw_lock: &Arc<RwLock<HardwareReport>>,
) {
    let (ch, auto_rec, is_en, edge_pref) = {
        let c = cfg_lock.read().await;
        (
            c.picarto_channel.clone(),
            c.auto_record_on_live,
            c.ui_lang.eq_ignore_ascii_case("en"),
            c.preferred_edge.clone(),
        )
    };
    let ps = status_lock.read().await.clone();
    let rec = media.recorder_state.read().await.clone();
    let comp = media.compression_state.read().await.clone();
    let q_len = media.list_compression_queue().await.len();
    let hw = hw_lock.read().await.clone();

    let live_line = match ps {
        Some(ref s) if s.online || s.streaming => {
            let edge = s.edge_origin.as_deref().unwrap_or("-");
            let sp = s
                .edge_speed_kbps
                .map(|v| format!(" {}KB/s", v))
                .unwrap_or_default();
            let br = s
                .video_bitrate_kbps
                .map(|v| format!(" | br={}KB/s", v))
                .unwrap_or_default();
            format!("ONLINE ({}{} | viewers={}{})", edge, sp, s.viewers, br)
        }
        Some(_) => "OFFLINE".to_string(),
        None => "UNKNOWN".to_string(),
    };

    if is_en {
        println!("[STATUS] Channel: {} (edge={})", ch, edge_pref);
        println!("  Live:       {}", live_line);
        println!("  AutoRecord: {}", if auto_rec { "ON" } else { "OFF" });
        if rec.is_recording {
            println!(
                "  Recording:  ACTIVE | {} | {} | {}/s | {}",
                rec.output_file.as_deref().unwrap_or("-"),
                fmt_bytes(rec.bytes_written),
                fmt_bytes(rec.bytes_per_sec),
                fmt_hms(rec.elapsed_secs)
            );
        } else {
            println!("  Recording:  IDLE");
        }
        let comp_str = comp
            .as_ref()
            .map(|c| format!("{} ({:.0}%)", c.status, c.progress_pct))
            .unwrap_or_else(|| "idle".to_string());
        println!("  Compress:   {} | queue={}", comp_str, q_len);
        println!(
            "  Encoder:    GPU={} | H264={} | HEVC={}",
            hw.detected_gpu_vendor, hw.recommended_h264, hw.recommended_hevc
        );
    } else {
        println!("[状态] 频道: {} (节点策略={})", ch, edge_pref);
        println!("  开播状态:   {}", live_line);
        println!("  开播自动录: {}", if auto_rec { "已开启" } else { "关闭" });
        if rec.is_recording {
            println!(
                "  当前录制:   录制中 | {} | {} | {}/s | {}",
                rec.output_file.as_deref().unwrap_or("-"),
                fmt_bytes(rec.bytes_written),
                fmt_bytes(rec.bytes_per_sec),
                fmt_hms(rec.elapsed_secs)
            );
        } else {
            println!("  当前录制:   待机中");
        }
        let comp_str = comp
            .as_ref()
            .map(|c| format!("{} ({:.0}%)", c.status, c.progress_pct))
            .unwrap_or_else(|| "idle".to_string());
        println!("  压制状态:   {} | 队列={}", comp_str, q_len);
        println!(
            "  硬件编码:   GPU={} | H264={} | HEVC={}",
            hw.detected_gpu_vendor, hw.recommended_h264, hw.recommended_hevc
        );
    }
    let _ = io::stdout().flush();
}

async fn check_and_maybe_record(
    http: &Client,
    cfg_lock: &Arc<RwLock<AppConfig>>,
    status_lock: &Arc<RwLock<Option<PicartoStatus>>>,
    media: &Arc<MediaManager>,
    force_print: bool,
    was_live: &mut Option<bool>,
    manual_stopped_ch: &Arc<RwLock<Option<String>>>,
) {
    let (ch, pref_edge, auto_rec, comp_cfg, is_en) = {
        let c = cfg_lock.read().await;
        (
            c.picarto_channel.clone(),
            c.preferred_edge.clone(),
            c.auto_record_on_live,
            c.compression.clone(),
            c.ui_lang.eq_ignore_ascii_case("en"),
        )
    };
    match fetch_picarto_status(http, &ch, &pref_edge).await {
        Ok(st) => {
            let live = st.online || st.streaming;
            let changed = *was_live != Some(live);
            if changed || force_print {
                let ts = crate::util::now_hms();
                if live {
                    let edge = st.edge_origin.as_deref().unwrap_or("-");
                    if is_en {
                        println!("[{}] LIVE: {} | viewers={} | edge={}", ts, st.channel, st.viewers, edge);
                    } else {
                        println!("[{}] 开播中: {} | 观众={} | 节点={}", ts, st.channel, st.viewers, edge);
                    }
                } else if is_en {
                    println!("[{}] OFFLINE: {}", ts, st.channel);
                } else {
                    println!("[{}] 未开播: {}", ts, st.channel);
                }
                let _ = io::stdout().flush();
            }
            if !live {
                let mut ms = manual_stopped_ch.write().await;
                if ms.as_deref().map(|x| x.eq_ignore_ascii_case(&ch)).unwrap_or(false) {
                    *ms = None;
                }
            }
            *was_live = Some(live);
            let hls = st.hls_url.clone();
            let mp4 = st.mp4_url.clone();
            *status_lock.write().await = Some(st);

            let is_rec = media.recorder_state.read().await.is_recording;
            let suppressed = manual_stopped_ch
                .read()
                .await
                .as_deref()
                .map(|x| x.eq_ignore_ascii_case(&ch))
                .unwrap_or(false);
            if live && auto_rec && !is_rec && !suppressed {
                if let Some(url) = hls.or(mp4) {
                    match media.start_recording(ch.clone(), url, comp_cfg).await {
                        Ok(fname) => {
                            println!(
                                "[{}] {}",
                                crate::util::now_hms(),
                                if is_en {
                                    format!("Auto-recording started: {}", fname)
                                } else {
                                    format!("已自动开始录制: {}", fname)
                                }
                            );
                        }
                        Err(e) => {
                            println!(
                                "[{}] {}",
                                crate::util::now_hms(),
                                if is_en {
                                    format!("Auto-record failed: {}", e)
                                } else {
                                    format!("自动录制启动失败: {}", e)
                                }
                            );
                        }
                    }
                    let _ = io::stdout().flush();
                }
            }
        }
        Err(e) => {
            if force_print {
                println!(
                    "[{}] {}",
                    crate::util::now_hms(),
                    if is_en {
                        format!("Check failed: {}", e)
                    } else {
                        format!("检测失败: {}", e)
                    }
                );
                let _ = io::stdout().flush();
            }
        }
    }
}

pub async fn run_cli_mode(
    cfg: AppConfig,
    base_dir: PathBuf,
    mut single_guard: Option<SingleInstanceGuard>,
) -> Result<()> {
    CTRL_C_STOP.store(false, Ordering::SeqCst);
    let is_en = cfg.ui_lang.eq_ignore_ascii_case("en");
    println!("============================================================");
    if is_en {
        println!(" TakedaLive v{} — Lightweight CLI Recorder (No WebView2)", APP_VERSION);
        println!(" Channel: {} | AutoRecord: {}", cfg.picarto_channel, if cfg.auto_record_on_live { "ON" } else { "OFF" });
    } else {
        println!(" TakedaLive v{} — 轻量纯录制 CLI 模式（零 WebView2 占用）", APP_VERSION);
        println!(" 当前频道: {} | 开播自动录: {}", cfg.picarto_channel, if cfg.auto_record_on_live { "已开启" } else { "关闭" });
    }
    println!("============================================================");
    print_help(is_en);

    let initial_proxy = proxy::detect_system_proxy();
    let dynamic_proxy = DynamicProxy::new(initial_proxy);
    let proxy_for_http = dynamic_proxy.clone();
    let http = Client::builder()
        .timeout(Duration::from_secs(20))
        .proxy(reqwest::Proxy::custom(move |_url| proxy_for_http.get()))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()?;

    let (event_tx, _) = broadcast::channel::<serde_json::Value>(256);
    let hw_lock = Arc::new(RwLock::new(HardwareReport::pending()));
    let media = Arc::new(MediaManager::new(
        hw_lock.clone(),
        cfg.recordings_dir.clone(),
        dynamic_proxy.clone(),
        event_tx.clone(),
    ));
    media.spawn_compress_worker();

    // Detect hardware synchronously in background thread
    {
        let hw = hw_lock.clone();
        tokio::spawn(async move {
            if let Ok(report) = tokio::task::spawn_blocking(detect_hardware).await {
                println!(
                    "[{}] HW ready: GPU={} | H264={} | HEVC={} | FFmpeg={}",
                    crate::util::now_hms(),
                    report.detected_gpu_vendor,
                    report.recommended_h264,
                    report.recommended_hevc,
                    report.ffmpeg_path.is_some()
                );
                let _ = io::stdout().flush();
                *hw.write().await = report;
            }
        });
    }

    // Periodically refresh system proxy
    {
        let dyn_p = dynamic_proxy.clone();
        tokio::spawn(async move {
            loop {
                sleep(Duration::from_secs(20)).await;
                let p = dyn_p.clone();
                let _ = tokio::task::spawn_blocking(move || p.refresh()).await;
            }
        });
    }

    // Print compression completion/errors
    {
        let mut rx = event_tx.subscribe();
        tokio::spawn(async move {
            while let Ok(ev) = rx.recv().await {
                if ev.get("type").and_then(|v| v.as_str()) == Some("compression_state") {
                    if let Some(d) = ev.get("data") {
                        let st = d.get("status").and_then(|v| v.as_str()).unwrap_or("");
                        if matches!(st, "done" | "error" | "cancelled") {
                            let file = d.get("output_file").or_else(|| d.get("input_file")).and_then(|v| v.as_str()).unwrap_or("-");
                            println!("[{}] COMPRESS {}: {}", crate::util::now_hms(), st.to_uppercase(), file);
                            let _ = io::stdout().flush();
                        }
                    }
                }
            }
        });
    }

    let cfg_lock = Arc::new(RwLock::new(cfg));
    let status_lock = Arc::new(RwLock::new(None::<PicartoStatus>));
    let manual_stopped_ch = Arc::new(RwLock::new(None::<String>));

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<Option<String>>();
    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        loop {
            let mut buf = String::new();
            match handle.read_line(&mut buf) {
                Ok(0) => {
                    let _ = cmd_tx.send(None);
                    break;
                }
                Ok(_) => {
                    let _ = cmd_tx.send(Some(buf));
                }
                Err(_) => {
                    let _ = cmd_tx.send(None);
                    break;
                }
            }
        }
    });

    let mut was_live: Option<bool> = None;
    check_and_maybe_record(
        &http,
        &cfg_lock,
        &status_lock,
        &media,
        true,
        &mut was_live,
        &manual_stopped_ch,
    )
    .await;

    let mut poll_tick = tokio::time::interval(Duration::from_secs(12));
    poll_tick.tick().await; // consume immediate tick
    let mut ctrl_tick = tokio::time::interval(Duration::from_millis(250));
    let mut switch_to_gui = false;

    loop {
        tokio::select! {
            _ = poll_tick.tick() => {
                check_and_maybe_record(
                    &http,
                    &cfg_lock,
                    &status_lock,
                    &media,
                    false,
                    &mut was_live,
                    &manual_stopped_ch,
                ).await;
            }
            _ = ctrl_tick.tick() => {
                if CTRL_C_STOP.load(Ordering::SeqCst) {
                    break;
                }
            }
            maybe_line = cmd_rx.recv() => {
                let Some(Some(raw)) = maybe_line else {
                    break;
                };
                let Some(cmd) = parse_cli_command(&raw) else {
                    continue;
                };
                let is_en = cfg_lock.read().await.ui_lang.eq_ignore_ascii_case("en");
                match cmd {
                    CliCommand::Help => print_help(is_en),
                    CliCommand::Status => print_status(&cfg_lock, &status_lock, &media, &hw_lock).await,
                    CliCommand::CheckNow => {
                        check_and_maybe_record(
                            &http,
                            &cfg_lock,
                            &status_lock,
                            &media,
                            true,
                            &mut was_live,
                            &manual_stopped_ch,
                        ).await;
                    }
                    CliCommand::ToggleAutoRecord => {
                        let next = {
                            let mut c = cfg_lock.write().await;
                            c.auto_record_on_live = !c.auto_record_on_live;
                            let val = c.auto_record_on_live;
                            let _ = c.save_to_dir(&base_dir);
                            val
                        };
                        println!(
                            "{}",
                            if is_en {
                                format!("Auto-record is now {}", if next { "ON" } else { "OFF" })
                            } else {
                                format!("开播自动录制已{}", if next { "开启" } else { "关闭" })
                            }
                        );
                    }
                    CliCommand::SwitchChannel(new_ch) => {
                        let clean = new_ch.trim().to_string();
                        {
                            let mut c = cfg_lock.write().await;
                            c.picarto_channel = clean.clone();
                            let _ = c.save_to_dir(&base_dir);
                        }
                        *manual_stopped_ch.write().await = None;
                        was_live = None;
                        println!(
                            "{}",
                            if is_en {
                                format!("Switched channel to: {}", clean)
                            } else {
                                format!("已切换频道为: {}", clean)
                            }
                        );
                        check_and_maybe_record(
                            &http,
                            &cfg_lock,
                            &status_lock,
                            &media,
                            true,
                            &mut was_live,
                            &manual_stopped_ch,
                        ).await;
                    }
                    CliCommand::ToggleRecord => {
                        let is_rec = media.recorder_state.read().await.is_recording;
                        if is_rec {
                            let ch = cfg_lock.read().await.picarto_channel.clone();
                            *manual_stopped_ch.write().await = Some(ch);
                            match media.stop_recording().await {
                                Ok(()) => println!("{}", if is_en { "Recording stopped." } else { "已停止录制，后台封装/压制将自动处理。" }),
                                Err(e) => println!("ERR: {}", e),
                            }
                        } else {
                            let (ch, pref_edge, comp_cfg) = {
                                let c = cfg_lock.read().await;
                                (c.picarto_channel.clone(), c.preferred_edge.clone(), c.compression.clone())
                            };
                            *manual_stopped_ch.write().await = None;
                            match fetch_picarto_status(&http, &ch, &pref_edge).await {
                                Ok(st) if st.online || st.streaming => {
                                    let url = st.hls_url.clone().or_else(|| st.mp4_url.clone());
                                    *status_lock.write().await = Some(st);
                                    if let Some(u) = url {
                                        match media.start_recording(ch, u, comp_cfg).await {
                                            Ok(fname) => println!(
                                                "{}",
                                                if is_en {
                                                    format!("Recording started: {}", fname)
                                                } else {
                                                    format!("开始录制: {}", fname)
                                                }
                                            ),
                                            Err(e) => println!("ERR: {}", e),
                                        }
                                    } else {
                                        println!("{}", if is_en { "No playable stream URL." } else { "未获取到可用流地址。" });
                                    }
                                }
                                Ok(_) => println!("{}", if is_en { "Channel is currently offline." } else { "主播当前未开播。" }),
                                Err(e) => println!("ERR: {}", e),
                            }
                        }
                    }
                    CliCommand::SwitchGui { force } => {
                        let is_rec = media.recorder_state.read().await.is_recording;
                        if is_rec && !force {
                            println!(
                                "{}",
                                if is_en {
                                    "Recording is active! Stop with 'r' first, or run 'gui!' to stop and switch."
                                } else {
                                    "当前正在录制中！请先按 r 停止录制，或输入 g! 停止并切回图形界面。"
                                }
                            );
                        } else {
                            switch_to_gui = true;
                            break;
                        }
                    }
                    CliCommand::Quit => break,
                    CliCommand::Unknown(u) => {
                        println!(
                            "{}",
                            if is_en {
                                format!("Unknown command '{}'. Type 'help' for commands.", u)
                            } else {
                                format!("未知命令 '{}'，输入 help 查看可用命令。", u)
                            }
                        );
                    }
                }
                let _ = io::stdout().flush();
            }
        }
    }

    if media.recorder_state.read().await.is_recording {
        let _ = media.stop_recording().await;
    }
    media.clear_compression_queue().await;
    let _ = media.cancel_compression(None).await;

    if switch_to_gui {
        drop(single_guard.take());
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe)
                .arg("--wait-mutex")
                .spawn();
        }
        println!("{}", if cfg_lock.read().await.ui_lang.eq_ignore_ascii_case("en") { "Switching to GUI..." } else { "正在切回图形界面..." });
    } else {
        println!("{}", if cfg_lock.read().await.ui_lang.eq_ignore_ascii_case("en") { "TakedaLive CLI exited." } else { "TakedaLive CLI 已安全退出。" });
    }
    let _ = io::stdout().flush();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_command_covers_all_shortcuts() {
        assert_eq!(parse_cli_command(""), None);
        assert_eq!(parse_cli_command("   "), None);
        assert_eq!(parse_cli_command("s"), Some(CliCommand::Status));
        assert_eq!(parse_cli_command("STATUS"), Some(CliCommand::Status));
        assert_eq!(parse_cli_command("r"), Some(CliCommand::ToggleRecord));
        assert_eq!(parse_cli_command("record"), Some(CliCommand::ToggleRecord));
        assert_eq!(parse_cli_command("a"), Some(CliCommand::ToggleAutoRecord));
        assert_eq!(
            parse_cli_command("c TakedaHiromitu01"),
            Some(CliCommand::SwitchChannel("TakedaHiromitu01".to_string()))
        );
        assert_eq!(parse_cli_command("k"), Some(CliCommand::CheckNow));
        assert_eq!(parse_cli_command("g"), Some(CliCommand::SwitchGui { force: false }));
        assert_eq!(parse_cli_command("gui!"), Some(CliCommand::SwitchGui { force: true }));
        assert_eq!(parse_cli_command("?"), Some(CliCommand::Help));
        assert_eq!(parse_cli_command("quit"), Some(CliCommand::Quit));
        assert!(matches!(parse_cli_command("c"), Some(CliCommand::Unknown(_))));
        assert!(matches!(parse_cli_command("foobar"), Some(CliCommand::Unknown(_))));
    }
}
