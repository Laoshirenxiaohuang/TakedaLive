use anyhow::{anyhow, Context, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{client_async_tls_with_config, MaybeTlsStream, WebSocketStream};

/// Detect proxy URL from environment variables or Windows Internet Settings registry.
pub fn detect_system_proxy() -> Option<String> {
    for key in ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy", "HTTP_PROXY", "http_proxy"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(normalize_proxy_url(trimmed));
            }
        }
    }

    #[cfg(windows)]
    {
        if let Some(p) = read_windows_registry_proxy() {
            return Some(p);
        }
    }

    None
}

fn normalize_proxy_url(raw: &str) -> String {
    let s = raw.trim();
    if s.contains("://") {
        s.to_string()
    } else {
        format!("http://{}", s)
    }
}

#[cfg(windows)]
fn read_windows_registry_proxy() -> Option<String> {
    let out = crate::util::hidden_cmd("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut enabled = false;
    let mut server: Option<String> = None;

    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if parts[0].eq_ignore_ascii_case("ProxyEnable") {
                enabled = parts[2] == "0x1" || parts[2] == "1";
            } else if parts[0].eq_ignore_ascii_case("ProxyServer") {
                server = Some(parts[2..].join(" "));
            }
        }
    }

    if !enabled {
        return None;
    }

    let raw = server?;
    // Handle both "127.0.0.1:7890" and "http=127.0.0.1:7890;https=127.0.0.1:7890"
    if raw.contains('=') {
        for kv in raw.split(';') {
            if let Some(v) = kv.strip_prefix("https=").or_else(|| kv.strip_prefix("http=")) {
                if !v.trim().is_empty() {
                    return Some(normalize_proxy_url(v));
                }
            }
        }
        None
    } else if !raw.trim().is_empty() {
        Some(normalize_proxy_url(&raw))
    } else {
        None
    }
}

/// Connect a WebSocket supporting HTTP CONNECT proxy if a system/env proxy is configured.
pub async fn connect_ws_with_proxy(
    ws_url: &str,
    origin: &str,
    user_agent: &str,
    proxy_url: Option<&str>,
) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>> {
    let mut req = ws_url.into_client_request().context("构造 WS 请求失败")?;
    {
        let headers = req.headers_mut();
        if let Ok(v) = origin.parse() {
            headers.insert("Origin", v);
        }
        if let Ok(v) = user_agent.parse() {
            headers.insert("User-Agent", v);
        }
    }

    let Some(proxy_str) = proxy_url else {
        let (ws, _) = tokio_tungstenite::connect_async(req)
            .await
            .context("直连 WebSocket 失败")?;
        return Ok(ws);
    };

    let parsed_proxy = url::Url::parse(proxy_str).context("解析代理 URL 失败")?;
    let proxy_host = parsed_proxy
        .host_str()
        .ok_or_else(|| anyhow!("代理缺少 host"))?;
    let proxy_port = parsed_proxy.port_or_known_default().unwrap_or(8080);

    let parsed_target = url::Url::parse(ws_url).context("解析 WS URL 失败")?;
    let target_host = parsed_target
        .host_str()
        .ok_or_else(|| anyhow!("WS URL 缺少 host"))?;
    let is_tls = parsed_target.scheme() == "wss";
    let target_port = parsed_target
        .port_or_known_default()
        .unwrap_or(if is_tls { 443 } else { 80 });

    log_info!(
        "Connecting WS {}:{} via HTTP CONNECT proxy {}:{}",
        target_host, target_port, proxy_host, proxy_port
    );

    let mut tcp = TcpStream::connect((proxy_host, proxy_port))
        .await
        .with_context(|| format!("连接本地代理 {}:{} 失败", proxy_host, proxy_port))?;

    let connect_req = format!(
        "CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\nProxy-Connection: Keep-Alive\r\n\r\n",
        host = target_host,
        port = target_port
    );
    tcp.write_all(connect_req.as_bytes()).await?;
    tcp.flush().await?;

    let mut reader = BufReader::new(&mut tcp);
    let mut status_line = String::new();
    reader.read_line(&mut status_line).await?;
    if !status_line.contains(" 200 ") {
        return Err(anyhow!("代理 CONNECT 握手失败: {}", status_line.trim()));
    }
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).await?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
    }
    drop(reader);

    let (ws, _) = client_async_tls_with_config(req, tcp, None, None)
        .await
        .context("经由代理完成 WS/TLS 握手失败")?;
    Ok(ws)
}
