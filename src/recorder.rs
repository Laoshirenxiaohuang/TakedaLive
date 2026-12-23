use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, Mutex, Notify, RwLock};
use tokio::time::{sleep, Duration};

use crate::config::{CompressionSettings, EncodeBackendMode, VideoCodec};
use crate::hardware::{detect_input_audio_is_aac, select_encoder, HardwareReport};
use crate::util::{next_id, now_filename_ts, now_ymd_hms, system_time_to_local_ymd_hms};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecorderState {
    pub is_recording: bool,
    pub channel: Option<String>,
    pub output_file: Option<String>,
    pub started_at: Option<String>,
    pub elapsed_secs: u64,
    pub bytes_written: u64,
    pub bytes_per_sec: u64,
    pub last_error: Option<String>,
}

impl Default for RecorderState {
    fn default() -> Self {
        Self {
            is_recording: false,
            channel: None,
            output_file: None,
            started_at: None,
            elapsed_secs: 0,
            bytes_written: 0,
            bytes_per_sec: 0,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionTaskState {
    pub job_id: String,
    pub status: String, // "idle" | "running" | "done" | "error" | "cancelled"
    pub input_file: String,
    pub output_file: String,
    pub encoder_name: String,
    pub encoder_label: String,
    pub is_hardware: bool,
    pub progress_pct: f64,
    pub fps: f64,
    pub speed: String,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedCompressionJob {
    pub job_id: String,
    pub file_name: String,
    pub input_bytes: u64,
    pub codec: VideoCodec,
    pub backend: EncodeBackendMode,
}

struct PendingCompressItem {
    job_id: String,
    input_path: PathBuf,
    file_name: String,
    input_bytes: u64,
    settings: CompressionSettings,
}

struct ActiveCompressProc {
    job_id: String,
    input_path: PathBuf,
    child_id: Option<u32>,
    cancelled: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingFileInfo {
    pub file_name: String,
    pub size_bytes: u64,
    pub modified: String,
    pub extension: String,
    pub is_raw: bool,
}

struct ActiveRecorderProc {
    stdin: Option<tokio::process::ChildStdin>,
    child_id: Option<u32>,
    stop_flag: Arc<std::sync::atomic::AtomicBool>,
}

pub struct MediaManager {
    pub hardware: HardwareReport,
    pub recordings_dir: PathBuf,
    pub proxy_url: Option<String>,
    pub recorder_state: Arc<RwLock<RecorderState>>,
    pub compression_state: Arc<RwLock<Option<CompressionTaskState>>>,
    active_proc: Arc<Mutex<Option<ActiveRecorderProc>>>,
    compress_queue: Arc<Mutex<VecDeque<PendingCompressItem>>>,
    active_compress: Arc<Mutex<Option<ActiveCompressProc>>>,
    compress_notify: Arc<Notify>,
    event_tx: broadcast::Sender<serde_json::Value>,
}

impl MediaManager {
    pub fn new(
        hardware: HardwareReport,
        recordings_dir: PathBuf,
        proxy_url: Option<String>,
        event_tx: broadcast::Sender<serde_json::Value>,
    ) -> Self {
        Self {
            hardware,
            recordings_dir,
            proxy_url,
            recorder_state: Arc::new(RwLock::new(RecorderState::default())),
            compression_state: Arc::new(RwLock::new(None)),
            active_proc: Arc::new(Mutex::new(None)),
            compress_queue: Arc::new(Mutex::new(VecDeque::new())),
            active_compress: Arc::new(Mutex::new(None)),
            compress_notify: Arc::new(Notify::new()),
            event_tx,
        }
    }

    pub fn spawn_compress_worker(self: &Arc<Self>) {
        let mgr = self.clone();
        tokio::spawn(async move {
            loop {
                let next_item = {
                    let mut q = mgr.compress_queue.lock().await;
                    q.pop_front()
                };
                match next_item {
                    Some(item) => {
                        mgr.broadcast_compression_queue().await;
                        if let Err(e) = mgr
                            .compress_file(item.job_id, item.input_path, item.settings)
                            .await
                        {
                            log_error!("Compression worker error: {}", e);
                        }
                    }
                    None => {
                        mgr.compress_notify.notified().await;
                    }
                }
            }
        });
    }

    pub async fn list_compression_queue(&self) -> Vec<QueuedCompressionJob> {
        self.compress_queue
            .lock()
            .await
            .iter()
            .map(|item| QueuedCompressionJob {
                job_id: item.job_id.clone(),
                file_name: item.file_name.clone(),
                input_bytes: item.input_bytes,
                codec: item.settings.codec.clone(),
                backend: item.settings.backend.clone(),
            })
            .collect()
    }

    pub async fn enqueue_compression(
        &self,
        input_path: PathBuf,
        settings: CompressionSettings,
    ) -> Result<QueuedCompressionJob> {
        if !input_path.is_file() {
            return Err(anyhow!("输入文件不存在: {}", input_path.display()));
        }
        let file_name = input_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let input_bytes = std::fs::metadata(&input_path)?.len();

        // Prevent duplicate enqueue if already running or queued
        if let Some(ref active) = *self.active_compress.lock().await {
            if active.input_path == input_path {
                return Err(anyhow!("COMPRESS_ALREADY_QUEUED"));
            }
        }
        let job_id = next_id();
        {
            let mut q = self.compress_queue.lock().await;
            if q.iter().any(|x| x.input_path == input_path) {
                return Err(anyhow!("COMPRESS_ALREADY_QUEUED"));
            }
            q.push_back(PendingCompressItem {
                job_id: job_id.clone(),
                input_path,
                file_name: file_name.clone(),
                input_bytes,
                settings: settings.clone(),
            });
        }
        self.broadcast_compression_queue().await;
        self.compress_notify.notify_one();

        Ok(QueuedCompressionJob {
            job_id,
            file_name,
            input_bytes,
            codec: settings.codec,
            backend: settings.backend,
        })
    }

    pub async fn cancel_compression(&self, job_id: Option<&str>) -> Result<String> {
        // 1) If a specific queued job ID is requested, remove from waiting queue first
        if let Some(target_id) = job_id {
            let removed = {
                let mut q = self.compress_queue.lock().await;
                if let Some(pos) = q.iter().position(|x| x.job_id == target_id) {
                    q.remove(pos);
                    true
                } else {
                    false
                }
            };
            if removed {
                self.broadcast_compression_queue().await;
                return Ok("removed_queued".to_string());
            }
        }

        // 2) Cancel the currently running FFmpeg compression job
        let pid_to_kill = {
            let active = self.active_compress.lock().await;
            if let Some(ref proc_info) = *active {
                if job_id.is_none() || job_id == Some(proc_info.job_id.as_str()) {
                    proc_info.cancelled.store(true, Ordering::Relaxed);
                    proc_info.child_id
                } else {
                    return Err(anyhow!("NO_ACTIVE_COMPRESSION"));
                }
            } else {
                return Err(anyhow!("NO_ACTIVE_COMPRESSION"));
            }
        };

        if let Some(pid) = pid_to_kill {
            log_info!("Cancelling active FFmpeg compression PID {}", pid);
            let _ = crate::util::hidden_cmd("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .status();
        }
        Ok("cancelled_active".to_string())
    }

    pub async fn clear_compression_queue(&self) -> usize {
        let count = {
            let mut q = self.compress_queue.lock().await;
            let n = q.len();
            q.clear();
            n
        };
        if count > 0 {
            self.broadcast_compression_queue().await;
        }
        count
    }

    pub async fn start_recording(
        self: &Arc<Self>,
        channel: String,
        stream_url: String,
        compression_settings: CompressionSettings,
    ) -> Result<String> {
        let ffmpeg = self
            .hardware
            .ffmpeg_path
            .clone()
            .ok_or_else(|| anyhow!("未找到 ffmpeg.exe，无法录制直播"))?;

        {
            let st = self.recorder_state.read().await;
            if st.is_recording {
                return Err(anyhow!("当前已有录制任务正在运行"));
            }
        }

        let _ = std::fs::create_dir_all(&self.recordings_dir);
        let ts = now_filename_ts();
        let safe_ch: String = channel
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let file_name = format!("{}_{}_raw.ts", safe_ch, ts);
        let output_path = self.recordings_dir.join(&file_name);

        log_info!("Starting recording {} -> {}", stream_url, output_path.display());

        let mut cmd = Command::new(&ffmpeg);
        if let Some(ref p) = self.proxy_url {
            cmd.env("http_proxy", p).env("https_proxy", p);
        }
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "warning",
            "-reconnect",
            "1",
            "-reconnect_streamed",
            "1",
            "-reconnect_delay_max",
            "5",
            "-headers",
            "Referer: https://picarto.tv/\r\nUser-Agent: Mozilla/5.0\r\n",
            "-i",
            &stream_url,
            "-c",
            "copy",
            "-f",
            "mpegts",
            "-y",
        ])
        .arg(&output_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().context("启动 FFmpeg 录制进程失败")?;
        let stdin = child.stdin.take();
        let stderr = child.stderr.take();
        let child_id = child.id();
        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));

        {
            let mut active = self.active_proc.lock().await;
            *active = Some(ActiveRecorderProc {
                stdin,
                child_id,
                stop_flag: stop_flag.clone(),
            });
        }

        let started_str = now_ymd_hms();
        {
            let mut st = self.recorder_state.write().await;
            *st = RecorderState {
                is_recording: true,
                channel: Some(channel.clone()),
                output_file: Some(file_name.clone()),
                started_at: Some(started_str),
                elapsed_secs: 0,
                bytes_written: 0,
                bytes_per_sec: 0,
                last_error: None,
            };
        }
        self.broadcast_recorder().await;

        let mgr = self.clone();
        let out_clone = output_path.clone();
        let fname_clone = file_name.clone();
        tokio::spawn(async move {
            let start_instant = std::time::Instant::now();

            // Drain stderr in background to collect any error lines
            let stderr_buf = Arc::new(Mutex::new(String::new()));
            if let Some(err) = stderr {
                let buf = stderr_buf.clone();
                tokio::spawn(async move {
                    let mut reader = BufReader::new(err).lines();
                    while let Ok(Some(line)) = reader.next_line().await {
                        let mut b = buf.lock().await;
                        if b.len() < 4096 {
                            b.push_str(&line);
                            b.push('\n');
                        }
                    }
                });
            }

            // Monitor loop until child exits
            let mut prev_size: u64 = 0;
            let exit_status = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Ok(status),
                    Ok(None) => {
                        let size = std::fs::metadata(&out_clone).map(|m| m.len()).unwrap_or(0);
                        let bps = size.saturating_sub(prev_size);
                        prev_size = size;
                        {
                            let mut st = mgr.recorder_state.write().await;
                            st.elapsed_secs = start_instant.elapsed().as_secs();
                            st.bytes_written = size;
                            st.bytes_per_sec = bps;
                        }
                        mgr.broadcast_recorder().await;
                        sleep(Duration::from_secs(1)).await;
                    }
                    Err(e) => break Err(e),
                }
            };

            let final_size = std::fs::metadata(&out_clone).map(|m| m.len()).unwrap_or(0);
            let manual_stop = stop_flag.load(std::sync::atomic::Ordering::Relaxed);
            let err_text = stderr_buf.lock().await.trim().to_string();

            {
                let mut active = mgr.active_proc.lock().await;
                *active = None;
            }
            {
                let mut st = mgr.recorder_state.write().await;
                st.is_recording = false;
                st.elapsed_secs = start_instant.elapsed().as_secs();
                st.bytes_written = final_size;
                st.bytes_per_sec = 0;
                if !manual_stop {
                    if let Ok(s) = &exit_status {
                        if !s.success() && final_size == 0 {
                            st.last_error = Some(if err_text.is_empty() {
                                format!("录制提前退出: {}", s)
                            } else {
                                err_text.clone()
                            });
                        }
                    }
                }
            }
            mgr.broadcast_recorder().await;

            log_info!(
                "Recording finished: {} ({} bytes, manual_stop={})",
                fname_clone, final_size, manual_stop
            );

            // Auto-compress to high-quality MP4 after recording finishes (via serial queue)
            if compression_settings.auto_compress && final_size > 16 * 1024 {
                if let Err(e) = mgr
                    .enqueue_compression(out_clone.clone(), compression_settings)
                    .await
                {
                    log_error!("Auto compression enqueue failed: {}", e);
                }
            }
        });

        Ok(file_name)
    }

    pub async fn stop_recording(&self) -> Result<()> {
        let mut active = self.active_proc.lock().await;
        let Some(mut proc_info) = active.take() else {
            return Err(anyhow!("当前没有正在运行的录制任务"));
        };
        proc_info
            .stop_flag
            .store(true, std::sync::atomic::Ordering::Relaxed);

        // Send graceful 'q' to ffmpeg stdin so it flushes MPEG-TS cleanly
        if let Some(mut stdin) = proc_info.stdin.take() {
            let _ = stdin.write_all(b"q\n").await;
            let _ = stdin.flush().await;
        }

        // Wait up to 4 seconds for graceful exit, then force terminate by PID if needed
        let pid = proc_info.child_id;
        drop(active);
        for _ in 0..8 {
            if !self.recorder_state.read().await.is_recording {
                return Ok(());
            }
            sleep(Duration::from_millis(500)).await;
        }
        if let Some(pid) = pid {
            log_warn!("FFmpeg did not exit on 'q', force terminating PID {}", pid);
            let _ = crate::util::hidden_cmd("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .status();
        }
        Ok(())
    }

    pub async fn compress_file(
        self: &Arc<Self>,
        job_id: String,
        input_path: PathBuf,
        settings: CompressionSettings,
    ) -> Result<CompressionTaskState> {
        let ffmpeg = self
            .hardware
            .ffmpeg_path
            .clone()
            .ok_or_else(|| anyhow!("未找到 ffmpeg.exe，无法压缩视频"))?;

        if !input_path.is_file() {
            return Err(anyhow!("输入文件不存在: {}", input_path.display()));
        }

        let input_bytes = std::fs::metadata(&input_path)?.len();
        let selected = select_encoder(&self.hardware, &settings)?;

        let result = self
            .run_ffmpeg_compress(&job_id, &ffmpeg, &input_path, input_bytes, &selected, &settings)
            .await;

        // If cancelled by user, never fall back to CPU
        match result {
            Ok(state) => Ok(state),
            Err(err) if err.to_string() == "CANCELLED" => Ok(self
                .compression_state
                .read()
                .await
                .clone()
                .unwrap_or_else(|| CompressionTaskState {
                    job_id,
                    status: "cancelled".into(),
                    input_file: input_path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    output_file: String::new(),
                    encoder_name: selected.encoder_name,
                    encoder_label: selected.label,
                    is_hardware: selected.is_hardware,
                    progress_pct: 0.0,
                    fps: 0.0,
                    speed: "0.0x".into(),
                    input_bytes,
                    output_bytes: 0,
                    message: "CANCELLED".into(),
                })),
            Err(gpu_err) if selected.is_hardware && settings.backend == EncodeBackendMode::Auto => {
                log_warn!("GPU 编码失败 ({}), 自动降级为 CPU 高画质编码...", gpu_err);
                let mut cpu_settings = settings.clone();
                cpu_settings.backend = EncodeBackendMode::Cpu;
                let cpu_enc = select_encoder(&self.hardware, &cpu_settings)?;
                self.run_ffmpeg_compress(
                    &job_id,
                    &ffmpeg,
                    &input_path,
                    input_bytes,
                    &cpu_enc,
                    &cpu_settings,
                )
                .await
            }
            Err(e) => Err(e),
        }
    }

    async fn run_ffmpeg_compress(
        self: &Arc<Self>,
        job_id: &str,
        ffmpeg: &str,
        input_path: &Path,
        input_bytes: u64,
        selected: &crate::hardware::SelectedEncoder,
        settings: &CompressionSettings,
    ) -> Result<CompressionTaskState> {
        let stem = input_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("recording")
            .trim_end_matches("_raw");
        let suffix = if selected.is_hardware { "gpu" } else { "cpu" };
        let out_name = format!("{}_{}_{}.mp4", stem, suffix, selected.encoder_name);
        let output_path = self.recordings_dir.join(&out_name);

        let audio_is_aac = detect_input_audio_is_aac(ffmpeg, input_path).unwrap_or(false);
        let duration_us = probe_duration_us(ffmpeg, input_path).unwrap_or(0);

        let initial_state = CompressionTaskState {
            job_id: job_id.to_string(),
            status: "running".into(),
            input_file: input_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default(),
            output_file: out_name.clone(),
            encoder_name: selected.encoder_name.clone(),
            encoder_label: selected.label.clone(),
            is_hardware: selected.is_hardware,
            progress_pct: 0.0,
            fps: 0.0,
            speed: "0.0x".into(),
            input_bytes,
            output_bytes: 0,
            message: format!(
                "正在使用 {} 压缩（音频: {}）...",
                selected.label,
                if audio_is_aac { "无损直通 AAC" } else { "AAC 256kbps" }
            ),
        };
        {
            let mut cs = self.compression_state.write().await;
            *cs = Some(initial_state.clone());
        }
        self.broadcast_compression().await;

        let mut args: Vec<String> = vec![
            "-hide_banner".into(),
            "-loglevel".into(),
            "warning".into(),
            "-i".into(),
            input_path.to_string_lossy().to_string(),
        ];
        args.extend(selected.video_args.clone());

        if audio_is_aac {
            args.extend(["-c:a".into(), "copy".into()]);
        } else {
            args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "256k".into()]);
        }

        args.extend([
            "-movflags".into(),
            "+faststart".into(),
            "-progress".into(),
            "pipe:1".into(),
            "-nostats".into(),
            "-y".into(),
            output_path.to_string_lossy().to_string(),
        ]);

        log_info!("Running FFmpeg compress: {} {}", ffmpeg, args.join(" "));

        let mut cmd = Command::new(ffmpeg);
        cmd.args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().context("启动 FFmpeg 压缩进程失败")?;
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut active = self.active_compress.lock().await;
            *active = Some(ActiveCompressProc {
                job_id: job_id.to_string(),
                input_path: input_path.to_path_buf(),
                child_id: child.id(),
                cancelled: cancelled.clone(),
            });
        }
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();

        let err_buf = Arc::new(Mutex::new(String::new()));
        let err_buf_clone = err_buf.clone();
        tokio::spawn(async move {
            let mut r = BufReader::new(stderr).lines();
            while let Ok(Some(l)) = r.next_line().await {
                let mut b = err_buf_clone.lock().await;
                if b.len() < 4096 {
                    b.push_str(&l);
                    b.push('\n');
                }
            }
        });

        let mut reader = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            if let Some((k, v)) = line.split_once('=') {
                let mut cs = self.compression_state.write().await;
                if let Some(st) = cs.as_mut() {
                    match k.trim() {
                        "fps" => {
                            if let Ok(f) = v.trim().parse::<f64>() {
                                st.fps = f;
                            }
                        }
                        "speed" => {
                            st.speed = v.trim().to_string();
                        }
                        "total_size" => {
                            if let Ok(sz) = v.trim().parse::<u64>() {
                                st.output_bytes = sz;
                            }
                        }
                        "out_time_us" => {
                            if let Ok(us) = v.trim().parse::<u64>() {
                                if duration_us > 0 {
                                    st.progress_pct = ((us as f64 / duration_us as f64) * 100.0).clamp(0.0, 99.9);
                                }
                            }
                        }
                        "progress" => {
                            drop(cs);
                            self.broadcast_compression().await;
                        }
                        _ => {}
                    }
                }
            }
        }

        let status = child.wait().await?;
        {
            let mut active = self.active_compress.lock().await;
            *active = None;
        }
        if cancelled.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&output_path);
            {
                let mut cs = self.compression_state.write().await;
                if let Some(st) = cs.as_mut() {
                    st.status = "cancelled".into();
                    st.message = "CANCELLED".into();
                }
            }
            self.broadcast_compression().await;
            return Err(anyhow!("CANCELLED"));
        }
        if !status.success() {
            let err_msg = err_buf.lock().await.trim().to_string();
            let detail = if err_msg.is_empty() {
                format!("FFmpeg 退出码: {}", status)
            } else {
                err_msg
            };
            {
                let mut cs = self.compression_state.write().await;
                if let Some(st) = cs.as_mut() {
                    st.status = "error".into();
                    st.message = format!("压缩失败: {}", detail);
                }
            }
            self.broadcast_compression().await;
            return Err(anyhow!(detail));
        }

        let out_bytes = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
        if out_bytes == 0 {
            return Err(anyhow!("压缩输出文件大小为 0"));
        }

        if settings.delete_raw_after_compress && input_path != output_path {
            let _ = std::fs::remove_file(input_path);
        }

        let ratio = if input_bytes > 0 {
            (out_bytes as f64 / input_bytes as f64) * 100.0
        } else {
            100.0
        };

        let final_state = {
            let mut cs = self.compression_state.write().await;
            if let Some(st) = cs.as_mut() {
                st.status = "done".into();
                st.progress_pct = 100.0;
                st.output_bytes = out_bytes;
                st.message = format!(
                    "压缩完成！{} -> {}（体积为原文件 {:.1}%，编码器: {}）",
                    human_bytes(input_bytes),
                    human_bytes(out_bytes),
                    ratio,
                    selected.encoder_name
                );
            }
            cs.clone().unwrap()
        };
        self.broadcast_compression().await;
        Ok(final_state)
    }

    pub fn list_recordings(&self) -> Vec<RecordingFileInfo> {
        let mut items = Vec::new();
        let Ok(rd) = std::fs::read_dir(&self.recordings_dir) else {
            return items;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if !matches!(ext.as_str(), "mp4" | "ts" | "mkv" | "flv") {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let modified = meta
                .modified()
                .ok()
                .map(system_time_to_local_ymd_hms)
                .unwrap_or_default();
            let file_name = entry.file_name().to_string_lossy().to_string();
            let is_raw = ext == "ts" || file_name.contains("_raw.");
            items.push(RecordingFileInfo {
                file_name,
                size_bytes: meta.len(),
                modified,
                extension: ext,
                is_raw,
            });
        }
        items.sort_by(|a, b| b.modified.cmp(&a.modified));
        items
    }

    async fn broadcast_recorder(&self) {
        let st = self.recorder_state.read().await.clone();
        let _ = self.event_tx.send(serde_json::json!({
            "type": "recorder_state",
            "data": st
        }));
    }

    async fn broadcast_compression(&self) {
        let st = self.compression_state.read().await.clone();
        let _ = self.event_tx.send(serde_json::json!({
            "type": "compression_state",
            "data": st
        }));
    }

    async fn broadcast_compression_queue(&self) {
        let q = self.list_compression_queue().await;
        let _ = self.event_tx.send(serde_json::json!({
            "type": "compression_queue",
            "data": q
        }));
    }
}

fn probe_duration_us(ffmpeg: &str, input: &Path) -> Option<u64> {
    let out = crate::util::hidden_cmd(ffmpeg)
        .args(["-hide_banner", "-i"])
        .arg(input)
        .output()
        .ok()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let pos = stderr.find("Duration:")?;
    let rest = stderr[pos + "Duration:".len()..].trim_start();
    let token = rest.split(',').next()?.trim();
    let mut parts = token.split(':');
    let h: u64 = parts.next()?.parse().ok()?;
    let m: u64 = parts.next()?.parse().ok()?;
    let sec_part = parts.next()?;
    let (s_str, cs_str) = sec_part.split_once('.')?;
    let s: u64 = s_str.parse().ok()?;
    let frac_us: u64 = match cs_str.len() {
        1 => cs_str.parse::<u64>().ok()? * 100_000,
        2 => cs_str.parse::<u64>().ok()? * 10_000,
        3 => cs_str.parse::<u64>().ok()? * 1_000,
        _ => cs_str[..6.min(cs_str.len())].parse::<u64>().ok()?,
    };
    Some(((h * 3600 + m * 60 + s) * 1_000_000) + frac_us)
}

fn human_bytes(b: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let bf = b as f64;
    if bf >= GB {
        format!("{:.2} GB", bf / GB)
    } else if bf >= MB {
        format!("{:.2} MB", bf / MB)
    } else if bf >= KB {
        format!("{:.1} KB", bf / KB)
    } else {
        format!("{} B", b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::HardwareReport;

    #[test]
    fn compress_queue_enqueue_dedup_and_cancel() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let dir = std::env::temp_dir().join(format!("takedalive_q_test_{}", next_id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let sample = dir.join("sample_raw.ts");
            std::fs::write(&sample, b"0123456789").unwrap();

            let hw = HardwareReport {
                ffmpeg_path: None,
                ffprobe_path: None,
                ffmpeg_version: None,
                gpus: vec![],
                has_discrete_gpu: false,
                detected_gpu_vendor: "CPU".into(),
                encoders: crate::hardware::EncoderAvailability {
                    h264_nvenc: false,
                    hevc_nvenc: false,
                    h264_amf: false,
                    hevc_amf: false,
                    h264_qsv: false,
                    hevc_qsv: false,
                    libx264: true,
                    libx265: true,
                },
                recommended_h264: "libx264".into(),
                recommended_hevc: "libx265".into(),
            };
            let (tx, _) = broadcast::channel(32);
            let mgr = MediaManager::new(hw, dir.clone(), None, tx);

            let job = mgr
                .enqueue_compression(sample.clone(), CompressionSettings::default())
                .await
                .unwrap();
            assert_eq!(job.file_name, "sample_raw.ts");
            assert_eq!(job.input_bytes, 10);

            // Duplicate enqueue must fail
            let dup = mgr
                .enqueue_compression(sample.clone(), CompressionSettings::default())
                .await;
            assert!(dup.is_err());

            let list = mgr.list_compression_queue().await;
            assert_eq!(list.len(), 1);

            let res = mgr.cancel_compression(Some(&job.job_id)).await.unwrap();
            assert_eq!(res, "removed_queued");
            assert!(mgr.list_compression_queue().await.is_empty());

            let _ = std::fs::remove_dir_all(&dir);
        });
    }
}
