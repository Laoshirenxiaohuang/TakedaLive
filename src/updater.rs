use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::AsyncWriteExt;
use tokio::sync::{broadcast, RwLock};
use tokio::time::{Duration, Instant};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const FIXED_UPDATE_REPO: &str = "Laoshirenxiaohuang/TakedaLive";

pub fn summarize_release_notes(raw: &str) -> String {
    let mut lines = Vec::new();
    for raw_line in raw.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('>') || line.starts_with("```") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("### assets")
            || lower.starts_with("### sha")
            || lower.starts_with("## sha")
        {
            break;
        }
        if lower.contains("sha256")
            || line.starts_with("## TakedaLive")
            || line.starts_with("### Highlights")
            || line.starts_with("# ")
        {
            continue;
        }
        let cleaned = line
            .trim_start_matches('#')
            .trim()
            .trim_start_matches(['-', '*', '•'])
            .trim()
            .replace("**", "")
            .replace('`', "");
        if cleaned.is_empty() {
            continue;
        }
        // Skip lines containing long hex hashes (64-char SHA-256)
        if cleaned
            .split(|c: char| !c.is_ascii_hexdigit())
            .any(|tok| tok.len() >= 40)
        {
            continue;
        }
        lines.push(cleaned);
        if lines.len() >= 3 {
            break;
        }
    }
    lines.join("\n")
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct Sha256Hasher {
    h: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha256Hasher {
    pub fn new() -> Self {
        Self {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len += data.len() as u64;
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(h);
    }

    pub fn finalize_hex(mut self) -> String {
        let bit_len = self.total_len * 8;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            for i in self.buf_len..64 {
                self.buf[i] = 0;
            }
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        for i in self.buf_len..56 {
            self.buf[i] = 0;
        }
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = String::with_capacity(64);
        for word in self.h {
            out.push_str(&format!("{:08x}", word));
        }
        out
    }
}

#[cfg(test)]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256Hasher::new();
    h.update(data);
    h.finalize_hex()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUpdate {
    pub version: String,
    pub notes: String,
    pub published_at: Option<String>,
    pub download_url: Option<String>,
    pub release_page: Option<String>,
    pub asset_name: Option<String>,
    pub expected_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateState {
    pub current_version: String,
    pub status: String,
    pub latest_version: Option<String>,
    pub release_notes: String,
    pub published_at: Option<String>,
    pub download_url: Option<String>,
    pub release_page: Option<String>,
    pub asset_name: Option<String>,
    pub expected_sha256: Option<String>,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub progress_pct: f64,
    pub staged_path: Option<String>,
    pub message: String,
    pub checked_at: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            current_version: APP_VERSION.to_string(),
            status: "idle".to_string(),
            latest_version: None,
            release_notes: String::new(),
            published_at: None,
            download_url: None,
            release_page: None,
            asset_name: None,
            expected_sha256: None,
            downloaded_bytes: 0,
            total_bytes: 0,
            progress_pct: 0.0,
            staged_path: None,
            message: String::new(),
            checked_at: None,
        }
    }
}

#[derive(Deserialize)]
struct ManifestRoot {
    version: Option<String>,
    published_at: Option<String>,
    notes: Option<String>,
    release_page: Option<String>,
    windows: Option<ManifestTarget>,
}

#[derive(Deserialize)]
struct ManifestTarget {
    version: Option<String>,
    url: Option<String>,
    sha256: Option<String>,
    notes: Option<String>,
    asset_name: Option<String>,
    release_page: Option<String>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: Option<String>,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

fn extract_github_owner_repo(api_url: &str) -> Option<(String, String)> {
    let rest = api_url.strip_prefix("https://api.github.com/repos/")?;
    let mut parts = rest.split('/').filter(|s| !s.is_empty());
    let owner = parts.next()?.trim();
    let repo = parts.next()?.trim().trim_end_matches(".git");
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner.to_string(), repo.to_string()))
}

fn parse_github_latest_tag_json(body: &str, final_url: &str) -> Option<String> {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(tag) = val
            .get("tag_name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(tag.to_string());
        }
    }
    let marker = "/releases/tag/";
    let idx = final_url.find(marker)?;
    let tail = &final_url[idx + marker.len()..];
    let tag = tail
        .split(['?', '#', '/'])
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    Some(tag.to_string())
}

fn extract_sha256_digest(segment: &str) -> Option<String> {
    let lower = segment.to_ascii_lowercase();
    let mut offset = 0usize;
    while let Some(rel) = lower[offset..].find("sha256:") {
        let start = offset + rel + "sha256:".len();
        let bytes = segment.as_bytes();
        if start + 64 <= bytes.len()
            && bytes[start..start + 64].iter().all(|b| b.is_ascii_hexdigit())
        {
            let hex = &segment[start..start + 64];
            return Some(format!("sha256:{}", hex.to_ascii_lowercase()));
        }
        offset = start;
    }
    None
}

fn parse_github_expanded_assets_html(
    html: &str,
    owner: &str,
    repo: &str,
) -> (Vec<GitHubAsset>, Option<String>) {
    let prefix_rel_lower = format!("/{}/{}/releases/download/", owner, repo).to_ascii_lowercase();
    let prefix_abs_lower = format!("https://github.com{}", prefix_rel_lower);
    let mut assets = Vec::new();
    let mut published_at: Option<String> = None;

    for chunk in html.split("<li").skip(1) {
        let seg = chunk.split("</li>").next().unwrap_or(chunk);
        if published_at.is_none() {
            if let Some(rt_pos) = seg.find("<relative-time") {
                let rt_slice = &seg[rt_pos..];
                if let Some(dt_pos) = rt_slice.find("datetime=\"") {
                    let val_start = dt_pos + "datetime=\"".len();
                    if let Some(dt_end) = rt_slice[val_start..].find('"') {
                        let dt = rt_slice[val_start..val_start + dt_end].trim();
                        if !dt.is_empty() {
                            published_at = Some(dt.to_string());
                        }
                    }
                }
            }
        }

        let mut search_from = 0usize;
        let mut matched_url: Option<String> = None;
        while let Some(rel_href) = seg[search_from..].find("href=\"") {
            let val_start = search_from + rel_href + "href=\"".len();
            let Some(val_end_rel) = seg[val_start..].find('"') else {
                break;
            };
            let href = seg[val_start..val_start + val_end_rel].trim();
            let href_lower = href.to_ascii_lowercase();
            if href_lower.starts_with(&prefix_rel_lower) && href_lower.contains("/releases/download/") {
                matched_url = Some(format!("https://github.com{}", href));
                break;
            } else if href_lower.starts_with(&prefix_abs_lower)
                && href_lower.contains("/releases/download/")
            {
                matched_url = Some(href.to_string());
                break;
            }
            search_from = val_start + val_end_rel + 1;
        }

        let Some(dl_url) = matched_url else {
            continue;
        };
        let path_part = dl_url.split(['?', '#']).next().unwrap_or(&dl_url);
        let Some(raw_name) = path_part.rsplit('/').next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let name = urlencoding::decode(raw_name)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| raw_name.to_string());
        let digest = extract_sha256_digest(seg);
        assets.push(GitHubAsset {
            name,
            browser_download_url: dl_url,
            digest,
        });
    }

    (assets, published_at)
}

pub fn normalize_update_url(raw: &str) -> Result<(String, bool)> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(anyhow!("UPDATE_URL_EMPTY"));
    }

    if trimmed.starts_with("https://api.github.com/repos/") {
        let lower = trimmed.to_ascii_lowercase();
        if lower.ends_with("/releases/latest") {
            return Ok((trimmed.to_string(), true));
        }
        return Ok((format!("{}/releases/latest", trimmed), true));
    }

    if let Some(rest) = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
    {
        let parts: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() >= 2 {
            let owner = parts[0];
            let repo = parts[1].trim_end_matches(".git");
            if !owner.is_empty() && !repo.is_empty() {
                return Ok((
                    format!("https://api.github.com/repos/{}/{}/releases/latest", owner, repo),
                    true,
                ));
            }
        }
    }

    if !trimmed.contains("://") {
        let parts: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() == 2
            && parts
                .iter()
                .all(|p| p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
        {
            return Ok((
                format!(
                    "https://api.github.com/repos/{}/{}/releases/latest",
                    parts[0], parts[1]
                ),
                true,
            ));
        }
        return Err(anyhow!("INVALID_UPDATE_URL"));
    }

    let parsed = url::Url::parse(trimmed).map_err(|_| anyhow!("INVALID_UPDATE_URL"))?;
    match parsed.scheme() {
        "http" | "https" => Ok((parsed.to_string(), false)),
        _ => Err(anyhow!("INVALID_UPDATE_URL")),
    }
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64, Option<String>)> {
    let s = raw.trim().trim_start_matches(['v', 'V']);
    if s.is_empty() {
        return None;
    }
    let s = s.split('+').next().unwrap_or(s);
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => (c, Some(p.trim().to_string()).filter(|x| !x.is_empty())),
        None => (s, None),
    };
    let mut nums = core.split('.');
    let major = nums.next()?.parse::<u64>().ok()?;
    let minor = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch, pre))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    let Some((rmaj, rmin, rpat, rpre)) = parse_semver(remote) else {
        return false;
    };
    let Some((cmaj, cmin, cpat, cpre)) = parse_semver(current) else {
        return true;
    };
    match (rmaj, rmin, rpat).cmp(&(cmaj, cmin, cpat)) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match (rpre.as_deref(), cpre.as_deref()) {
            (None, Some(_)) => true,
            (Some(_), None) => false,
            (Some(rp), Some(cp)) => rp > cp,
            (None, None) => false,
        },
    }
}

fn normalize_sha256(raw: Option<String>) -> Option<String> {
    raw.map(|s| {
        s.trim()
            .trim_start_matches("sha256:")
            .trim_start_matches("SHA256:")
            .trim()
            .to_ascii_lowercase()
    })
    .filter(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()))
}

fn pick_windows_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    let lower_name = |a: &&GitHubAsset| a.name.to_ascii_lowercase();
    assets
        .iter()
        .find(|a| {
            let n = lower_name(&a);
            n.starts_with("takedalive") && n.ends_with(".exe")
        })
        .or_else(|| assets.iter().find(|a| lower_name(&a).ends_with(".exe")))
        .or_else(|| {
            assets.iter().find(|a| {
                let n = lower_name(&a);
                n.starts_with("tklive") && n.ends_with(".zip")
            })
        })
        .or_else(|| assets.iter().find(|a| lower_name(&a).ends_with(".zip")))
}

fn derive_asset_name(download_url: &str, explicit: Option<String>) -> String {
    let raw = explicit
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            url::Url::parse(download_url)
                .ok()
                .and_then(|u| {
                    u.path_segments()
                        .and_then(|mut s| s.next_back())
                        .map(|n| n.to_string())
                })
                .filter(|n| !n.is_empty())
        })
        .unwrap_or_else(|| "TakedaLive.exe".to_string());
    let safe: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    if safe.is_empty() || safe == "." || safe == ".." {
        "TakedaLive.exe".to_string()
    } else {
        safe
    }
}

pub fn parse_update_payload(body: &str, is_github: bool) -> Result<ParsedUpdate> {
    if is_github {
        let rel: GitHubRelease = serde_json::from_str(body).context("parse GitHub release JSON")?;
        let raw_ver = rel
            .tag_name
            .or(rel.name)
            .ok_or_else(|| anyhow!("MISSING_VERSION"))?;
        let version = raw_ver.trim().trim_start_matches(['v', 'V']).to_string();
        if version.is_empty() {
            return Err(anyhow!("MISSING_VERSION"));
        }
        let asset = pick_windows_asset(&rel.assets);
        return Ok(ParsedUpdate {
            version,
            notes: rel.body.unwrap_or_default(),
            published_at: rel.published_at,
            download_url: asset.map(|a| a.browser_download_url.clone()),
            release_page: rel.html_url,
            asset_name: asset.map(|a| derive_asset_name(&a.browser_download_url, Some(a.name.clone()))),
            expected_sha256: normalize_sha256(asset.and_then(|a| a.digest.clone())),
        });
    }

    let manifest: ManifestRoot = serde_json::from_str(body).context("parse update manifest JSON")?;
    let win = manifest.windows;
    let raw_ver = win
        .as_ref()
        .and_then(|w| w.version.clone())
        .or(manifest.version)
        .ok_or_else(|| anyhow!("MISSING_VERSION"))?;
    let version = raw_ver.trim().trim_start_matches(['v', 'V']).to_string();
    if version.is_empty() {
        return Err(anyhow!("MISSING_VERSION"));
    }
    let download_url = win
        .as_ref()
        .and_then(|w| w.url.clone())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let asset_name = download_url
        .as_deref()
        .map(|u| derive_asset_name(u, win.as_ref().and_then(|w| w.asset_name.clone())));
    let notes = win
        .as_ref()
        .and_then(|w| w.notes.clone())
        .or(manifest.notes)
        .unwrap_or_default();
    let release_page = win
        .as_ref()
        .and_then(|w| w.release_page.clone())
        .or(manifest.release_page);
    let expected_sha256 = normalize_sha256(win.and_then(|w| w.sha256));

    Ok(ParsedUpdate {
        version,
        notes,
        published_at: manifest.published_at,
        download_url,
        release_page,
        asset_name,
        expected_sha256,
    })
}

pub struct UpdateManager {
    pub state: Arc<RwLock<UpdateState>>,
    cancel_flag: Arc<AtomicBool>,
    base_dir: PathBuf,
    http: Client,
    stream_http: Client,
    event_tx: broadcast::Sender<serde_json::Value>,
}

impl UpdateManager {
    pub fn new(
        base_dir: PathBuf,
        http: Client,
        stream_http: Client,
        event_tx: broadcast::Sender<serde_json::Value>,
    ) -> Self {
        Self {
            state: Arc::new(RwLock::new(UpdateState::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            base_dir,
            http,
            stream_http,
            event_tx,
        }
    }

    pub fn cleanup_stale_staging(&self) {
        let staging = self.base_dir.join("_update_staging");
        if staging.exists() {
            let _ = std::fs::remove_dir_all(&staging);
        }
        if let Ok(exe) = std::env::current_exe() {
            let bak = exe.with_extension("exe.bak");
            if bak.is_file() {
                let _ = std::fs::remove_file(&bak);
            }
        }
    }

    pub async fn get_state(&self) -> UpdateState {
        self.state.read().await.clone()
    }

    async fn emit_state(&self, st: &UpdateState) {
        let _ = self.event_tx.send(serde_json::json!({
            "type": "update_state",
            "data": st
        }));
    }

    pub async fn check_now(&self, raw_url: &str) -> UpdateState {
        let trimmed = raw_url.trim();
        if trimmed.is_empty() {
            let mut st = self.state.write().await;
            st.status = "unconfigured".to_string();
            st.message = "UPDATE_URL_EMPTY".to_string();
            st.checked_at = Some(crate::util::now_hms());
            let snap = st.clone();
            drop(st);
            self.emit_state(&snap).await;
            return snap;
        }

        let (norm_url, is_github) = match normalize_update_url(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let mut st = self.state.write().await;
                st.status = "error".to_string();
                st.message = e.to_string();
                st.checked_at = Some(crate::util::now_hms());
                let snap = st.clone();
                drop(st);
                self.emit_state(&snap).await;
                return snap;
            }
        };

        {
            let mut st = self.state.write().await;
            st.status = "checking".to_string();
            st.message.clear();
            st.progress_pct = 0.0;
            st.downloaded_bytes = 0;
            st.total_bytes = 0;
            st.staged_path = None;
            let snap = st.clone();
            drop(st);
            self.emit_state(&snap).await;
        }

        let mut req = self
            .http
            .get(&norm_url)
            .header("User-Agent", format!("TakedaLive/{}", APP_VERSION));
        if is_github {
            req = req.header("Accept", "application/vnd.github+json");
        }

        let mut primary_rate_limited = false;
        let primary_res = match req.send().await {
            Ok(resp) if resp.status().is_success() => resp
                .text()
                .await
                .map_err(|e| anyhow!(e))
                .and_then(|b| parse_update_payload(&b, is_github)),
            Ok(resp) => {
                let code = resp.status().as_u16();
                let rl_zero = resp
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.trim() == "0")
                    .unwrap_or(false);
                if code == 403 || code == 429 || rl_zero {
                    primary_rate_limited = true;
                    Err(anyhow!("UPDATE_RATE_LIMIT"))
                } else {
                    Err(anyhow!("HTTP_{}", code))
                }
            }
            Err(e) => Err(anyhow!(e)),
        };

        let parsed = match primary_res {
            Ok(p) => Ok(p),
            Err(primary_err) => {
                if is_github {
                    if let Some((owner, repo)) = extract_github_owner_repo(&norm_url) {
                        log_warn!(
                            "Primary GitHub API update check failed ({}), falling back to web release endpoints",
                            primary_err
                        );
                        match self.fetch_github_web_fallback(&owner, &repo).await {
                            Ok(fb) => Ok(fb),
                            Err(fb_err) => {
                                let fb_msg = fb_err.to_string();
                                if primary_rate_limited
                                    && (fb_msg.contains("HTTP_403")
                                        || fb_msg.contains("HTTP_429")
                                        || fb_msg.contains("UPDATE_RATE_LIMIT"))
                                {
                                    Err(anyhow!("UPDATE_RATE_LIMIT"))
                                } else {
                                    Err(fb_err)
                                }
                            }
                        }
                    } else {
                        Err(primary_err)
                    }
                } else {
                    Err(primary_err)
                }
            }
        };

        let parsed = match parsed {
            Ok(p) => p,
            Err(e) => {
                let mut st = self.state.write().await;
                st.status = "error".to_string();
                st.message = e.to_string();
                st.checked_at = Some(crate::util::now_hms());
                let snap = st.clone();
                drop(st);
                self.emit_state(&snap).await;
                return snap;
            }
        };

        let newer = is_newer_version(&parsed.version, APP_VERSION);
        let mut st = self.state.write().await;
        st.latest_version = Some(parsed.version.clone());
        st.release_notes = summarize_release_notes(&parsed.notes);
        st.published_at = parsed.published_at;
        st.download_url = parsed.download_url;
        st.release_page = parsed.release_page;
        st.asset_name = parsed.asset_name;
        st.expected_sha256 = parsed.expected_sha256;
        st.checked_at = Some(crate::util::now_hms());
        st.downloaded_bytes = 0;
        st.total_bytes = 0;
        st.progress_pct = 0.0;
        st.staged_path = None;
        if newer {
            st.status = "available".to_string();
            st.message = format!("v{}", parsed.version);
        } else {
            st.status = "up_to_date".to_string();
            st.message.clear();
        }
        let snap = st.clone();
        drop(st);
        self.emit_state(&snap).await;
        snap
    }

    async fn fetch_github_web_fallback(&self, owner: &str, repo: &str) -> Result<ParsedUpdate> {
        let latest_url = format!("https://github.com/{}/{}/releases/latest", owner, repo);
        let resp = self
            .http
            .get(&latest_url)
            .header("User-Agent", format!("TakedaLive/{}", APP_VERSION))
            .header("Accept", "application/json")
            .send()
            .await
            .context("github web releases/latest")?;
        if !resp.status().is_success() {
            return Err(anyhow!("HTTP_{}", resp.status().as_u16()));
        }
        let final_url = resp.url().to_string();
        let body = resp.text().await.context("read releases/latest body")?;
        let raw_tag = parse_github_latest_tag_json(&body, &final_url)
            .ok_or_else(|| anyhow!("MISSING_VERSION"))?;
        let version = raw_tag.trim().trim_start_matches(['v', 'V']).to_string();
        if version.is_empty() {
            return Err(anyhow!("MISSING_VERSION"));
        }
        let release_page = format!(
            "https://github.com/{}/{}/releases/tag/{}",
            owner, repo, raw_tag
        );

        let assets_url = format!(
            "https://github.com/{}/{}/releases/expanded_assets/{}",
            owner, repo, raw_tag
        );
        let mut download_url = None;
        let mut asset_name = None;
        let mut expected_sha256 = None;
        let mut published_at = None;
        if let Ok(a_resp) = self
            .http
            .get(&assets_url)
            .header("User-Agent", format!("TakedaLive/{}", APP_VERSION))
            .header("Accept", "text/html")
            .send()
            .await
        {
            if a_resp.status().is_success() {
                if let Ok(html) = a_resp.text().await {
                    let (assets, pub_at) = parse_github_expanded_assets_html(&html, owner, repo);
                    published_at = pub_at;
                    if let Some(asset) = pick_windows_asset(&assets) {
                        download_url = Some(asset.browser_download_url.clone());
                        asset_name = Some(derive_asset_name(
                            &asset.browser_download_url,
                            Some(asset.name.clone()),
                        ));
                        expected_sha256 = normalize_sha256(asset.digest.clone());
                    }
                }
            }
        }

        Ok(ParsedUpdate {
            version,
            notes: String::new(),
            published_at,
            download_url,
            release_page: Some(release_page),
            asset_name,
            expected_sha256,
        })
    }

    pub fn cancel_download(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub async fn download_update(&self) -> Result<UpdateState> {
        let (dl_url, asset_name, expected_sha, latest_ver) = {
            let st = self.state.read().await;
            if st.status == "downloading" {
                return Err(anyhow!("UPDATE_ALREADY_DOWNLOADING"));
            }
            let url = st
                .download_url
                .clone()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow!("UPDATE_NO_ASSET"))?;
            let name = derive_asset_name(&url, st.asset_name.clone());
            (url, name, st.expected_sha256.clone(), st.latest_version.clone())
        };

        self.cancel_flag.store(false, Ordering::Relaxed);
        let staging_dir = self.base_dir.join("_update_staging");
        let _ = std::fs::remove_dir_all(&staging_dir);
        tokio::fs::create_dir_all(&staging_dir)
            .await
            .context("create _update_staging")?;
        let target_path = staging_dir.join(&asset_name);

        {
            let mut st = self.state.write().await;
            st.status = "downloading".to_string();
            st.downloaded_bytes = 0;
            st.total_bytes = 0;
            st.progress_pct = 0.0;
            st.staged_path = None;
            st.message.clear();
            let snap = st.clone();
            drop(st);
            self.emit_state(&snap).await;
        }

        let resp = match self
            .stream_http
            .get(&dl_url)
            .header("User-Agent", format!("TakedaLive/{}", APP_VERSION))
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                let msg = format!("HTTP_{}", r.status().as_u16());
                self.set_error(&msg).await;
                return Err(anyhow!(msg));
            }
            Err(e) => {
                let msg = e.to_string();
                self.set_error(&msg).await;
                return Err(e.into());
            }
        };

        let total = resp.content_length().unwrap_or(0);
        {
            let mut st = self.state.write().await;
            st.total_bytes = total;
        }

        let mut file = match tokio::fs::File::create(&target_path).await {
            Ok(f) => f,
            Err(e) => {
                let msg = e.to_string();
                self.set_error(&msg).await;
                return Err(e.into());
            }
        };

        let mut hasher = Sha256Hasher::new();
        let mut head_bytes = Vec::with_capacity(4);
        let mut downloaded: u64 = 0;
        let mut last_emit = Instant::now();
        let mut stream = resp.bytes_stream();

        while let Some(chunk_res) = stream.next().await {
            if self.cancel_flag.load(Ordering::Relaxed) {
                drop(file);
                let _ = tokio::fs::remove_file(&target_path).await;
                let mut st = self.state.write().await;
                st.status = if latest_ver.is_some() {
                    "available".to_string()
                } else {
                    "idle".to_string()
                };
                st.downloaded_bytes = 0;
                st.progress_pct = 0.0;
                st.message = "UPDATE_CANCELLED".to_string();
                let snap = st.clone();
                drop(st);
                self.emit_state(&snap).await;
                return Ok(snap);
            }

            let chunk = match chunk_res {
                Ok(c) => c,
                Err(e) => {
                    drop(file);
                    let _ = tokio::fs::remove_file(&target_path).await;
                    let msg = e.to_string();
                    self.set_error(&msg).await;
                    return Err(e.into());
                }
            };

            if head_bytes.len() < 4 {
                let take = (4 - head_bytes.len()).min(chunk.len());
                head_bytes.extend_from_slice(&chunk[..take]);
            }
            hasher.update(&chunk);
            if let Err(e) = file.write_all(&chunk).await {
                drop(file);
                let _ = tokio::fs::remove_file(&target_path).await;
                let msg = e.to_string();
                self.set_error(&msg).await;
                return Err(e.into());
            }
            downloaded += chunk.len() as u64;

            if last_emit.elapsed() >= Duration::from_millis(200) {
                last_emit = Instant::now();
                let pct = if total > 0 {
                    ((downloaded as f64 / total as f64) * 100.0).min(100.0)
                } else {
                    0.0
                };
                let mut st = self.state.write().await;
                st.downloaded_bytes = downloaded;
                st.total_bytes = total;
                st.progress_pct = pct;
                let snap = st.clone();
                drop(st);
                self.emit_state(&snap).await;
            }
        }

        if let Err(e) = file.flush().await {
            let msg = e.to_string();
            self.set_error(&msg).await;
            return Err(e.into());
        }
        drop(file);

        let lower_name = asset_name.to_ascii_lowercase();
        if lower_name.ends_with(".exe") && !head_bytes.starts_with(b"MZ") {
            let _ = tokio::fs::remove_file(&target_path).await;
            self.set_error("UPDATE_INVALID_EXE").await;
            return Err(anyhow!("UPDATE_INVALID_EXE"));
        }
        if lower_name.ends_with(".zip") && !head_bytes.starts_with(b"PK\x03\x04") {
            let _ = tokio::fs::remove_file(&target_path).await;
            self.set_error("UPDATE_INVALID_ZIP").await;
            return Err(anyhow!("UPDATE_INVALID_ZIP"));
        }

        let actual_sha = hasher.finalize_hex();
        if let Some(exp) = expected_sha {
            if !actual_sha.eq_ignore_ascii_case(&exp) {
                let _ = tokio::fs::remove_file(&target_path).await;
                self.set_error("UPDATE_SHA256_MISMATCH").await;
                return Err(anyhow!("UPDATE_SHA256_MISMATCH"));
            }
        }

        log_info!(
            "Update downloaded & verified: {} ({} B, sha256={})",
            target_path.display(),
            downloaded,
            actual_sha
        );

        let mut st = self.state.write().await;
        st.status = "ready_to_apply".to_string();
        st.downloaded_bytes = downloaded;
        st.total_bytes = if total > 0 { total } else { downloaded };
        st.progress_pct = 100.0;
        st.staged_path = Some(target_path.to_string_lossy().to_string());
        st.message.clear();
        let snap = st.clone();
        drop(st);
        self.emit_state(&snap).await;
        Ok(snap)
    }

    async fn set_error(&self, msg: &str) {
        let mut st = self.state.write().await;
        st.status = "error".to_string();
        st.message = msg.to_string();
        let snap = st.clone();
        drop(st);
        self.emit_state(&snap).await;
    }

    pub async fn spawn_apply_and_exit(&self) -> Result<()> {
        let staged = {
            let st = self.state.read().await;
            st.staged_path
                .clone()
                .ok_or_else(|| anyhow!("UPDATE_NOT_READY"))?
        };
        let staged_path = PathBuf::from(&staged);
        let staging_dir = self.base_dir.join("_update_staging");
        let canon_staging = std::fs::canonicalize(&staging_dir)
            .map_err(|_| anyhow!("UPDATE_STAGING_MISSING"))?;
        let canon_staged = std::fs::canonicalize(&staged_path)
            .map_err(|_| anyhow!("UPDATE_STAGED_FILE_MISSING"))?;
        if !canon_staged.starts_with(&canon_staging) || !canon_staged.is_file() {
            return Err(anyhow!("UPDATE_INVALID_STAGED_PATH"));
        }

        let target_exe = std::env::current_exe().context("resolve current_exe")?;
        let target_dir = target_exe
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.base_dir.clone());
        let old_pid = std::process::id();
        let script_path = staging_dir.join("apply_update.ps1");
        let ps_escape = |p: &Path| p.to_string_lossy().replace('\'', "''");

        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$OldPid = {old_pid}
$Staged = '{staged}'
$TargetExe = '{target_exe}'
$TargetDir = '{target_dir}'
$StagingDir = '{staging_dir}'

for ($i = 0; $i -lt 40; $i++) {{
    $p = Get-Process -Id $OldPid -ErrorAction SilentlyContinue
    if (-not $p) {{ break }}
    Start-Sleep -Milliseconds 500
}}

try {{
    if ($Staged.ToLower().EndsWith('.zip')) {{
        $extractDir = Join-Path $StagingDir 'extracted'
        if (Test-Path $extractDir) {{ Remove-Item -Recurse -Force $extractDir }}
        Expand-Archive -LiteralPath $Staged -DestinationPath $extractDir -Force
        $newExe = Get-ChildItem -Path $extractDir -Filter 'TakedaLive.exe' -Recurse -File | Select-Object -First 1
        if (-not $newExe) {{
            $newExe = Get-ChildItem -Path $extractDir -Filter '*.exe' -Recurse -File | Select-Object -First 1
        }}
        if ($newExe) {{
            $srcRoot = $newExe.DirectoryName
            $bak = "$TargetExe.bak"
            if (Test-Path $TargetExe) {{ Copy-Item -LiteralPath $TargetExe -Destination $bak -Force }}
            try {{
                Copy-Item -LiteralPath $newExe.FullName -Destination $TargetExe -Force
                if (Test-Path $bak) {{ Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue }}
            }} catch {{
                if (Test-Path $bak) {{ Copy-Item -LiteralPath $bak -Destination $TargetExe -Force -ErrorAction SilentlyContinue }}
                throw
            }}
            foreach ($rel in @('WebView2Loader.dll', 'README.txt', 'assets\ui-font.woff2')) {{
                $src = Join-Path $srcRoot $rel
                if (Test-Path $src) {{
                    $dst = Join-Path $TargetDir $rel
                    $dstParent = Split-Path -Parent $dst
                    if (-not (Test-Path $dstParent)) {{ New-Item -ItemType Directory -Path $dstParent -Force | Out-Null }}
                    Copy-Item -LiteralPath $src -Destination $dst -Force
                }}
            }}
        }}
    }} else {{
        $bak = "$TargetExe.bak"
        if (Test-Path $TargetExe) {{ Copy-Item -LiteralPath $TargetExe -Destination $bak -Force }}
        $ok = $false
        for ($i = 0; $i -lt 10; $i++) {{
            try {{
                Copy-Item -LiteralPath $Staged -Destination $TargetExe -Force
                $ok = $true
                break
            }} catch {{
                Start-Sleep -Milliseconds 500
            }}
        }}
        if ($ok) {{
            if (Test-Path $bak) {{ Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue }}
        }} else {{
            if (Test-Path $bak) {{ Copy-Item -LiteralPath $bak -Destination $TargetExe -Force -ErrorAction SilentlyContinue }}
        }}
    }}
}} finally {{
    if (Test-Path $TargetExe) {{
        Start-Process -FilePath $TargetExe -WorkingDirectory $TargetDir | Out-Null
    }}
    Start-Sleep -Milliseconds 800
    Remove-Item -LiteralPath $StagingDir -Recurse -Force -ErrorAction SilentlyContinue
}}
"#,
            old_pid = old_pid,
            staged = ps_escape(&canon_staged),
            target_exe = ps_escape(&target_exe),
            target_dir = ps_escape(&target_dir),
            staging_dir = ps_escape(&staging_dir),
        );

        tokio::fs::write(&script_path, script.as_bytes())
            .await
            .context("write apply_update.ps1")?;

        crate::util::hidden_cmd("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &script_path.to_string_lossy(),
            ])
            .spawn()
            .context("spawn apply_update.ps1")?;

        let mut st = self.state.write().await;
        st.status = "applying".to_string();
        st.message.clear();
        let snap = st.clone();
        drop(st);
        self.emit_state(&snap).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(
            sha256_hex(long),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn semver_comparison_cases() {
        assert!(is_newer_version("1.2.0", "1.1.0"));
        assert!(is_newer_version("v2.0.0", "1.9.9"));
        assert!(is_newer_version("1.1.1", "1.1.0"));
        assert!(is_newer_version("1.2.0", "1.2.0-beta.1"));
        assert!(!is_newer_version("1.1.0", "1.1.0"));
        assert!(!is_newer_version("1.0.9", "1.1.0"));
        assert!(!is_newer_version("1.2.0-alpha.1", "1.2.0"));
        assert!(is_newer_version("1.2.0-beta.2", "1.2.0-beta.1"));
    }

    #[test]
    fn normalize_update_url_cases() {
        let (u, gh) = normalize_update_url("owner/takedalive").unwrap();
        assert!(gh);
        assert_eq!(u, "https://api.github.com/repos/owner/takedalive/releases/latest");

        let (u2, gh2) = normalize_update_url("https://github.com/foo/bar/").unwrap();
        assert!(gh2);
        assert_eq!(u2, "https://api.github.com/repos/foo/bar/releases/latest");

        let (u3, gh3) = normalize_update_url("https://api.github.com/repos/foo/bar/releases/latest").unwrap();
        assert!(gh3);
        assert_eq!(u3, "https://api.github.com/repos/foo/bar/releases/latest");

        let (u4, gh4) = normalize_update_url("http://127.0.0.1:9000/update.json").unwrap();
        assert!(!gh4);
        assert_eq!(u4, "http://127.0.0.1:9000/update.json");

        assert!(normalize_update_url("   ").is_err());
        assert!(normalize_update_url("ftp://example.com/a.json").is_err());
    }

    #[test]
    fn parse_manifest_json_windows() {
        let body = r#"{
            "version": "1.2.0",
            "published_at": "2026-12-24",
            "notes": "Global notes",
            "windows": {
                "url": "https://cdn.example.com/TakedaLive-1.2.0.exe",
                "sha256": "SHA256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "notes": "Win notes"
            }
        }"#;
        let parsed = parse_update_payload(body, false).unwrap();
        assert_eq!(parsed.version, "1.2.0");
        assert_eq!(parsed.notes, "Win notes");
        assert_eq!(parsed.asset_name.as_deref(), Some("TakedaLive-1.2.0.exe"));
        assert_eq!(
            parsed.expected_sha256.as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
    }

    #[test]
    fn parse_github_release_windows() {
        let body = r#"{
            "tag_name": "v1.3.0",
            "body": "Changelog line",
            "published_at": "2026-12-25T00:00:00Z",
            "html_url": "https://github.com/o/r/releases/tag/v1.3.0",
            "assets": [
                { "name": "TakedaLive-Android.apk", "browser_download_url": "https://example.com/a.apk" },
                { "name": "TKLive-win.zip", "browser_download_url": "https://example.com/TKLive-win.zip" },
                { "name": "TakedaLive.exe", "browser_download_url": "https://example.com/TakedaLive.exe", "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" }
            ]
        }"#;
        let parsed = parse_update_payload(body, true).unwrap();
        assert_eq!(parsed.version, "1.3.0");
        assert_eq!(parsed.asset_name.as_deref(), Some("TakedaLive.exe"));
        assert_eq!(parsed.download_url.as_deref(), Some("https://example.com/TakedaLive.exe"));
        assert_eq!(
            parsed.expected_sha256.as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
    }

    #[test]
    fn summarize_release_notes_strips_sha_and_boilerplate() {
        let raw = r#"
## TakedaLive v1.2.0

### Highlights
- **Fix**: Android language-switch crash resolved
- **UI**: Compact offline card and clean icon buttons

### Assets & SHA-256
- `TKLive-v1.2.0-win64.zip` — `5A105154D0ECB503096E68AF468C073B761C7FB076849FED186F1B47B8DBA524`
> First-time Windows users: extract zip
"#;
        let out = summarize_release_notes(raw);
        assert!(out.contains("Android language-switch crash resolved"));
        assert!(out.contains("Compact offline card"));
        assert!(!out.contains("5A105154D0ECB503096E68"));
        assert!(!out.contains("First-time"));
        assert!(!out.contains("**"));
    }

    #[test]
    fn extract_github_owner_repo_cases() {
        assert_eq!(
            extract_github_owner_repo(
                "https://api.github.com/repos/Laoshirenxiaohuang/TakedaLive/releases/latest"
            ),
            Some(("Laoshirenxiaohuang".to_string(), "TakedaLive".to_string()))
        );
        assert_eq!(
            extract_github_owner_repo("https://api.github.com/repos/foo/bar.git/releases/latest"),
            Some(("foo".to_string(), "bar".to_string()))
        );
        assert_eq!(
            extract_github_owner_repo("https://example.com/update.json"),
            None
        );
    }

    #[test]
    fn parse_github_latest_tag_json_and_url_fallback() {
        assert_eq!(
            parse_github_latest_tag_json(
                r#"{"id":499778376,"tag_name":"v1.5.0"}"#,
                "https://github.com/o/r/releases/tag/v1.4.9"
            ),
            Some("v1.5.0".to_string())
        );
        assert_eq!(
            parse_github_latest_tag_json(
                "not json",
                "https://github.com/o/r/releases/tag/v1.5.0?foo=bar"
            ),
            Some("v1.5.0".to_string())
        );
        assert_eq!(
            parse_github_latest_tag_json("{}", "https://github.com/o/r/releases"),
            None
        );
    }

    #[test]
    fn parse_github_expanded_assets_html_ignores_source_zip_and_extracts_sha256() {
        let html = r#"
<div class="Box">
  <ul>
    <li class="Box-row">
      <a href="/Laoshirenxiaohuang/TakedaLive/releases/download/v1.5.0/TakedaLive-Android.apk" rel="nofollow">
        <span>TakedaLive-Android.apk</span>
      </a>
      <span class="Truncate-text">sha256:4cfe6d04d2d3c226dc5db896625002673ce1910107704cfc6220857138b1cca1</span>
      <relative-time datetime="2026-12-27T16:50:07Z">2026-12-27T16:50:07Z</relative-time>
    </li>
    <li class="Box-row">
      <a href="/Laoshirenxiaohuang/TakedaLive/releases/download/v1.5.0/TKLive-v1.5.0-win64.zip" rel="nofollow">
        <span>TKLive-v1.5.0-win64.zip</span>
      </a>
      <span class="Truncate-text">sha256:fefade523752587f673c0650a8c32d584c3069a202b1629445efe2258daa0485</span>
      <relative-time datetime="2026-12-27T16:50:08Z">2026-12-27T16:50:08Z</relative-time>
    </li>
    <li class="Box-row">
      <a href="/Laoshirenxiaohuang/TakedaLive/archive/refs/tags/v1.5.0.zip" rel="nofollow">
        <span>Source code</span> (zip)
      </a>
    </li>
  </ul>
</div>
"#;
        let (assets, pub_at) =
            parse_github_expanded_assets_html(html, "Laoshirenxiaohuang", "TakedaLive");
        assert_eq!(assets.len(), 2);
        assert_eq!(pub_at.as_deref(), Some("2026-12-27T16:50:07Z"));
        let win = pick_windows_asset(&assets).unwrap();
        assert_eq!(win.name, "TKLive-v1.5.0-win64.zip");
        assert_eq!(
            win.browser_download_url,
            "https://github.com/Laoshirenxiaohuang/TakedaLive/releases/download/v1.5.0/TKLive-v1.5.0-win64.zip"
        );
        assert_eq!(
            win.digest.as_deref(),
            Some("sha256:fefade523752587f673c0650a8c32d584c3069a202b1629445efe2258daa0485")
        );
    }
}
