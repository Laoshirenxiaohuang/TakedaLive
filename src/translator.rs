use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};

pub const ZHIPU_ENDPOINT: &str = "https://open.bigmodel.cn/api/paas/v4/chat/completions";
pub const ZHIPU_MODEL: &str = "glm-4.7-flash";
const MAX_CACHE_ENTRIES: usize = 500;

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
        api_key: &str,
        text: &str,
        target_lang: &str,
    ) -> Result<(String, bool)> {
        let key = api_key.trim();
        if key.is_empty() {
            return Err(anyhow!("ZHIPU_API_KEY_EMPTY"));
        }
        let cleaned = text.trim();
        if cleaned.is_empty() {
            return Err(anyhow!("TRANSLATE_EMPTY"));
        }
        let lang = if target_lang.eq_ignore_ascii_case("en") {
            "en"
        } else {
            "zh"
        };
        let cache_key = format!("{}|{}", lang, cleaned);

        if let Some(hit) = self.cache.read().await.get(&cache_key).cloned() {
            return Ok((hit, true));
        }

        let payload = build_translate_payload(cleaned, lang);
        let mut attempt = 0usize;
        let max_attempts = 3usize;

        let resp_text = loop {
            attempt += 1;
            let resp = self
                .http
                .post(ZHIPU_ENDPOINT)
                .header("Authorization", format!("Bearer {}", key))
                .header("Content-Type", "application/json")
                .json(&payload)
                .send()
                .await;

            match resp {
                Ok(r) => {
                    let status = r.status().as_u16();
                    let body = r.text().await.unwrap_or_default();
                    if (200..300).contains(&status) {
                        break body;
                    }
                    let mapped = map_zhipu_error(status, &body);
                    if matches!(status, 429 | 500 | 502 | 503 | 504) && attempt < max_attempts {
                        let backoff_ms = if attempt == 1 { 800 } else { 1600 };
                        log_warn!(
                            "Zhipu translate HTTP {} ({}), retry {}/{} in {}ms",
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
                            "Zhipu translate network error ({}), retry {}/{} in {}ms",
                            e, attempt, max_attempts, backoff_ms
                        );
                        sleep(Duration::from_millis(backoff_ms)).await;
                        continue;
                    }
                    return Err(anyhow!("ZHIPU_NETWORK_ERROR:{}", e));
                }
            }
        };

        let translated = parse_zhipu_response(&resp_text)?;
        {
            let mut cache = self.cache.write().await;
            if cache.len() >= MAX_CACHE_ENTRIES {
                cache.clear();
            }
            cache.insert(cache_key, translated.clone());
        }
        Ok((translated, false))
    }
}

pub fn build_translate_payload(text: &str, target_lang: &str) -> serde_json::Value {
    let sys_prompt = if target_lang.eq_ignore_ascii_case("en") {
        "Translate the livestream chat message into concise, natural English. Output only the translation with no explanation or quotes."
    } else {
        "请将以下直播聊天室消息自然、准确地翻译成简体中文，仅输出译文，不要解释，也不要添加引号。"
    };
    json!({
        "model": ZHIPU_MODEL,
        "messages": [
            { "role": "system", "content": sys_prompt },
            { "role": "user", "content": text }
        ],
        "thinking": { "type": "disabled" },
        "temperature": 0.2,
        "max_tokens": 256
    })
}

pub fn parse_zhipu_response(body: &str) -> Result<String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("ZHIPU_BAD_JSON:{}", e))?;
    if let Some(err_obj) = v.get("error") {
        let code = err_obj.get("code").and_then(|c| c.as_str()).unwrap_or("");
        return Err(anyhow!(map_zhipu_code(code, 400)));
    }
    let content = v
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|item| item.get("message"))
        .and_then(|msg| msg.get("content"))
        .and_then(|s| s.as_str())
        .ok_or_else(|| anyhow!("ZHIPU_EMPTY_RESPONSE"))?;
    let trimmed = content.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| trimmed.strip_prefix('「').and_then(|s| s.strip_suffix('」')))
        .unwrap_or(trimmed)
        .trim();
    if unquoted.is_empty() {
        return Err(anyhow!("ZHIPU_EMPTY_RESPONSE"));
    }
    Ok(unquoted.to_string())
}

pub fn map_zhipu_error(http_status: u16, body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(code) = v
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|c| c.as_str().map(|s| s.to_string()).or_else(|| c.as_i64().map(|n| n.to_string())))
        {
            return map_zhipu_code(&code, http_status);
        }
    }
    map_zhipu_code("", http_status)
}

fn map_zhipu_code(code: &str, http_status: u16) -> String {
    match code {
        "1001" | "1002" | "1003" | "1004" => "ZHIPU_AUTH_FAILED".to_string(),
        "1302" | "1303" | "1305" => "ZHIPU_RATE_LIMIT".to_string(),
        _ => match http_status {
            401 | 403 => "ZHIPU_AUTH_FAILED".to_string(),
            429 => "ZHIPU_RATE_LIMIT".to_string(),
            _ if !code.is_empty() => format!("ZHIPU_ERROR_{}", code),
            _ => format!("ZHIPU_HTTP_{}", http_status),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_disables_thinking_and_targets_language() {
        let p_zh = build_translate_payload("こんにちは", "zh");
        assert_eq!(p_zh["model"], "glm-4.7-flash");
        assert_eq!(p_zh["thinking"]["type"], "disabled");
        assert!(p_zh["messages"][0]["content"].as_str().unwrap().contains("简体中文"));

        let p_en = build_translate_payload("こんにちは", "en");
        assert!(p_en["messages"][0]["content"].as_str().unwrap().contains("English"));
    }

    #[test]
    fn parse_response_extracts_and_unquotes() {
        let raw = r#"{"choices":[{"message":{"content":"\"你好，正在摸鱼涂鸦。\""}}]}"#;
        assert_eq!(parse_zhipu_response(raw).unwrap(), "你好，正在摸鱼涂鸦。");

        let raw2 = r#"{"choices":[{"message":{"content":"Doodling right now."}}]}"#;
        assert_eq!(parse_zhipu_response(raw2).unwrap(), "Doodling right now.");
    }

    #[test]
    fn error_code_mapping_handles_rate_limit_and_auth() {
        assert_eq!(
            map_zhipu_error(429, r#"{"error":{"code":"1305","message":"busy"}}"#),
            "ZHIPU_RATE_LIMIT"
        );
        assert_eq!(
            map_zhipu_error(401, r#"{"error":{"code":"1002","message":"bad token"}}"#),
            "ZHIPU_AUTH_FAILED"
        );
        assert_eq!(map_zhipu_error(403, ""), "ZHIPU_AUTH_FAILED");
        assert_eq!(map_zhipu_error(429, ""), "ZHIPU_RATE_LIMIT");
    }
}
