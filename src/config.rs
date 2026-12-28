use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EncodeBackendMode {
    /// Automatically prefer verified discrete GPU encoder, fallback to CPU
    Auto,
    /// Force discrete GPU encoder (AMD AMF / NVIDIA NVENC / Intel QSV)
    Gpu,
    /// Force CPU software encoder (libx264 / libx265)
    Cpu,
}

impl Default for EncodeBackendMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    H264,
    Hevc,
}

impl Default for VideoCodec {
    fn default() -> Self {
        Self::H264
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CompressionSettings {
    pub backend: EncodeBackendMode,
    pub codec: VideoCodec,
    /// Quality level: "lossless_visual" (default, highest quality), "high", "balanced"
    pub quality_profile: String,
    /// Whether to automatically compress right after recording stops
    pub auto_compress: bool,
    /// Whether to delete the raw .ts file after MP4 compression succeeds
    pub delete_raw_after_compress: bool,
}

impl Default for CompressionSettings {
    fn default() -> Self {
        Self {
            backend: EncodeBackendMode::Auto,
            codec: VideoCodec::H264,
            quality_profile: "lossless_visual".to_string(),
            auto_compress: true,
            delete_raw_after_compress: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChannelBookmark {
    pub name: String,
    pub picarto_channel: String,
    pub fc2_room_id: String,
}

pub fn normalize_close_action(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "tray" => "tray".to_string(),
        "quit" => "quit".to_string(),
        _ => "ask".to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub listen_addr: String,
    pub picarto_channel: String,
    pub fc2_domain: String,
    pub fc2_room_id: String,
    pub recordings_dir: PathBuf,
    pub snapshots_dir: PathBuf,
    pub chat_logs_dir: PathBuf,
    pub auto_record_on_live: bool,
    pub close_to_tray: bool,
    pub close_action: String,
    pub notify_on_live: bool,
    pub always_on_top: bool,
    pub auto_save_chat: bool,
    pub host_msg_sound: bool,
    pub weak_network_mode: bool,
    pub auto_check_update: bool,
    pub copy_snapshot_to_clipboard: bool,
    pub auto_translate_host: bool,
    pub bookmarks: Vec<ChannelBookmark>,
    pub preferred_edge: String,
    pub translate_engine: String,
    pub translate_api_format: String,
    pub translate_api_url: String,
    pub translate_model: String,
    pub translate_api_key: String,
    pub ui_lang: String,
    pub compression: CompressionSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct PersistedConfig {
    picarto_channel: String,
    fc2_domain: String,
    fc2_room_id: String,
    auto_record_on_live: bool,
    close_to_tray: bool,
    #[serde(default)]
    close_action: Option<String>,
    notify_on_live: bool,
    always_on_top: bool,
    auto_save_chat: bool,
    host_msg_sound: bool,
    weak_network_mode: bool,
    auto_check_update: bool,
    copy_snapshot_to_clipboard: bool,
    auto_translate_host: bool,
    bookmarks: Vec<ChannelBookmark>,
    preferred_edge: String,
    translate_engine: Option<String>,
    translate_api_format: String,
    translate_api_url: String,
    translate_model: String,
    #[serde(alias = "zhipu_api_key")]
    translate_api_key: String,
    ui_lang: String,
    compression: CompressionSettings,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            picarto_channel: "TakedaHiromitu01".to_string(),
            fc2_domain: "https://guangdongvideo.com".to_string(),
            fc2_room_id: "63167738".to_string(),
            auto_record_on_live: false,
            close_to_tray: true,
            close_action: None,
            notify_on_live: true,
            always_on_top: false,
            auto_save_chat: true,
            host_msg_sound: true,
            weak_network_mode: true,
            auto_check_update: true,
            copy_snapshot_to_clipboard: true,
            auto_translate_host: false,
            bookmarks: Vec::new(),
            preferred_edge: crate::picarto::EDGE_AUTO.to_string(),
            translate_engine: None,
            translate_api_format: crate::translator::FORMAT_OPENAI.to_string(),
            translate_api_url: crate::translator::DEFAULT_TRANSLATE_URL.to_string(),
            translate_model: crate::translator::DEFAULT_TRANSLATE_MODEL.to_string(),
            translate_api_key: String::new(),
            ui_lang: "zh".to_string(),
            compression: CompressionSettings::default(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        let base_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from(r"D:\takedalive"));
        Self {
            listen_addr: "127.0.0.1:8787".to_string(),
            picarto_channel: "TakedaHiromitu01".to_string(),
            fc2_domain: "https://guangdongvideo.com".to_string(),
            fc2_room_id: "63167738".to_string(),
            recordings_dir: base_dir.join("recordings"),
            snapshots_dir: base_dir.join("snapshots"),
            chat_logs_dir: base_dir.join("chat_logs"),
            auto_record_on_live: false,
            close_to_tray: false,
            close_action: "ask".to_string(),
            notify_on_live: true,
            always_on_top: false,
            auto_save_chat: true,
            host_msg_sound: true,
            weak_network_mode: true,
            auto_check_update: true,
            copy_snapshot_to_clipboard: true,
            auto_translate_host: false,
            bookmarks: Vec::new(),
            preferred_edge: crate::picarto::EDGE_AUTO.to_string(),
            translate_engine: crate::translator::ENGINE_GOOGLE.to_string(),
            translate_api_format: crate::translator::FORMAT_OPENAI.to_string(),
            translate_api_url: crate::translator::DEFAULT_TRANSLATE_URL.to_string(),
            translate_model: crate::translator::DEFAULT_TRANSLATE_MODEL.to_string(),
            translate_api_key: String::new(),
            ui_lang: "zh".to_string(),
            compression: CompressionSettings::default(),
        }
    }
}

impl AppConfig {
    pub fn load_from_dir(base_dir: &Path) -> Self {
        let mut cfg = Self::default();
        cfg.recordings_dir = base_dir.join("recordings");
        cfg.snapshots_dir = base_dir.join("snapshots");
        cfg.chat_logs_dir = base_dir.join("chat_logs");

        let path = base_dir.join("config.json");
        if path.is_file() {
            match std::fs::read_to_string(&path) {
                Ok(raw) => match serde_json::from_str::<PersistedConfig>(&raw) {
                    Ok(p) => {
                        if !p.picarto_channel.trim().is_empty() {
                            cfg.picarto_channel = p.picarto_channel.trim().to_string();
                        }
                        if !p.fc2_domain.trim().is_empty() {
                            cfg.fc2_domain = p.fc2_domain.trim().to_string();
                        }
                        if !p.fc2_room_id.trim().is_empty() {
                            cfg.fc2_room_id = p.fc2_room_id.trim().to_string();
                        }
                        cfg.auto_record_on_live = p.auto_record_on_live;
                        cfg.close_action = p
                            .close_action
                            .as_deref()
                            .map(normalize_close_action)
                            .unwrap_or_else(|| "ask".to_string());
                        cfg.close_to_tray = cfg.close_action == "tray";
                        cfg.notify_on_live = p.notify_on_live;
                        cfg.always_on_top = p.always_on_top;
                        cfg.auto_save_chat = p.auto_save_chat;
                        cfg.host_msg_sound = p.host_msg_sound;
                        cfg.weak_network_mode = p.weak_network_mode;
                        cfg.auto_check_update = p.auto_check_update;
                        cfg.copy_snapshot_to_clipboard = p.copy_snapshot_to_clipboard;
                        cfg.auto_translate_host = p.auto_translate_host;
                        cfg.bookmarks = p.bookmarks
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
                                Some(ChannelBookmark {
                                    name,
                                    picarto_channel: ch,
                                    fc2_room_id: room,
                                })
                            })
                            .take(20)
                            .collect();
                        cfg.translate_api_url = if p.translate_api_url.trim().is_empty() {
                            crate::translator::DEFAULT_TRANSLATE_URL.to_string()
                        } else {
                            p.translate_api_url.trim().to_string()
                        };
                        cfg.translate_model = if p.translate_model.trim().is_empty() {
                            crate::translator::DEFAULT_TRANSLATE_MODEL.to_string()
                        } else {
                            p.translate_model.trim().to_string()
                        };
                        cfg.translate_api_key = p.translate_api_key.trim().to_string();
                        cfg.preferred_edge = crate::picarto::normalize_edge(&p.preferred_edge);
                        cfg.translate_api_format =
                            crate::translator::normalize_api_format(&p.translate_api_format)
                                .to_string();
                        cfg.translate_engine = match p.translate_engine {
                            Some(v) => crate::translator::normalize_engine(&v).to_string(),
                            None => {
                                if !cfg.translate_api_key.is_empty() {
                                    crate::translator::ENGINE_AI.to_string()
                                } else {
                                    crate::translator::ENGINE_GOOGLE.to_string()
                                }
                            }
                        };
                        cfg.ui_lang = if p.ui_lang.eq_ignore_ascii_case("en") {
                            "en".to_string()
                        } else {
                            "zh".to_string()
                        };
                        cfg.compression = p.compression;
                        log_info!("Loaded config.json from {}", path.display());
                    }
                    Err(e) => {
                        log_warn!("Invalid config.json ({}), falling back to defaults", e);
                    }
                },
                Err(e) => {
                    log_warn!("Failed to read config.json ({}), falling back to defaults", e);
                }
            }
        }
        cfg
    }

    pub fn save_to_dir(&self, base_dir: &Path) -> Result<()> {
        let _ = std::fs::create_dir_all(base_dir);
        let persisted = PersistedConfig {
            picarto_channel: self.picarto_channel.clone(),
            fc2_domain: self.fc2_domain.clone(),
            fc2_room_id: self.fc2_room_id.clone(),
            auto_record_on_live: self.auto_record_on_live,
            close_to_tray: self.close_action == "tray",
            close_action: Some(normalize_close_action(&self.close_action)),
            notify_on_live: self.notify_on_live,
            always_on_top: self.always_on_top,
            auto_save_chat: self.auto_save_chat,
            host_msg_sound: self.host_msg_sound,
            weak_network_mode: self.weak_network_mode,
            auto_check_update: self.auto_check_update,
            copy_snapshot_to_clipboard: self.copy_snapshot_to_clipboard,
            auto_translate_host: self.auto_translate_host,
            bookmarks: self.bookmarks.clone(),
            preferred_edge: crate::picarto::normalize_edge(&self.preferred_edge),
            translate_engine: Some(
                crate::translator::normalize_engine(&self.translate_engine).to_string(),
            ),
            translate_api_format: crate::translator::normalize_api_format(
                &self.translate_api_format,
            )
            .to_string(),
            translate_api_url: if self.translate_api_url.trim().is_empty() {
                crate::translator::DEFAULT_TRANSLATE_URL.to_string()
            } else {
                self.translate_api_url.trim().to_string()
            },
            translate_model: if self.translate_model.trim().is_empty() {
                crate::translator::DEFAULT_TRANSLATE_MODEL.to_string()
            } else {
                self.translate_model.trim().to_string()
            },
            translate_api_key: self.translate_api_key.trim().to_string(),
            ui_lang: if self.ui_lang.eq_ignore_ascii_case("en") {
                "en".to_string()
            } else {
                "zh".to_string()
            },
            compression: self.compression.clone(),
        };
        let json = serde_json::to_string_pretty(&persisted).context("serialize config.json")?;
        let target = base_dir.join("config.json");
        let tmp = base_dir.join("config.json.tmp");
        if std::fs::write(&tmp, json.as_bytes()).is_ok() {
            if std::fs::rename(&tmp, &target).is_ok() {
                return Ok(());
            }
            let _ = std::fs::remove_file(&tmp);
        }
        std::fs::write(&target, json.as_bytes()).context("write config.json")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "takedalive_cfg_test_{}_{}",
            name,
            crate::util::next_id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn config_save_and_load_roundtrip() {
        let dir = temp_test_dir("roundtrip");
        let mut cfg = AppConfig::default();
        cfg.picarto_channel = "CustomArtist".into();
        cfg.fc2_room_id = "12345678".into();
        cfg.auto_record_on_live = true;
        cfg.close_action = "quit".into();
        cfg.close_to_tray = false;
        cfg.notify_on_live = false;
        cfg.always_on_top = true;
        cfg.auto_save_chat = false;
        cfg.host_msg_sound = false;
        cfg.weak_network_mode = false;
        cfg.auto_check_update = false;
        cfg.copy_snapshot_to_clipboard = false;
        cfg.auto_translate_host = true;
        cfg.bookmarks = vec![ChannelBookmark {
            name: "Takeda".into(),
            picarto_channel: "TakedaHiromitu01".into(),
            fc2_room_id: "63167738".into(),
        }];
        cfg.preferred_edge = "edge1-us-newyork".into();
        cfg.translate_engine = "ai".into();
        cfg.translate_api_format = "anthropic".into();
        cfg.translate_api_url = "https://api.deepseek.com/v1/chat/completions".into();
        cfg.translate_model = "deepseek-chat".into();
        cfg.translate_api_key = "test_key_placeholder.secret".into();
        cfg.ui_lang = "en".into();
        cfg.compression.backend = EncodeBackendMode::Cpu;
        cfg.compression.codec = VideoCodec::Hevc;
        cfg.compression.quality_profile = "high".into();
        cfg.compression.delete_raw_after_compress = true;

        cfg.save_to_dir(&dir).unwrap();
        let loaded = AppConfig::load_from_dir(&dir);
        assert_eq!(loaded.picarto_channel, "CustomArtist");
        assert_eq!(loaded.fc2_room_id, "12345678");
        assert!(loaded.auto_record_on_live);
        assert_eq!(loaded.close_action, "quit");
        assert!(!loaded.close_to_tray);
        assert!(!loaded.notify_on_live);
        assert!(loaded.always_on_top);
        assert!(!loaded.auto_save_chat);
        assert!(!loaded.host_msg_sound);
        assert!(!loaded.weak_network_mode);
        assert!(!loaded.auto_check_update);
        assert!(!loaded.copy_snapshot_to_clipboard);
        assert!(loaded.auto_translate_host);
        assert_eq!(loaded.bookmarks.len(), 1);
        assert_eq!(loaded.bookmarks[0].picarto_channel, "TakedaHiromitu01");
        assert_eq!(loaded.bookmarks[0].fc2_room_id, "63167738");
        assert_eq!(loaded.preferred_edge, "edge1-us-newyork");
        assert_eq!(loaded.translate_engine, "ai");
        assert_eq!(loaded.translate_api_format, "anthropic");
        assert_eq!(loaded.translate_api_url, "https://api.deepseek.com/v1/chat/completions");
        assert_eq!(loaded.translate_model, "deepseek-chat");
        assert_eq!(loaded.translate_api_key, "test_key_placeholder.secret");
        assert_eq!(loaded.ui_lang, "en");
        assert_eq!(loaded.compression, cfg.compression);
        assert_eq!(loaded.recordings_dir, dir.join("recordings"));
        assert_eq!(loaded.snapshots_dir, dir.join("snapshots"));
        assert_eq!(loaded.chat_logs_dir, dir.join("chat_logs"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_load_corrupt_json_falls_back_safely() {
        let dir = temp_test_dir("corrupt");
        std::fs::write(dir.join("config.json"), "{not valid json").unwrap();
        let loaded = AppConfig::load_from_dir(&dir);
        assert_eq!(loaded.picarto_channel, "TakedaHiromitu01");
        assert_eq!(loaded.ui_lang, "zh");
        assert!(!loaded.always_on_top);
        assert!(loaded.auto_save_chat);
        assert!(loaded.host_msg_sound);
        assert!(loaded.weak_network_mode);
        assert!(loaded.auto_check_update);
        assert!(loaded.copy_snapshot_to_clipboard);
        assert_eq!(loaded.preferred_edge, "auto");
        assert_eq!(loaded.translate_engine, "google");
        assert_eq!(loaded.translate_api_format, "openai");
        assert_eq!(loaded.translate_api_url, crate::translator::DEFAULT_TRANSLATE_URL);
        assert_eq!(loaded.translate_model, crate::translator::DEFAULT_TRANSLATE_MODEL);
        assert!(loaded.translate_api_key.is_empty());
        assert_eq!(loaded.close_action, "ask");
        assert_eq!(normalize_close_action("TRAY"), "tray");
        assert_eq!(normalize_close_action("quit"), "quit");
        assert_eq!(normalize_close_action("unknown"), "ask");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_migrates_legacy_zhipu_api_key() {
        let dir = temp_test_dir("legacy_zhipu");
        std::fs::write(
            dir.join("config.json"),
            r#"{"picarto_channel":"TestCh","zhipu_api_key":"legacy_placeholder_key"}"#,
        )
        .unwrap();
        let loaded = AppConfig::load_from_dir(&dir);
        assert_eq!(loaded.translate_api_key, "legacy_placeholder_key");
        assert_eq!(loaded.preferred_edge, "auto");
        assert_eq!(loaded.translate_engine, "ai");
        assert_eq!(loaded.translate_api_format, "openai");
        assert_eq!(loaded.translate_api_url, crate::translator::DEFAULT_TRANSLATE_URL);
        assert_eq!(loaded.translate_model, crate::translator::DEFAULT_TRANSLATE_MODEL);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_ignores_legacy_update_url_key() {
        let dir = temp_test_dir("legacy_upd");
        std::fs::write(
            dir.join("config.json"),
            r#"{"picarto_channel":"TestCh","update_url":"https://evil.example.com/u.json","auto_check_update":false}"#,
        )
        .unwrap();
        let loaded = AppConfig::load_from_dir(&dir);
        assert_eq!(loaded.picarto_channel, "TestCh");
        assert!(!loaded.auto_check_update);
        assert!(loaded.copy_snapshot_to_clipboard);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
