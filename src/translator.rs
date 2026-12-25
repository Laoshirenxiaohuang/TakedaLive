use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

pub const DEFAULT_TRANSLATE_URL: &str = "https://open.bigmodel.cn/api/paas/v4/chat/completions";
pub const DEFAULT_TRANSLATE_MODEL: &str = "glm-4.7-flash";
const MAX_CACHE_ENTRIES: usize = 500;

pub const BUILTIN_PROMPT_ZH: &str = "你是专业且熟悉画师直播间语境的实时翻译引擎。请将用户发来的聊天室消息自然、准确地翻译成简体中文。正确理解日文/英文绘画与直播常用语（如 ラクガキ=涂鸦摸鱼、配信=直播、お疲れ様=辛苦了、草/www=好笑/哈哈、8888=鼓掌、神絵師=触手/大神画师、初見=第一次来看），保留原句语气、表情符号与人名。只输出译文，不要输出解释、前缀、拼音或多余引号。";

pub const BUILTIN_PROMPT_EN: &str = "You are a real-time translator specialized in artist livestream chatrooms. Translate the user's chat message into concise, natural English. Accurately render Japanese/Chinese drawing and streaming slang (e.g., ラクガキ=doodle/sketching, 配信=stream, お疲れ様=good work/thanks for streaming, 草/www=lol, 8888=applause, 神絵師=amazing artist, 初見=first-time viewer). Preserve tone, emoticons, and names. Output only the translation with no explanations, prefixes, or surrounding quotes.";

pub const BUILTIN_PROMPT_JA: &str = "あなたは絵師のライブ配信チャットに詳しいリアルタイム翻訳エンジンです。入力されたコメント（中国語・英語など）を、日本の配信チャットで自然で簡潔な日本語に翻訳してください。丁寧で親しみやすいトーンと顔文字・人名を保ち、説明・前置き・余計な引用符を付けず翻訳文のみを出力してください。";

pub struct ChatTranslator {
    http: Client,
    cache: Arc<RwLock<HashMap<String, String>>>,
}

impl ChatTranslator {
    pub fn new(http: Client) -> Self {
        Self {
            http,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn translate(
        &self,
        api_url: &str,
        model: &str,
        api_key: &str,
        text: &str,
        target_lang: &str,
    ) -> Result<(String, bool, String)> {
        let endpoint = normalize_api_url(api_url)?;
        let model_name = if model.trim().is_empty() {
            DEFAULT_TRANSLATE_MODEL
        } else {
            model.trim()
        };
        let key = api_key.trim();
        if key.is_empty() && !is_local_endpoint(&endpoint) {
            return Err(anyhow!("TRANSLATE_API_KEY_EMPTY"));
        }
        let cleaned = text.trim();
        if cleaned.is_empty() {
            return Err(anyhow!("TRANSLATE_EMPTY"));
        }
        let lang = normalize_target_lang(target_lang);
        let cache_key = format!("{}|{}|{}|{}", endpoint, model_name, lang, cleaned);

        if let Some(hit) = self.cache.read().await.get(&cache_key).cloned() {
            return Ok((hit, true, model_name.to_string()));
        }

        let payload = build_translate_payload(&endpoint, model_name, cleaned, lang);
        let mut attempt = 0usize;
        let max_attempts = 3usize;

        let resp_text = loop {
            attempt += 1;
            let mut req = self
                .http
                .post(&endpoint)
                .header("Content-Type", "application/json")
                .json(&payload);
            if !key.is_empty() {
                req = req.header("Authorization", format!("Bearer {}", key));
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

        let translated = parse_api_response(&resp_text)?;
        {
            let mut cache = self.cache.write().await;
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
            cache.insert(cache_key, translated.clone());
        }
        Ok((translated, false, model_name.to_string()))
    }
}

pub fn normalize_api_url(raw: &str) -> Result<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Ok(DEFAULT_TRANSLATE_URL.to_string());
    }
    let mut parsed = url::Url::parse(trimmed).map_err(|_| anyhow!("TRANSLATE_INVALID_URL"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err(anyhow!("TRANSLATE_INVALID_URL")),
    }
    let path = parsed.path().trim_end_matches('/').to_string();
    let lower = path.to_ascii_lowercase();
    if lower.ends_with("/chat/completions") {
        parsed.set_path(&path);
    } else if path.is_empty() {
        parsed.set_path("/v1/chat/completions");
    } else if lower.ends_with("/v1")
        || lower.ends_with("/v4")
        || lower.ends_with("/paas/v4")
        || lower.ends_with("/openai")
    {
        parsed.set_path(&format!("{}/chat/completions", path));
    }
    Ok(parsed.to_string())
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

pub fn build_translate_payload(
    endpoint: &str,
    model: &str,
    text: &str,
    target_lang: &str,
) -> serde_json::Value {
    let sys_prompt = match normalize_target_lang(target_lang) {
        "ja" => BUILTIN_PROMPT_JA,
        "en" => BUILTIN_PROMPT_EN,
        _ => BUILTIN_PROMPT_ZH,
    };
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

pub fn parse_api_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("TRANSLATE_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = err_obj
            .get("code")
            .and_then(|c| c.as_str().map(|s| s.to_string()).or_else(|| c.as_i64().map(|n| n.to_string())))
            .unwrap_or_default();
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

pub fn map_api_error(http_status: u16, body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(code) = v
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|c| c.as_str().map(|s| s.to_string()).or_else(|| c.as_i64().map(|n| n.to_string())))
        {
            return map_error_code(&code, http_status);
        }
    }
    map_error_code("", http_status)
}

fn map_error_code(code: &str, http_status: u16) -> String {
    match code {
        "1001" | "1002" | "1003" | "1004" => "TRANSLATE_AUTH_FAILED".to_string(),
        "1302" | "1303" | "1305" => "TRANSLATE_RATE_LIMIT".to_string(),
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

        let p_ja = build_translate_payload(
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "晚上好，画得真好看",
            "ja",
        );
        assert!(p_ja["messages"][0]["content"].as_str().unwrap().contains("日本語"));
        assert_eq!(normalize_target_lang("JA"), "ja");
        assert_eq!(normalize_target_lang("jp"), "ja");
        assert_eq!(normalize_target_lang("en"), "en");
        assert_eq!(normalize_target_lang("zh"), "zh");
    }

    #[test]
    fn parse_response_strips_think_and_quotes() {
        let raw = r#"{"choices":[{"message":{"content":"<think>reasoning...</think>\"你好，正在摸鱼涂鸦。\""}}]}"#;
        assert_eq!(parse_api_response(raw).unwrap(), "你好，正在摸鱼涂鸦。");

        let raw2 = r#"{"choices":[{"text":"Doodling right now."}]}"#;
        assert_eq!(parse_api_response(raw2).unwrap(), "Doodling right now.");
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
