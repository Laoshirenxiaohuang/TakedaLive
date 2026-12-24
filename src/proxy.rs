use anyhow::{anyhow, Context, Result};
use std::sync::{Arc, RwLock};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{client_async_tls_with_config, MaybeTlsStream, WebSocketStream};

/// Thread-safe dynamically refreshed system proxy holder shared by reqwest, WS chat, and FFmpeg.
#[derive(Clone)]
pub struct DynamicProxy {
    inner: Arc<RwLock<Option<String>>>,
}

impl DynamicProxy {
    pub fn new(initial: Option<String>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(initial)),
        }
    }

    pub fn get(&self) -> Option<String> {
        self.inner.read().ok().and_then(|g| g.clone())
    }

    pub fn refresh(&self) -> Option<String> {
        let latest = detect_system_proxy();
        let mut changed = false;
        if let Ok(mut g) = self.inner.write() {
            if *g != latest {
                *g = latest.clone();
                changed = true;
            }
        }
        if changed {
            match &latest {
                Some(p) => log_info!("System proxy updated: {}", p),
                None => log_info!("System proxy cleared (direct connection)"),
            }
        }
        latest
    }
}

/// Detect proxy URL from environment variables or Windows Internet Settings registry.
pub fn detect_system_proxy() -> Option<String> {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ] {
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

pub fn normalize_proxy_url(raw: &str) -> String {
    let s = raw.trim();
    if s.contains("://") {
        s.to_string()
    } else {
        format!("http://{}", s)
    }
}

pub fn parse_registry_proxy_server(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    // Handle both "127.0.0.1:7890" and "http=127.0.0.1:7890;https=127.0.0.1:7890;socks=127.0.0.1:7891"
    if s.contains('=') {
        let mut http_opt: Option<String> = None;
        let mut https_opt: Option<String> = None;
        let mut socks_opt: Option<String> = None;
        for kv in s.split(';') {
            let kv = kv.trim();
            if let Some(v) = kv.strip_prefix("https=") {
                if !v.trim().is_empty() {
                    https_opt = Some(normalize_proxy_url(v));
                }
            } else if let Some(v) = kv.strip_prefix("http=") {
                if !v.trim().is_empty() {
                    http_opt = Some(normalize_proxy_url(v));
                }
            } else if let Some(v) = kv.strip_prefix("socks=").or_else(|| kv.strip_prefix("socks5=")) {
                let vt = v.trim();
                if !vt.is_empty() {
                    let url = if vt.contains("://") {
                        vt.to_string()
                    } else {
                        format!("socks5://{}", vt)
                    };
                    socks_opt = Some(url);
                }
            }
        }
        https_opt.or(http_opt).or(socks_opt)
    } else {
        Some(normalize_proxy_url(s))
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

    parse_registry_proxy_server(&server?)
}

fn build_socks5_connect_packet(host: &str, port: u16) -> Result<Vec<u8>> {
    let host_bytes = host.as_bytes();
    if host_bytes.is_empty() || host_bytes.len() > 255 {
        return Err(anyhow!("SOCKS5 目标域名长度无效"));
    }
    let mut pkt = Vec::with_capacity(7 + host_bytes.len());
    pkt.push(0x05); // VER
    pkt.push(0x01); // CMD = CONNECT
    pkt.push(0x00); // RSV
    pkt.push(0x03); // ATYP = DOMAINNAME
    pkt.push(host_bytes.len() as u8);
    pkt.extend_from_slice(host_bytes);
    pkt.extend_from_slice(&port.to_be_bytes());
    Ok(pkt)
}

async fn socks5_handshake(
    tcp: &mut TcpStream,
    target_host: &str,
    target_port: u16,
    username: Option<&str>,
    password: Option<&str>,
) -> Result<()> {
    let has_auth = username.is_some();
    if has_auth {
        tcp.write_all(&[0x05, 0x02, 0x00, 0x02]).await?;
    } else {
        tcp.write_all(&[0x05, 0x01, 0x00]).await?;
    }
    tcp.flush().await?;

    let mut method_resp = [0u8; 2];
    tcp.read_exact(&mut method_resp).await?;
    if method_resp[0] != 0x05 {
        return Err(anyhow!("SOCKS5 协议版本不匹配"));
    }
    match method_resp[1] {
        0x00 => {}
        0x02 => {
            let u = username.unwrap_or("").as_bytes();
            let p = password.unwrap_or("").as_bytes();
            if u.len() > 255 || p.len() > 255 {
                return Err(anyhow!("SOCKS5 认证信息过长"));
            }
            let mut auth = Vec::with_capacity(3 + u.len() + p.len());
            auth.push(0x01);
            auth.push(u.len() as u8);
            auth.extend_from_slice(u);
            auth.push(p.len() as u8);
            auth.extend_from_slice(p);
            tcp.write_all(&auth).await?;
            tcp.flush().await?;
            let mut auth_resp = [0u8; 2];
            tcp.read_exact(&mut auth_resp).await?;
            if auth_resp[1] != 0x00 {
                return Err(anyhow!("SOCKS5 用户名/密码认证失败"));
            }
        }
        other => return Err(anyhow!("SOCKS5 不支持的认证方式: 0x{:02x}", other)),
    }

    let req = build_socks5_connect_packet(target_host, target_port)?;
    tcp.write_all(&req).await?;
    tcp.flush().await?;

    let mut hdr = [0u8; 4];
    tcp.read_exact(&mut hdr).await?;
    if hdr[0] != 0x05 || hdr[1] != 0x00 {
        return Err(anyhow!("SOCKS5 CONNECT 失败，状态码: 0x{:02x}", hdr[1]));
    }
    match hdr[3] {
        0x01 => {
            let mut skip = [0u8; 6]; // IPv4 (4) + port (2)
            tcp.read_exact(&mut skip).await?;
        }
        0x04 => {
            let mut skip = [0u8; 18]; // IPv6 (16) + port (2)
            tcp.read_exact(&mut skip).await?;
        }
        0x03 => {
            let mut len_buf = [0u8; 1];
            tcp.read_exact(&mut len_buf).await?;
            let mut skip = vec![0u8; len_buf[0] as usize + 2];
            tcp.read_exact(&mut skip).await?;
        }
        other => return Err(anyhow!("SOCKS5 未知地址类型: 0x{:02x}", other)),
    }
    Ok(())
}

/// Connect a WebSocket supporting HTTP CONNECT and SOCKS5 proxies if configured.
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
    let proxy_scheme = parsed_proxy.scheme().to_ascii_lowercase();
    let proxy_host = parsed_proxy
        .host_str()
        .ok_or_else(|| anyhow!("代理缺少 host"))?;
    let default_port = if proxy_scheme.starts_with("socks") { 1080 } else { 8080 };
    let proxy_port = parsed_proxy.port_or_known_default().unwrap_or(default_port);

    let parsed_target = url::Url::parse(ws_url).context("解析 WS URL 失败")?;
    let target_host = parsed_target
        .host_str()
        .ok_or_else(|| anyhow!("WS URL 缺少 host"))?;
    let is_tls = parsed_target.scheme() == "wss";
    let target_port = parsed_target
        .port_or_known_default()
        .unwrap_or(if is_tls { 443 } else { 80 });

    let mut tcp = TcpStream::connect((proxy_host, proxy_port))
        .await
        .with_context(|| format!("连接本地代理 {}:{} 失败", proxy_host, proxy_port))?;

    if proxy_scheme == "socks5" || proxy_scheme == "socks5h" {
        log_info!(
            "Connecting WS {}:{} via SOCKS5 proxy {}:{}",
            target_host, target_port, proxy_host, proxy_port
        );
        let user = (!parsed_proxy.username().is_empty()).then_some(parsed_proxy.username());
        let pass = parsed_proxy.password();
        socks5_handshake(&mut tcp, target_host, target_port, user, pass).await?;
    } else {
        log_info!(
            "Connecting WS {}:{} via HTTP CONNECT proxy {}:{}",
            target_host, target_port, proxy_host, proxy_port
        );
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
    }

    let (ws, _) = client_async_tls_with_config(req, tcp, None, None)
        .await
        .context("经由代理完成 WS/TLS 握手失败")?;
    Ok(ws)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_registry_proxy_supports_http_https_and_socks() {
        assert_eq!(
            parse_registry_proxy_server("127.0.0.1:7890"),
            Some("http://127.0.0.1:7890".into())
        );
        assert_eq!(
            parse_registry_proxy_server("http=127.0.0.1:7890;https=127.0.0.1:7891"),
            Some("http://127.0.0.1:7891".into())
        );
        assert_eq!(
            parse_registry_proxy_server("socks=127.0.0.1:1080"),
            Some("socks5://127.0.0.1:1080".into())
        );
        assert_eq!(parse_registry_proxy_server("   "), None);
    }

    #[test]
    fn socks5_connect_packet_encoding() {
        let pkt = build_socks5_connect_packet("example.com", 443).unwrap();
        assert_eq!(&pkt[0..5], &[0x05, 0x01, 0x00, 0x03, 11]);
        assert_eq!(&pkt[5..16], b"example.com");
        assert_eq!(&pkt[16..18], &443u16.to_be_bytes());
    }
}
