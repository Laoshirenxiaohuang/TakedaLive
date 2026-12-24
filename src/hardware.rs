use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::config::{CompressionSettings, EncodeBackendMode, VideoCodec};
use crate::util::hidden_cmd;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuAdapter {
    pub name: String,
    pub vendor: String,
    pub is_discrete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderAvailability {
    pub h264_nvenc: bool,
    pub hevc_nvenc: bool,
    pub h264_amf: bool,
    pub hevc_amf: bool,
    pub h264_qsv: bool,
    pub hevc_qsv: bool,
    pub libx264: bool,
    pub libx265: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareReport {
    pub ffmpeg_path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub gpus: Vec<GpuAdapter>,
    pub has_discrete_gpu: bool,
    pub detected_gpu_vendor: String,
    pub encoders: EncoderAvailability,
    pub recommended_h264: String,
    pub recommended_hevc: String,
}

impl HardwareReport {
    pub fn pending() -> Self {
        Self {
            ffmpeg_path: None,
            ffprobe_path: None,
            ffmpeg_version: None,
            gpus: Vec::new(),
            has_discrete_gpu: false,
            detected_gpu_vendor: "Detecting...".to_string(),
            encoders: EncoderAvailability {
                h264_nvenc: false,
                hevc_nvenc: false,
                h264_amf: false,
                hevc_amf: false,
                h264_qsv: false,
                hevc_qsv: false,
                libx264: false,
                libx265: false,
            },
            recommended_h264: "detecting".to_string(),
            recommended_hevc: "detecting".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedEncoder {
    pub encoder_name: String,
    pub is_hardware: bool,
    pub label: String,
    pub video_args: Vec<String>,
}

/// Detect FFmpeg, GPUs, and perform real 1-frame smoke tests on candidate hardware encoders.
pub fn detect_hardware() -> HardwareReport {
    let gpus = detect_windows_gpus();
    let has_discrete_gpu = gpus.iter().any(|g| g.is_discrete);
    let detected_gpu_vendor = gpus
        .iter()
        .find(|g| g.is_discrete)
        .or_else(|| gpus.first())
        .map(|g| g.vendor.clone())
        .unwrap_or_else(|| "CPU".to_string());

    let ffmpeg_path = find_best_ffmpeg();
    let ffprobe_path = ffmpeg_path.as_ref().and_then(|ff| find_ffprobe(ff));

    let ffmpeg_version = ffmpeg_path.as_ref().and_then(|ff| {
        hidden_cmd(ff)
            .args(["-hide_banner", "-version"])
            .output()
            .ok()
            .and_then(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .map(|s| s.trim().to_string())
            })
    });

    let mut encoders = EncoderAvailability {
        h264_nvenc: false,
        hevc_nvenc: false,
        h264_amf: false,
        hevc_amf: false,
        h264_qsv: false,
        hevc_qsv: false,
        libx264: false,
        libx265: false,
    };

    if let Some(ref ff) = ffmpeg_path {
        let listed = list_ffmpeg_encoders(ff);
        log_info!("FFmpeg selected: {}", ff.display());

        // Only smoke-test hardware encoders that are actually compiled into this ffmpeg binary
        if listed.contains("h264_nvenc") {
            encoders.h264_nvenc = probe_encoder(ff, "h264_nvenc");
        }
        if listed.contains("hevc_nvenc") {
            encoders.hevc_nvenc = probe_encoder(ff, "hevc_nvenc");
        }
        if listed.contains("h264_amf") {
            encoders.h264_amf = probe_encoder(ff, "h264_amf");
        }
        if listed.contains("hevc_amf") {
            encoders.hevc_amf = probe_encoder(ff, "hevc_amf");
        }
        if listed.contains("h264_qsv") {
            encoders.h264_qsv = probe_encoder(ff, "h264_qsv");
        }
        if listed.contains("hevc_qsv") {
            encoders.hevc_qsv = probe_encoder(ff, "hevc_qsv");
        }
        encoders.libx264 = listed.contains("libx264");
        encoders.libx265 = listed.contains("libx265");
    } else {
        log_warn!("No ffmpeg binary found on system!");
    }

    let recommended_h264 = if encoders.h264_nvenc {
        "h264_nvenc"
    } else if encoders.h264_amf {
        "h264_amf"
    } else if encoders.h264_qsv {
        "h264_qsv"
    } else if encoders.libx264 {
        "libx264"
    } else {
        "none"
    }
    .to_string();

    let recommended_hevc = if encoders.hevc_nvenc {
        "hevc_nvenc"
    } else if encoders.hevc_amf {
        "hevc_amf"
    } else if encoders.hevc_qsv {
        "hevc_qsv"
    } else if encoders.libx265 {
        "libx265"
    } else {
        "none"
    }
    .to_string();

    HardwareReport {
        ffmpeg_path: ffmpeg_path.map(|p| p.to_string_lossy().to_string()),
        ffprobe_path: ffprobe_path.map(|p| p.to_string_lossy().to_string()),
        ffmpeg_version,
        gpus,
        has_discrete_gpu,
        detected_gpu_vendor,
        encoders,
        recommended_h264,
        recommended_hevc,
    }
}

/// Build optimal FFmpeg video encoder arguments for visually lossless compression.
pub fn select_encoder(
    report: &HardwareReport,
    settings: &CompressionSettings,
) -> Result<SelectedEncoder> {
    let profile = settings.quality_profile.as_str();
    let use_hevc = settings.codec == VideoCodec::Hevc;

    let prefer_gpu = match settings.backend {
        EncodeBackendMode::Auto => true,
        EncodeBackendMode::Gpu => true,
        EncodeBackendMode::Cpu => false,
    };

    if prefer_gpu {
        if !use_hevc {
            if report.encoders.h264_nvenc {
                let cq = match profile {
                    "high" => "20",
                    "balanced" => "23",
                    _ => "17", // lossless_visual
                };
                return Ok(SelectedEncoder {
                    encoder_name: "h264_nvenc".into(),
                    is_hardware: true,
                    label: format!("NVIDIA NVENC H.264 (CQ={})", cq),
                    video_args: vec![
                        "-c:v".into(),
                        "h264_nvenc".into(),
                        "-preset".into(),
                        "p7".into(),
                        "-tune".into(),
                        "hq".into(),
                        "-rc".into(),
                        "vbr".into(),
                        "-cq".into(),
                        cq.into(),
                        "-b:v".into(),
                        "0".into(),
                        "-spatial-aq".into(),
                        "1".into(),
                        "-temporal-aq".into(),
                        "1".into(),
                        "-pix_fmt".into(),
                        "yuv420p".into(),
                    ],
                });
            }
            if report.encoders.h264_amf {
                let (qp_i, qp_p, qp_b) = match profile {
                    "high" => ("20", "21", "22"),
                    "balanced" => ("23", "24", "25"),
                    _ => ("17", "18", "19"), // lossless_visual: crisp art lines
                };
                return Ok(SelectedEncoder {
                    encoder_name: "h264_amf".into(),
                    is_hardware: true,
                    label: format!("AMD AMF H.264 (CQP={}/{})", qp_i, qp_p),
                    video_args: vec![
                        "-c:v".into(),
                        "h264_amf".into(),
                        "-quality".into(),
                        "quality".into(),
                        "-rc".into(),
                        "cqp".into(),
                        "-qp_i".into(),
                        qp_i.into(),
                        "-qp_p".into(),
                        qp_p.into(),
                        "-qp_b".into(),
                        qp_b.into(),
                        "-profile:v".into(),
                        "high".into(),
                        "-pix_fmt".into(),
                        "yuv420p".into(),
                    ],
                });
            }
            if report.encoders.h264_qsv {
                let q = match profile {
                    "high" => "20",
                    "balanced" => "23",
                    _ => "17",
                };
                return Ok(SelectedEncoder {
                    encoder_name: "h264_qsv".into(),
                    is_hardware: true,
                    label: format!("Intel QSV H.264 (ICQ={})", q),
                    video_args: vec![
                        "-c:v".into(),
                        "h264_qsv".into(),
                        "-preset".into(),
                        "veryslow".into(),
                        "-global_quality".into(),
                        q.into(),
                        "-pix_fmt".into(),
                        "nv12".into(),
                    ],
                });
            }
        } else {
            if report.encoders.hevc_nvenc {
                let cq = match profile {
                    "high" => "22",
                    "balanced" => "25",
                    _ => "19",
                };
                return Ok(SelectedEncoder {
                    encoder_name: "hevc_nvenc".into(),
                    is_hardware: true,
                    label: format!("NVIDIA NVENC HEVC/H.265 (CQ={})", cq),
                    video_args: vec![
                        "-c:v".into(),
                        "hevc_nvenc".into(),
                        "-preset".into(),
                        "p7".into(),
                        "-tune".into(),
                        "hq".into(),
                        "-rc".into(),
                        "vbr".into(),
                        "-cq".into(),
                        cq.into(),
                        "-b:v".into(),
                        "0".into(),
                        "-spatial-aq".into(),
                        "1".into(),
                        "-tag:v".into(),
                        "hvc1".into(),
                        "-pix_fmt".into(),
                        "yuv420p".into(),
                    ],
                });
            }
            if report.encoders.hevc_amf {
                let (qp_i, qp_p) = match profile {
                    "high" => ("22", "23"),
                    "balanced" => ("25", "26"),
                    _ => ("19", "20"),
                };
                return Ok(SelectedEncoder {
                    encoder_name: "hevc_amf".into(),
                    is_hardware: true,
                    label: format!("AMD AMF HEVC/H.265 (CQP={}/{})", qp_i, qp_p),
                    video_args: vec![
                        "-c:v".into(),
                        "hevc_amf".into(),
                        "-quality".into(),
                        "quality".into(),
                        "-rc".into(),
                        "cqp".into(),
                        "-qp_i".into(),
                        qp_i.into(),
                        "-qp_p".into(),
                        qp_p.into(),
                        "-tag:v".into(),
                        "hvc1".into(),
                        "-pix_fmt".into(),
                        "yuv420p".into(),
                    ],
                });
            }
            if report.encoders.hevc_qsv {
                let q = match profile {
                    "high" => "22",
                    "balanced" => "25",
                    _ => "19",
                };
                return Ok(SelectedEncoder {
                    encoder_name: "hevc_qsv".into(),
                    is_hardware: true,
                    label: format!("Intel QSV HEVC/H.265 (ICQ={})", q),
                    video_args: vec![
                        "-c:v".into(),
                        "hevc_qsv".into(),
                        "-preset".into(),
                        "veryslow".into(),
                        "-global_quality".into(),
                        q.into(),
                        "-tag:v".into(),
                        "hvc1".into(),
                        "-pix_fmt".into(),
                        "nv12".into(),
                    ],
                });
            }
        }

        if settings.backend == EncodeBackendMode::Gpu {
            anyhow::bail!("已强制选择独显硬编模式，但未检测到可用的 GPU 硬件编码器");
        }
    }

    // CPU fallback or explicit CPU mode
    if use_hevc && report.encoders.libx265 {
        let (preset, crf) = match profile {
            "high" => ("medium", "21"),
            "balanced" => ("medium", "24"),
            _ => ("slow", "19"),
        };
        return Ok(SelectedEncoder {
            encoder_name: "libx265".into(),
            is_hardware: false,
            label: format!("CPU libx265 (preset={} CRF={})", preset, crf),
            video_args: vec![
                "-c:v".into(),
                "libx265".into(),
                "-preset".into(),
                preset.into(),
                "-crf".into(),
                crf.into(),
                "-tag:v".into(),
                "hvc1".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
            ],
        });
    }

    if report.encoders.libx264 {
        let (preset, crf) = match profile {
            "high" => ("medium", "19"),
            "balanced" => ("medium", "22"),
            _ => ("slow", "17"),
        };
        return Ok(SelectedEncoder {
            encoder_name: "libx264".into(),
            is_hardware: false,
            label: format!("CPU libx264 (preset={} CRF={})", preset, crf),
            video_args: vec![
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                preset.into(),
                "-crf".into(),
                crf.into(),
                "-profile:v".into(),
                "high".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
            ],
        });
    }

    anyhow::bail!("未找到任何可用的 H.264/HEVC 编码器，请确保安装了完整版 FFmpeg")
}

/// Find the best FFmpeg binary on Windows. Prefer portable <exe_dir>\bin\ffmpeg.exe immediately
/// so startup never wastes time spawning extra PATH scans when the bundled binary is present.
fn find_best_ffmpeg() -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("FFMPEG_PATH") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled_bin = dir.join("bin").join("ffmpeg.exe");
            if bundled_bin.is_file() {
                return Some(bundled_bin);
            }
            let bundled_root = dir.join("ffmpeg.exe");
            if bundled_root.is_file() {
                return Some(bundled_root);
            }
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("bin").join("ffmpeg.exe"));
        candidates.push(cwd.join("ffmpeg.exe"));
    }

    // Fallback to system PATH via where.exe
    if let Ok(out) = hidden_cmd("where.exe").arg("ffmpeg.exe").output() {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    candidates.push(PathBuf::from(trimmed));
                }
            }
        }
    }

    for common in [
        r"C:\ffmpeg\bin\ffmpeg.exe",
        r"C:\Program Files\ffmpeg\bin\ffmpeg.exe",
    ] {
        candidates.push(PathBuf::from(common));
    }

    let mut best: Option<(i32, PathBuf)> = None;
    let mut seen = std::collections::HashSet::new();

    for cand in candidates {
        if !cand.is_file() {
            continue;
        }
        let key = cand.to_string_lossy().to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        let encs = list_ffmpeg_encoders(&cand);
        let mut score = 1;
        if encs.contains("libx264") {
            score += 5;
        }
        if encs.contains("libx265") {
            score += 5;
        }
        if encs.contains("h264_nvenc") {
            score += 20;
        }
        if encs.contains("h264_amf") {
            score += 20;
        }
        if encs.contains("hevc_amf") || encs.contains("hevc_nvenc") {
            score += 10;
        }
        if encs.contains("h264_qsv") {
            score += 10;
        }
        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, cand));
        }
    }

    best.map(|(_, p)| p)
}

fn find_ffprobe(ffmpeg: &Path) -> Option<PathBuf> {
    if let Some(parent) = ffmpeg.parent() {
        let p = parent.join("ffprobe.exe");
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(out) = hidden_cmd("where.exe").arg("ffprobe.exe").output() {
        if out.status.success() {
            if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = PathBuf::from(line.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn list_ffmpeg_encoders(ffmpeg: &Path) -> String {
    hidden_cmd(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

/// Real 1-frame smoke test to verify hardware encoder actually initializes on this GPU & driver.
fn probe_encoder(ffmpeg: &Path, encoder: &str) -> bool {
    let status = hidden_cmd(ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "quiet",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=256x256:d=0.1",
            "-frames:v",
            "1",
            "-c:v",
            encoder,
            "-f",
            "null",
            "-",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(s) => s.success(),
        Err(_) => false,
    }
}

fn detect_windows_gpus() -> Vec<GpuAdapter> {
    let mut gpus = Vec::new();
    let out = hidden_cmd("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object Name, AdapterCompatibility | ConvertTo-Json -Compress",
        ])
        .output();

    let Ok(out) = out else {
        return gpus;
    };
    if !out.status.success() {
        return gpus;
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let parsed: serde_json::Value = match serde_json::from_str(raw.trim()) {
        Ok(v) => v,
        Err(_) => return gpus,
    };

    let items = match parsed {
        serde_json::Value::Array(arr) => arr,
        serde_json::Value::Object(_) => vec![parsed],
        _ => vec![],
    };

    for item in items {
        let name = item
            .get("Name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let compat = item
            .get("AdapterCompatibility")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            continue;
        }
        let lower = format!("{} {}", name, compat).to_lowercase();
        // Skip virtual display adapters
        if lower.contains("virtual") || lower.contains("basic display") || lower.contains("gameviewer") {
            continue;
        }
        let (vendor, is_discrete) = if lower.contains("nvidia") || lower.contains("geforce") || lower.contains("rtx") || lower.contains("gtx") || lower.contains("quadro") {
            ("NVIDIA".to_string(), true)
        } else if lower.contains("amd") || lower.contains("radeon") {
            let discrete = lower.contains("rx ")
                || lower.contains("rx")
                || lower.contains("pro ")
                || lower.contains("vega")
                || lower.contains("r9")
                || lower.contains("r7")
                || lower.contains("xt")
                || !lower.contains("graphics");
            ("AMD".to_string(), discrete)
        } else if lower.contains("intel") {
            let discrete = lower.contains("arc");
            ("Intel".to_string(), discrete)
        } else {
            (compat.clone(), false)
        };

        gpus.push(GpuAdapter {
            name,
            vendor,
            is_discrete,
        });
    }

    gpus
}

/// Inspect audio codec (is AAC?) and duration in microseconds with ONE async `ffmpeg -i` call.
pub async fn probe_media_info(ffmpeg: &str, input: &Path) -> (bool, u64) {
    let mut cmd = tokio::process::Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-i"]).arg(input);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(output) = cmd.output().await else {
        return (false, 0);
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    parse_ffmpeg_media_info(&stderr)
}

pub fn parse_ffmpeg_media_info(stderr: &str) -> (bool, u64) {
    let mut is_aac = false;
    for line in stderr.lines() {
        let l = line.to_lowercase();
        if l.contains("stream #") && l.contains("audio:") {
            is_aac = l.contains("audio: aac");
            break;
        }
    }
    let duration_us = (|| {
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
    })()
    .unwrap_or(0);
    (is_aac, duration_us)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ffmpeg_media_info_extracts_aac_and_duration() {
        let sample = "Input #0, mpegts, from 'a.ts':\n  Duration: 01:02:03.45, start: 1.4, bitrate: 2500 kb/s\n  Stream #0:0: Video: h264\n  Stream #0:1: Audio: aac (LC), 48000 Hz\n";
        assert_eq!(parse_ffmpeg_media_info(sample), (true, 3_723_450_000));

        let mp3 = "  Duration: 00:00:12.5, start: 0.0\n  Stream #0:1: Audio: mp3, 44100 Hz\n";
        assert_eq!(parse_ffmpeg_media_info(mp3), (false, 12_500_000));
    }
}
