use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

pub const ENGINE_GOOGLE: &str = "google";
pub const ENGINE_AI: &str = "ai";

pub const FORMAT_OPENAI: &str = "openai";
pub const FORMAT_ANTHROPIC: &str = "anthropic";
pub const FORMAT_GEMINI: &str = "gemini";

pub const DEFAULT_TRANSLATE_URL: &str = "https://open.bigmodel.cn/api/paas/v4/chat/completions";
pub const DEFAULT_TRANSLATE_MODEL: &str = "glm-4.7-flash";

pub const DEFAULT_ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
pub const DEFAULT_ANTHROPIC_MODEL: &str = "claude-3-5-haiku-latest";

pub const DEFAULT_GEMINI_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.0-flash";

const MAX_CACHE_ENTRIES: usize = 500;
const ANTHROPIC_VERSION: &str = "2023-06-01";

pub const BUILTIN_PROMPT_ZH: &str = "你是专业且熟悉画师直播间语境的实时翻译引擎。请将用户发来的聊天室消息自然、准确地翻译成简体中文。正确理解日文/英文绘画与直播常用语（如 ラクガキ=涂鸦摸鱼、配信=直播、お疲れ様=辛苦了、草/www=好笑/哈哈、8888=鼓掌、神絵師=触手/大神画师、初見=第一次来看），保留原句语气、表情符号与人名。只输出译文，不要输出解释、前缀、拼音或多余引号。";

pub const BUILTIN_PROMPT_EN: &str = "You are a real-time translator specialized in artist livestream chatrooms. Translate the user's chat message into concise, natural English. Accurately render Japanese/Chinese drawing and streaming slang (e.g., ラクガキ=doodle/sketching, 配信=stream, お疲れ様=good work/thanks for streaming, 草/www=lol, 8888=applause, 神絵師=amazing artist, 初見=first-time viewer). Preserve tone, emoticons, and names. Output only the translation with no explanations, prefixes, or surrounding quotes.";

pub const BUILTIN_PROMPT_JA: &str = "あなたは絵師のライブ配信チャットに詳しいリアルタイム翻訳エンジンです。入力されたコメント（中国語・英語など）を、日本の配信チャットで自然で簡潔な日本語に翻訳してください。丁寧で親しみやすいトーンと顔文字・人名を保ち、説明・前置き・余計な引用符を付けず翻訳文のみを出力してください。";

const NON_CHAT_MODEL_KEYWORDS: &[&str] = &[
    "embedding",
    "embed",
    "whisper",
    "tts",
    "dall-e",
    "moderation",
    "rerank",
    "bge-",
    "cogview",
    "cogvideo",
    "imagen",
    "veo",
    "transcribe",
    "speech",
    "realtime",
];

pub struct ChatTranslator {
    http: Client,
    direct_http: Option<Client>,
    cache: Arc<RwLock<HashMap<String, String>>>,
}

impl ChatTranslator {
    pub fn new(http: Client) -> Self {
        let direct_http = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(6))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .build()
            .ok();
        Self {
            http,
            direct_http,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn translate(
        &self,
        engine: &str,
        api_format: &str,
        api_url: &str,
        model: &str,
        api_key: &str,
        text: &str,
        target_lang: &str,
    ) -> Result<(String, bool, String)> {
        let cleaned = text.trim();
        if cleaned.is_empty() {
            return Err(anyhow!("TRANSLATE_EMPTY"));
        }
        let lang = normalize_target_lang(target_lang);
        let eng = normalize_engine(engine);

        if eng == ENGINE_GOOGLE {
            return self.translate_google_chain(cleaned, lang).await;
        }

        let fmt = normalize_api_format(api_format);
        let model_name = if model.trim().is_empty() {
            default_model_for_format(fmt)
        } else {
            model.trim()
        };
        let endpoint = normalize_chat_url(fmt, api_url, model_name)?;
        let key = api_key.trim();
        if key.is_empty() && !is_local_endpoint(&endpoint) {
            return Err(anyhow!("TRANSLATE_API_KEY_EMPTY"));
        }

        let cache_key = format!("{}|{}|{}|{}|{}", fmt, endpoint, model_name, lang, cleaned);
        if let Some(hit) = self.cache.read().await.get(&cache_key).cloned() {
            return Ok((hit, true, model_name.to_string()));
        }

        let payload = match fmt {
            FORMAT_ANTHROPIC => build_anthropic_payload(model_name, cleaned, lang),
            FORMAT_GEMINI => build_gemini_payload(cleaned, lang),
            _ => build_translate_payload(&endpoint, model_name, cleaned, lang),
        };

        let mut attempt = 0usize;
        let max_attempts = 3usize;
        let resp_text = loop {
            attempt += 1;
            let mut req = self
                .http
                .post(&endpoint)
                .header("Content-Type", "application/json")
                .json(&payload);
            match fmt {
                FORMAT_ANTHROPIC => {
                    req = req.header("anthropic-version", ANTHROPIC_VERSION);
                    if !key.is_empty() {
                        req = req.header("x-api-key", key);
                    }
                }
                FORMAT_GEMINI => {
                    if !key.is_empty() {
                        req = req.header("x-goog-api-key", key);
                    }
                }
                _ => {
                    if !key.is_empty() {
                        req = req.header("Authorization", format!("Bearer {}", key));
                    }
                }
            }
            let resp = req.send().await;
            match resp {
                Ok(r) => {
                    let status = r.status().as_u16();
                    let body = r.text().await.unwrap_or_default();
                    if (200..300).contains(&status) {
                        break body;
                    }
                    let mapped = map_api_error(status, &body);
                    if matches!(status, 429 | 500 | 502 | 503 | 504) && attempt < max_attempts {
                        let backoff_ms = if attempt == 1 { 800 } else { 1600 };
                        log_warn!(
                            "Translate HTTP {} ({}), retry {}/{} in {}ms",
                            status, mapped, attempt, max_attempts, backoff_ms
                        );
                        sleep(Duration::from_millis(backoff_ms)).await;
                        continue;
                    }
                    return Err(anyhow!(mapped));
                }
                Err(e) => {
                    if attempt < max_attempts {
                        let backoff_ms = if attempt == 1 { 800 } else { 1600 };
                        log_warn!(
                            "Translate network error ({}), retry {}/{} in {}ms",
                            e, attempt, max_attempts, backoff_ms
                        );
                        sleep(Duration::from_millis(backoff_ms)).await;
                        continue;
                    }
                    return Err(anyhow!("TRANSLATE_NETWORK_ERROR:{}", e));
                }
            }
        };

        let translated = match fmt {
            FORMAT_ANTHROPIC => parse_anthropic_response(&resp_text)?,
            FORMAT_GEMINI => parse_gemini_response(&resp_text)?,
            _ => parse_api_response(&resp_text)?,
        };
        {
            let mut cache = self.cache.write().await;
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
            cache.insert(cache_key, translated.clone());
        }
        Ok((translated, false, model_name.to_string()))
    }

    async fn translate_google_chain(
        &self,
        cleaned: &str,
        lang: &str,
    ) -> Result<(String, bool, String)> {
        let tl = google_target_code(lang);
        let cache_key = format!("google|{}|{}", tl, cleaned);
        if let Some(hit) = self.cache.read().await.get(&cache_key).cloned() {
            return Ok((hit, true, "google-translate".to_string()));
        }

        let q = urlencoding::encode(cleaned);
        let gtx_url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={}&dt=t&q={}",
            tl, q
        );
        let c5_url = format!(
            "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl=auto&tl={}&q={}",
            tl, q
        );
        let sl = detect_source_lang(cleaned, lang);
        let mm_pair_raw = format!("{}|{}", sl, tl);
        let mm_pair = urlencoding::encode(&mm_pair_raw);
        let mm_url = format!(
            "https://api.mymemory.translated.net/get?q={}&langpair={}",
            q, mm_pair
        );

        let mut translated_opt: Option<(String, &'static str)> = None;

        // First try proxy-aware HTTP client; if shared proxy IP hits 429/302 or times out,
        // retry via direct (no_proxy) client as fallback.
        let mut clients: Vec<(&Client, &'static str)> = vec![(&self.http, "proxy")];
        if let Some(ref direct) = self.direct_http {
            clients.push((direct, "direct"));
        }

        'outer: for (client, mode) in clients {
            let candidates: [(&str, &str, &'static str, u64); 3] = [
                ("Google Clients5", &c5_url, "google-translate", 5),
                ("Google GTX", &gtx_url, "google-translate", 5),
                ("MyMemory", &mm_url, "mymemory-fallback", 6),
            ];
            for (label, url, used_model, secs) in candidates {
                match client
                    .get(url)
                    .timeout(Duration::from_secs(secs))
                    .header("User-Agent", "Mozilla/5.0")
                    .send()
                    .await
                {
                    Ok(r) if r.status().is_success() => {
                        if let Ok(body) = r.text().await {
                            let parsed = match label {
                                "Google GTX" => parse_google_gtx_response(&body),
                                "Google Clients5" => parse_google_clients5_response(&body),
                                _ => parse_mymemory_response(&body),
                            };
                            if let Ok(tr) = parsed {
                                translated_opt = Some((tr, used_model));
                                break 'outer;
                            }
                        }
                    }
                    Ok(r) => {
                        log_warn!("{} ({}) HTTP {}", label, mode, r.status().as_u16());
                    }
                    Err(e) => {
                        log_warn!("{} ({}) error: {}", label, mode, e);
                    }
                }
            }
        }

        let Some((translated, used_model)) = translated_opt else {
            return Err(anyhow!("TRANSLATE_MT_FAILED"));
        };

        {
            let mut cache = self.cache.write().await;
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
            cache.insert(cache_key, translated.clone());
        }
        Ok((translated, false, used_model.to_string()))
    }

    pub async fn list_models(
        &self,
        api_format: &str,
        api_url: &str,
        api_key: &str,
    ) -> Result<(Vec<String>, String)> {
        let fmt = normalize_api_format(api_format);
        let models_url = normalize_models_url(fmt, api_url)?;
        let key = api_key.trim();
        if key.is_empty() && !is_local_endpoint(&models_url) {
            return Err(anyhow!("TRANSLATE_API_KEY_EMPTY"));
        }

        let mut req = self.http.get(&models_url).timeout(Duration::from_secs(12));
        match fmt {
            FORMAT_ANTHROPIC => {
                req = req.header("anthropic-version", ANTHROPIC_VERSION);
                if !key.is_empty() {
                    req = req.header("x-api-key", key);
                }
            }
            FORMAT_GEMINI => {
                if !key.is_empty() {
                    req = req.header("x-goog-api-key", key);
                }
            }
            _ => {
                if !key.is_empty() {
                    req = req.header("Authorization", format!("Bearer {}", key));
                }
            }
        }

        let resp = req
            .send()
            .await
            .map_err(|e| anyhow!("TRANSLATE_NETWORK_ERROR:{}", e))?;
        let status = resp.status().as_u16();
        let body = resp.text().await.unwrap_or_default();
        if !(200..300).contains(&status) {
            return Err(anyhow!(map_api_error(status, &body)));
        }
        let models = parse_models_response(fmt, &body)?;
        Ok((models, models_url))
    }
}

pub fn normalize_engine(raw: &str) -> &'static str {
    if raw.trim().eq_ignore_ascii_case(ENGINE_AI) {
        ENGINE_AI
    } else {
        ENGINE_GOOGLE
    }
}

pub fn normalize_api_format(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "anthropic" | "claude" => FORMAT_ANTHROPIC,
        "gemini" | "google" => FORMAT_GEMINI,
        _ => FORMAT_OPENAI,
    }
}

pub fn default_url_for_format(format: &str) -> &'static str {
    match normalize_api_format(format) {
        FORMAT_ANTHROPIC => DEFAULT_ANTHROPIC_URL,
        FORMAT_GEMINI => DEFAULT_GEMINI_URL,
        _ => DEFAULT_TRANSLATE_URL,
    }
}

pub fn default_model_for_format(format: &str) -> &'static str {
    match normalize_api_format(format) {
        FORMAT_ANTHROPIC => DEFAULT_ANTHROPIC_MODEL,
        FORMAT_GEMINI => DEFAULT_GEMINI_MODEL,
        _ => DEFAULT_TRANSLATE_MODEL,
    }
}

pub fn google_target_code(target_lang: &str) -> &'static str {
    match normalize_target_lang(target_lang) {
        "ja" => "ja",
        "en" => "en",
        _ => "zh-CN",
    }
}

pub fn detect_source_lang(text: &str, target_lang: &str) -> &'static str {
    let tl = google_target_code(target_lang);
    let mut has_kana = false;
    let mut has_cjk = false;
    let mut has_latin = false;
    for ch in text.chars() {
        let code = ch as u32;
        if (0x3040..=0x30FF).contains(&code) || (0x31F0..=0x31FF).contains(&code) {
            has_kana = true;
            break;
        } else if (0x4E00..=0x9FFF).contains(&code) {
            has_cjk = true;
        } else if ch.is_ascii_alphabetic() {
            has_latin = true;
        }
    }
    let detected = if has_kana {
        "ja"
    } else if has_cjk {
        "zh-CN"
    } else if has_latin {
        "en"
    } else {
        "ja"
    };
    if detected == tl {
        if tl != "ja" {
            "ja"
        } else {
            "en"
        }
    } else {
        detected
    }
}

#[allow(dead_code)]
pub fn normalize_api_url(raw: &str) -> Result<String> {
    normalize_chat_url(FORMAT_OPENAI, raw, "")
}

pub fn normalize_chat_url(format: &str, raw: &str, model: &str) -> Result<String> {
    let fmt = normalize_api_format(format);
    let trimmed = raw.trim().trim_end_matches('/');
    let base_raw = if trimmed.is_empty() {
        default_url_for_format(fmt)
    } else {
        trimmed
    };
    let mut parsed = url::Url::parse(base_raw).map_err(|_| anyhow!("TRANSLATE_INVALID_URL"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err(anyhow!("TRANSLATE_INVALID_URL")),
    }
    let path = parsed.path().trim_end_matches('/').to_string();
    let lower = path.to_ascii_lowercase();

    match fmt {
        FORMAT_ANTHROPIC => {
            if lower.ends_with("/messages") {
                parsed.set_path(&path);
            } else if lower.ends_with("/models") {
                let prefix = &path[..path.len() - "/models".len()];
                parsed.set_path(&format!("{}/messages", prefix));
            } else if path.is_empty() {
                parsed.set_path("/v1/messages");
            } else if lower.ends_with("/v1") || lower.contains("/v1/") {
                parsed.set_path(&format!("{}/messages", path));
            } else {
                parsed.set_path(&format!("{}/v1/messages", path));
            }
        }
        FORMAT_GEMINI => {
            let base_path = strip_gemini_model_suffix(&path);
            let final_base = if base_path.is_empty() {
                "/v1beta".to_string()
            } else {
                base_path
            };
            let clean_model = model
                .trim()
                .trim_start_matches("models/")
                .trim();
            let use_model = if clean_model.is_empty() {
                DEFAULT_GEMINI_MODEL
            } else {
                clean_model
            };
            parsed.set_path(&format!("{}/models/{}:generateContent", final_base, use_model));
        }
        _ => {
            if lower.ends_with("/chat/completions") {
                parsed.set_path(&path);
            } else if lower.ends_with("/models") {
                let prefix = &path[..path.len() - "/models".len()];
                parsed.set_path(&format!("{}/chat/completions", prefix));
            } else if path.is_empty() {
                parsed.set_path("/v1/chat/completions");
            } else if lower.ends_with("/v1")
                || lower.ends_with("/v4")
                || lower.ends_with("/paas/v4")
                || lower.ends_with("/openai")
                || lower.ends_with("/compatible-mode/v1")
            {
                parsed.set_path(&format!("{}/chat/completions", path));
            }
        }
    }
    Ok(parsed.to_string())
}

pub fn normalize_models_url(format: &str, raw: &str) -> Result<String> {
    let fmt = normalize_api_format(format);
    let trimmed = raw.trim().trim_end_matches('/');
    let base_raw = if trimmed.is_empty() {
        default_url_for_format(fmt)
    } else {
        trimmed
    };
    let mut parsed = url::Url::parse(base_raw).map_err(|_| anyhow!("TRANSLATE_INVALID_URL"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err(anyhow!("TRANSLATE_INVALID_URL")),
    }
    let path = parsed.path().trim_end_matches('/').to_string();
    let lower = path.to_ascii_lowercase();

    match fmt {
        FORMAT_ANTHROPIC => {
            if lower.ends_with("/models") {
                parsed.set_path(&path);
            } else if lower.ends_with("/messages") {
                let prefix = &path[..path.len() - "/messages".len()];
                parsed.set_path(&format!("{}/models", prefix));
            } else if path.is_empty() || !lower.contains("/v1") {
                if path.is_empty() {
                    parsed.set_path("/v1/models");
                } else {
                    parsed.set_path(&format!("{}/v1/models", path));
                }
            } else {
                parsed.set_path(&format!("{}/models", path));
            }
        }
        FORMAT_GEMINI => {
            let base_path = strip_gemini_model_suffix(&path);
            let final_base = if base_path.is_empty() {
                "/v1beta".to_string()
            } else {
                base_path
            };
            parsed.set_path(&format!("{}/models", final_base));
            if let Some(q) = parsed.query() {
                if !q.contains("pageSize=") {
                    parsed.set_query(Some(&format!("{}&pageSize=200", q)));
                }
            } else {
                parsed.set_query(Some("pageSize=200"));
            }
        }
        _ => {
            if lower.ends_with("/models") {
                parsed.set_path(&path);
            } else if lower.ends_with("/chat/completions") {
                let prefix = &path[..path.len() - "/chat/completions".len()];
                parsed.set_path(&format!("{}/models", prefix));
            } else if path.is_empty() {
                parsed.set_path("/v1/models");
            } else {
                parsed.set_path(&format!("{}/models", path));
            }
        }
    }
    Ok(parsed.to_string())
}

fn strip_gemini_model_suffix(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    if let Some(idx) = lower.rfind("/models/") {
        return trimmed[..idx].trim_end_matches('/').to_string();
    }
    if lower.ends_with("/models") {
        return trimmed[..trimmed.len() - "/models".len()]
            .trim_end_matches('/')
            .to_string();
    }
    trimmed.to_string()
}

pub fn is_local_endpoint(endpoint: &str) -> bool {
    let Ok(parsed) = url::Url::parse(endpoint) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let h = host.trim_matches(['[', ']']).to_ascii_lowercase();
    h == "localhost"
        || h == "127.0.0.1"
        || h == "::1"
        || h.starts_with("192.168.")
        || h.starts_with("10.")
}

fn should_disable_zhipu_thinking(endpoint: &str, model: &str) -> bool {
    let ep = endpoint.to_ascii_lowercase();
    let m = model.to_ascii_lowercase();
    ep.contains("bigmodel.cn")
        || m.starts_with("glm-4.5")
        || m.starts_with("glm-4.6")
        || m.starts_with("glm-4.7")
}

pub fn normalize_target_lang(raw: &str) -> &'static str {
    let lower = raw.trim().to_ascii_lowercase();
    if lower == "ja" || lower == "jp" {
        "ja"
    } else if lower == "en" {
        "en"
    } else {
        "zh"
    }
}

fn system_prompt_for_lang(target_lang: &str) -> &'static str {
    match normalize_target_lang(target_lang) {
        "ja" => BUILTIN_PROMPT_JA,
        "en" => BUILTIN_PROMPT_EN,
        _ => BUILTIN_PROMPT_ZH,
    }
}

pub fn build_translate_payload(
    endpoint: &str,
    model: &str,
    text: &str,
    target_lang: &str,
) -> serde_json::Value {
    let sys_prompt = system_prompt_for_lang(target_lang);
    let mut obj = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": sys_prompt },
            { "role": "user", "content": text }
        ],
        "temperature": 0.2,
        "max_tokens": 256
    });
    if should_disable_zhipu_thinking(endpoint, model) {
        obj["thinking"] = json!({ "type": "disabled" });
    }
    obj
}

pub fn build_anthropic_payload(
    model: &str,
    text: &str,
    target_lang: &str,
) -> serde_json::Value {
    json!({
        "model": model,
        "max_tokens": 256,
        "temperature": 0.2,
        "system": system_prompt_for_lang(target_lang),
        "messages": [
            { "role": "user", "content": text }
        ]
    })
}

pub fn build_gemini_payload(text: &str, target_lang: &str) -> serde_json::Value {
    json!({
        "systemInstruction": {
            "parts": [ { "text": system_prompt_for_lang(target_lang) } ]
        },
        "contents": [
            {
                "role": "user",
                "parts": [ { "text": text } ]
            }
        ],
        "generationConfig": {
            "temperature": 0.2,
            "maxOutputTokens": 256
        }
    })
}

fn strip_think_tags(s: &str) -> String {
    let mut out = s.to_string();
    loop {
        let lower = out.to_ascii_lowercase();
        let Some(start) = lower.find("<think>") else {
            break;
        };
        if let Some(rel_end) = lower[start..].find("</think>") {
            let end = start + rel_end + "</think>".len();
            out.replace_range(start..end, "");
        } else {
            out.truncate(start);
            break;
        }
    }
    out
}

fn clean_translated_output(raw_content: &str) -> Result<String> {
    let cleaned = strip_think_tags(raw_content);
    let trimmed = cleaned.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix('「').and_then(|s| s.strip_suffix('」')))
        .unwrap_or(trimmed)
        .trim();
    if unquoted.is_empty() {
        return Err(anyhow!("TRANSLATE_EMPTY_RESPONSE"));
    }
    Ok(unquoted.to_string())
}

pub fn parse_api_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = extract_error_code(err_obj);
        return Err(anyhow!(map_error_code(&code, 400)));
    }
    let choice = v
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    let raw_content = choice
        .get("message")
        .and_then(|msg| msg.get("content"))
        .and_then(|s| s.as_str())
        .or_else(|| choice.get("text").and_then(|s| s.as_str()))
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    clean_translated_output(raw_content)
}

pub fn parse_anthropic_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = extract_error_code(err_obj);
        return Err(anyhow!(map_error_code(&code, 400)));
    }
    let arr = v
        .get("content")
        .and_then(|c| c.as_array())
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    let mut joined = String::new();
    for item in arr {
        if let Some(t) = item.get("text").and_then(|s| s.as_str()) {
            joined.push_str(t);
        }
    }
    clean_translated_output(&joined)
}

pub fn parse_gemini_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = extract_error_code(err_obj);
        return Err(anyhow!(map_error_code(&code, 400)));
    }
    let parts = v
        .get("candidates")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    let mut joined = String::new();
    for part in parts {
        if let Some(t) = part.get("text").and_then(|s| s.as_str()) {
            joined.push_str(t);
        }
    }
    clean_translated_output(&joined)
}

pub fn parse_google_gtx_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    let segs = v
        .as_array()
        .and_then(|a| a.first())
        .and_then(|s| s.as_array())
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    let mut out = String::new();
    for seg in segs {
        if let Some(t) = seg.as_array().and_then(|a| a.first()).and_then(|s| s.as_str()) {
            out.push_str(t);
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("TRANSLATE_EMPTY_RESPONSE"));
    }
    Ok(trimmed.to_string())
}

pub fn parse_google_clients5_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    let arr = v
        .as_array()
        .ok_or_else(|| anyhow!("TRANSLATE_EMPTY_RESPONSE"))?;
    let mut out = String::new();
    for item in arr {
        if let Some(s) = item.as_str() {
            out.push_str(s);
        } else if let Some(inner) = item.as_array() {
            if let Some(s) = inner.first().and_then(|x| x.as_str()) {
                out.push_str(s);
            }
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("TRANSLATE_EMPTY_RESPONSE"));
    }
    Ok(trimmed.to_string())
}

pub fn parse_mymemory_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    let status = v
        .get("responseStatus")
        .and_then(|s| s.as_i64().or_else(|| s.as_str().and_then(|x| x.parse::<i64>().ok())))
        .unwrap_or(0);
    if status != 200 {
        return Err(anyhow!("TRANSLATE_MT_FAILED"));
    }
    let txt = v
        .get("responseData")
        .and_then(|d| d.get("translatedText"))
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .trim();
    if txt.is_empty() || txt.to_ascii_uppercase().contains("MYMEMORY WARNING") {
        return Err(anyhow!("TRANSLATE_MT_FAILED"));
    }
    Ok(txt.to_string())
}

pub fn parse_models_response(format: &str, body: &str) -> Result<Vec<String>> {
    let fmt = normalize_api_format(format);
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = extract_error_code(err_obj);
        return Err(anyhow!(map_error_code(&code, 400)));
    }
    let mut raw: Vec<String> = Vec::new();
    match fmt {
        FORMAT_GEMINI => {
            if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                for item in arr {
                    let supports_gen = match item
                        .get("supportedGenerationMethods")
                        .and_then(|m| m.as_array())
                    {
                        None => true,
                        Some(methods) => methods
                            .iter()
                            .any(|x| x.as_str() == Some("generateContent")),
                    };
                    if !supports_gen {
                        continue;
                    }
                    if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                        let clean = name.trim().trim_start_matches("models/").trim();
                        if !clean.is_empty() {
                            raw.push(clean.to_string());
                        }
                    }
                }
            }
        }
        FORMAT_ANTHROPIC => {
            if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                for item in arr {
                    if let Some(id) = item.get("id").and_then(|x| x.as_str()) {
                        let clean = id.trim();
                        if !clean.is_empty() {
                            raw.push(clean.to_string());
                        }
                    }
                }
            }
        }
        _ => {
            if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
                for item in arr {
                    if let Some(id) = item.get("id").and_then(|x| x.as_str()) {
                        let clean = id.trim();
                        if !clean.is_empty() {
                            raw.push(clean.to_string());
                        }
                    }
                }
            }
            if raw.is_empty() {
                if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                    for item in arr {
                        if let Some(name) = item.get("name").and_then(|x| x.as_str()) {
                            let clean = name.trim();
                            if !clean.is_empty() {
                                raw.push(clean.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    let filtered = filter_chat_models(raw);
    if filtered.is_empty() {
        return Err(anyhow!("TRANSLATE_MODELS_EMPTY"));
    }
    Ok(filtered)
}

pub fn filter_chat_models(models: Vec<String>) -> Vec<String> {
    let mut unique = BTreeSet::new();
    for m in models {
        let trimmed = m.trim();
        if !trimmed.is_empty() {
            unique.insert(trimmed.to_string());
        }
    }
    if unique.is_empty() {
        return Vec::new();
    }
    let filtered: Vec<String> = unique
        .iter()
        .filter(|m| {
            let low = m.to_ascii_lowercase();
            !NON_CHAT_MODEL_KEYWORDS.iter().any(|kw| low.contains(kw))
        })
        .cloned()
        .collect();
    if filtered.is_empty() {
        unique.into_iter().collect()
    } else {
        filtered
    }
}

fn extract_error_code(err_obj: &serde_json::Value) -> String {
    err_obj
        .get("code")
        .and_then(|c| c.as_str().map(|s| s.to_string()).or_else(|| c.as_i64().map(|n| n.to_string())))
        .or_else(|| err_obj.get("type").and_then(|t| t.as_str().map(|s| s.to_string())))
        .unwrap_or_default()
}

pub fn map_api_error(http_status: u16, body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(err_obj) = v.get("error") {
            let code = extract_error_code(err_obj);
            return map_error_code(&code, http_status);
        }
    }
    map_error_code("", http_status)
}

fn map_error_code(code: &str, http_status: u16) -> String {
    match code {
        "1001" | "1002" | "1003" | "1004" | "authentication_error" => "TRANSLATE_AUTH_FAILED".to_string(),
        "1302" | "1303" | "1305" | "rate_limit_error" => "TRANSLATE_RATE_LIMIT".to_string(),
        _ => match http_status {
            401 | 403 => "TRANSLATE_AUTH_FAILED".to_string(),
            404 => "TRANSLATE_ENDPOINT_NOT_FOUND".to_string(),
            429 => "TRANSLATE_RATE_LIMIT".to_string(),
            _ if !code.is_empty() => format!("TRANSLATE_ERROR_{}", code),
            _ => format!("TRANSLATE_HTTP_{}", http_status),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_api_url_completes_common_bases() {
        assert_eq!(normalize_api_url("").unwrap(), DEFAULT_TRANSLATE_URL);
        assert_eq!(
            normalize_api_url("https://api.deepseek.com").unwrap(),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(
            normalize_api_url("https://api.openai.com/v1").unwrap(),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            normalize_api_url("https://open.bigmodel.cn/api/paas/v4").unwrap(),
            "https://open.bigmodel.cn/api/paas/v4/chat/completions"
        );
        assert_eq!(
            normalize_api_url("http://127.0.0.1:11434/v1/chat/completions").unwrap(),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
        assert!(normalize_api_url("ftp://example.com").is_err());
    }

    #[test]
    fn normalize_chat_and_models_urls_all_formats() {
        assert_eq!(
            normalize_models_url("openai", "https://api.openai.com/v1/chat/completions").unwrap(),
            "https://api.openai.com/v1/models"
        );
        assert_eq!(
            normalize_models_url("openai", "https://api.deepseek.com").unwrap(),
            "https://api.deepseek.com/v1/models"
        );
        assert_eq!(
            normalize_chat_url("anthropic", "https://api.anthropic.com", "claude-3-5-haiku-latest").unwrap(),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            normalize_models_url("anthropic", "https://api.anthropic.com/v1/messages").unwrap(),
            "https://api.anthropic.com/v1/models"
        );
        assert_eq!(
            normalize_chat_url("gemini", "https://generativelanguage.googleapis.com/v1beta", "models/gemini-2.0-flash").unwrap(),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent"
        );
        assert_eq!(
            normalize_models_url("gemini", "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent").unwrap(),
            "https://generativelanguage.googleapis.com/v1beta/models?pageSize=200"
        );
    }

    #[test]
    fn payload_switches_builtin_prompt_and_thinking_flag() {
        let p_zhipu = build_translate_payload(DEFAULT_TRANSLATE_URL, "glm-4.7-flash", "こんにちは", "zh");
        assert_eq!(p_zhipu["model"], "glm-4.7-flash");
        assert_eq!(p_zhipu["thinking"]["type"], "disabled");
        assert!(p_zhipu["messages"][0]["content"].as_str().unwrap().contains("简体中文"));

        let p_openai = build_translate_payload(
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "こんにちは",
            "en",
        );
        assert!(p_openai.get("thinking").is_none());
        assert!(p_openai["messages"][0]["content"].as_str().unwrap().contains("English"));

        let p_anth = build_anthropic_payload("claude-3-5-haiku-latest", "晚上好", "ja");
        assert!(p_anth["system"].as_str().unwrap().contains("日本語"));

        let p_gem = build_gemini_payload("こんにちは", "en");
        assert!(p_gem["systemInstruction"]["parts"][0]["text"].as_str().unwrap().contains("English"));
        assert_eq!(normalize_target_lang("JA"), "ja");
        assert_eq!(normalize_target_lang("jp"), "ja");
    }

    #[test]
    fn parse_google_and_mymemory_responses() {
        let gtx = r#"[[["你好，","こんにちは、",null,null,10],["今天画画。","今日はお絵描き。",null,null,10]],null,"ja"]"#;
        assert_eq!(parse_google_gtx_response(gtx).unwrap(), "你好，今天画画。");

        let c5_flat = r#"["Hello stream!"]"#;
        assert_eq!(parse_google_clients5_response(c5_flat).unwrap(), "Hello stream!");

        let c5_nested = r#"[["Hello stream!","ja"]]"#;
        assert_eq!(parse_google_clients5_response(c5_nested).unwrap(), "Hello stream!");

        let mm_ok = r#"{"responseStatus":200,"responseData":{"translatedText":"Good evening"}}"#;
        assert_eq!(parse_mymemory_response(mm_ok).unwrap(), "Good evening");

        let mm_warn = r#"{"responseStatus":200,"responseData":{"translatedText":"MYMEMORY WARNING: QUOTA EXCEEDED"}}"#;
        assert!(parse_mymemory_response(mm_warn).is_err());

        assert_eq!(detect_source_lang("こんにちは", "zh"), "ja");
        assert_eq!(detect_source_lang("晚上好", "ja"), "zh-CN");
        assert_eq!(detect_source_lang("nice drawing", "zh"), "en");
        assert_eq!(detect_source_lang("hello", "en"), "ja");
    }

    #[test]
    fn parse_ai_responses_and_model_filtering() {
        let raw = r#"{"choices":[{"message":{"content":"<think>reasoning...</think>\"你好，正在摸鱼涂鸦。\""}}]}"#;
        assert_eq!(parse_api_response(raw).unwrap(), "你好，正在摸鱼涂鸦。");

        let anth = r#"{"content":[{"type":"text","text":"「你好，辛苦了！」"}]}"#;
        assert_eq!(parse_anthropic_response(anth).unwrap(), "你好，辛苦了！");

        let gem = r#"{"candidates":[{"content":{"parts":[{"text":"Doodling "},{"text":"now."}]}}]}"#;
        assert_eq!(parse_gemini_response(gem).unwrap(), "Doodling now.");

        let oa_models = r#"{"data":[{"id":"gpt-4o-mini"},{"id":"text-embedding-3-small"},{"id":"whisper-1"},{"id":"gpt-4o-mini"},{"id":"deepseek-chat"}]}"#;
        assert_eq!(
            parse_models_response("openai", oa_models).unwrap(),
            vec!["deepseek-chat", "gpt-4o-mini"]
        );

        let gem_models = r#"{"models":[{"name":"models/gemini-2.0-flash","supportedGenerationMethods":["generateContent"]},{"name":"models/text-embedding-004","supportedGenerationMethods":["embedContent"]}]}"#;
        assert_eq!(
            parse_models_response("gemini", gem_models).unwrap(),
            vec!["gemini-2.0-flash"]
        );

        // Fallback when every model matches non-chat filter
        let all_embed = vec!["custom-embed-v1".to_string()];
        assert_eq!(filter_chat_models(all_embed), vec!["custom-embed-v1"]);
    }

    #[test]
    fn local_endpoint_and_error_mapping() {
        assert!(is_local_endpoint("http://127.0.0.1:11434/v1/chat/completions"));
        assert!(is_local_endpoint("http://localhost:1234/v1/chat/completions"));
        assert!(!is_local_endpoint("https://api.openai.com/v1/chat/completions"));

        assert_eq!(
            map_api_error(429, r#"{"error":{"code":"1305","message":"busy"}}"#),
            "TRANSLATE_RATE_LIMIT"
        );
        assert_eq!(
            map_api_error(401, r#"{"error":{"code":"1002","message":"bad token"}}"#),
            "TRANSLATE_AUTH_FAILED"
        );
        assert_eq!(map_api_error(404, ""), "TRANSLATE_ENDPOINT_NOT_FOUND");
    }
}
