use anyhow::{Context, Result};
use bytes::Bytes;
use futures_util::future::join_all;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::{Notify, RwLock, Semaphore};
use url::Url;

pub const EDGE_AUTO: &str = "auto";
pub const KNOWN_EDGES: &[&str] = &[
    "edge1-us-losangeles",
    "edge1-us-newyork",
    "edge1-us-miami",
    "edge1-us-dallas",
    "edge1-eu-west",
];
const EDGE_CACHE_TTL: Duration = Duration::from_secs(300);
const SEG_CACHE_MAX_ENTRIES: usize = 8;
const SEG_CACHE_TTL: Duration = Duration::from_secs(30);
const SEG_CACHE_MAX_BYTES: usize = 8 * 1024 * 1024;
const SEG_PREFETCH_CONCURRENCY: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeProbeResult {
    pub edge: String,
    pub ok: bool,
    pub latency_ms: Option<u64>,
    pub speed_kbps: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PicartoStatus {
    pub channel: String,
    pub online: bool,
    pub streaming: bool,
    pub title: String,
    pub viewers: u64,
    pub followers: u64,
    pub avatar: Option<String>,
    pub thumbnail: Option<String>,
    pub last_live: Option<String>,
    pub adult: bool,
    pub hls_url: Option<String>,
    pub mp4_url: Option<String>,
    pub ws_mp4_url: Option<String>,
    pub stream_name: Option<String>,
    pub edge_origin: Option<String>,
    pub edge_latency_ms: Option<u64>,
    pub edge_speed_kbps: Option<u64>,
    pub video_bitrate_kbps: Option<u64>,
    pub video_info: Option<String>,
    pub checked_at: String,
}

#[derive(Debug, Deserialize)]
struct PtvInternDetail {
    channel: Option<PtvInternChannel>,
    #[serde(rename = "getLoadBalancerUrl")]
    load_balancer: Option<PtvLoadBalancer>,
    #[serde(rename = "getMultiStreams")]
    multi_streams: Option<PtvMultiStreams>,
}

#[derive(Debug, Deserialize)]
struct PtvInternChannel {
    name: Option<String>,
    online: Option<bool>,
    streaming: Option<bool>,
    title: Option<String>,
    viewers: Option<u64>,
    followers_count: Option<u64>,
    avatar: Option<String>,
    adult: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct PtvLoadBalancer {
    url: Option<String>,
    origin: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PtvMultiStreams {
    streams: Option<Vec<PtvStreamEntry>>,
}

#[derive(Debug, Deserialize)]
struct PtvStreamEntry {
    name: Option<String>,
    online: Option<bool>,
    streaming: Option<bool>,
    stream_name: Option<String>,
    thumbnail_image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PicartoV1Channel {
    name: Option<String>,
    online: Option<bool>,
    title: Option<String>,
    viewers: Option<u64>,
    followers: Option<u64>,
    avatar: Option<String>,
    adult: Option<bool>,
    last_live: Option<String>,
    thumbnails: Option<PicartoV1Thumbs>,
}

#[derive(Debug, Deserialize)]
struct PicartoV1Thumbs {
    web_large: Option<String>,
    web: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MistJson {
    source: Option<Vec<MistSource>>,
    meta: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct MistSource {
    #[serde(rename = "type")]
    mime: Option<String>,
    url: Option<String>,
}

static EDGE_CACHE: OnceLock<Mutex<HashMap<String, (String, u64, Option<u64>, Instant)>>> = OnceLock::new();

fn edge_cache() -> &'static Mutex<HashMap<String, (String, u64, Option<u64>, Instant)>> {
    EDGE_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn clear_edge_cache() {
    if let Ok(mut g) = edge_cache().lock() {
        g.clear();
    }
}

pub fn normalize_edge(raw: &str) -> String {
    let mut s = raw.trim().to_ascii_lowercase();
    if let Some(stripped) = s.strip_prefix("https://") {
        s = stripped.to_string();
    } else if let Some(stripped) = s.strip_prefix("http://") {
        s = stripped.to_string();
    }
    if let Some(host) = s.split('/').next() {
        s = host.to_string();
    }
    if let Some(prefix) = s.strip_suffix(".picarto.tv") {
        s = prefix.to_string();
    }
    if KNOWN_EDGES.contains(&s.as_str()) {
        s
    } else {
        EDGE_AUTO.to_string()
    }
}

pub fn edge_base_url(edge: &str) -> String {
    format!("https://{}.picarto.tv", edge)
}

pub fn ws_mp4_fallback_url(base_http: &str, encoded_name: &str) -> String {
    let ws_base = base_http
        .trim_end_matches('/')
        .replacen("https://", "wss://", 1)
        .replacen("http://", "ws://", 1);
    format!("{}/stream/{}.mp4", ws_base, encoded_name)
}

async fn fetch_mist_json(
    client: &Client,
    edge_base: &str,
    stream_name: &str,
    timeout: Duration,
) -> Option<(MistJson, u64)> {
    let json_url = format!("{}/stream/json_{}.js", edge_base.trim_end_matches('/'), stream_name);
    let started = Instant::now();
    let resp = client
        .get(&json_url)
        .timeout(timeout)
        .header("Referer", "https://picarto.tv/")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let latency = started.elapsed().as_millis() as u64;
    let mist = resp.json::<MistJson>().await.ok()?;
    let has_sources = mist
        .source
        .as_ref()
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    if !has_sources {
        return None;
    }
    Some((mist, latency))
}

pub fn sort_edge_probe_results(results: &mut [EdgeProbeResult]) {
    results.sort_by_key(|r| match (r.ok, r.speed_kbps, r.latency_ms) {
        (true, sp, ms) => (0u8, std::cmp::Reverse(sp.unwrap_or(0)), ms.unwrap_or(u64::MAX)),
        _ => (1u8, std::cmp::Reverse(0), u64::MAX),
    });
}

async fn measure_edge_throughput_kbps(
    client: &Client,
    edge_base: &str,
    stream_name: &str,
    mist: &MistJson,
    max_time: Duration,
) -> Option<u64> {
    use futures_util::StreamExt;
    let deadline = Instant::now() + max_time;
    let hls_url = mist
        .source
        .as_ref()
        .and_then(|sources| {
            sources.iter().find_map(|s| {
                if s.mime.as_deref().unwrap_or("").contains("mpegurl") {
                    s.url.clone()
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| {
            format!(
                "{}/stream/hls/{}/index.m3u8",
                edge_base.trim_end_matches('/'),
                urlencoding::encode(stream_name)
            )
        });

    let playlist_body = tokio::time::timeout(
        Duration::from_secs(2),
        client
            .get(&hls_url)
            .header("Referer", "https://picarto.tv/")
            .send(),
    )
    .await
    .ok()?
    .ok()?
    .text()
    .await
    .ok()?;

    let mut media_url = hls_url.clone();
    let mut media_body = playlist_body.clone();
    if extract_segment_urls(&media_url, &media_body, 1).is_empty() {
        let base = Url::parse(&hls_url).ok()?;
        let sub_rel = playlist_body
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .last()?;
        let sub_url = base.join(sub_rel).ok()?;
        media_url = sub_url.to_string();
        if Instant::now() >= deadline {
            return None;
        }
        media_body = tokio::time::timeout(
            Duration::from_secs(2),
            client
                .get(&media_url)
                .header("Referer", "https://picarto.tv/")
                .send(),
        )
        .await
        .ok()?
        .ok()?
        .text()
        .await
        .ok()?;
    }

    let seg_url = extract_segment_urls(&media_url, &media_body, 1).into_iter().next()?;
    let rem = deadline.saturating_duration_since(Instant::now());
    if rem < Duration::from_millis(250) {
        return None;
    }
    let started = Instant::now();
    let resp = tokio::time::timeout(
        rem,
        client
            .get(&seg_url)
            .header("Referer", "https://picarto.tv/")
            .send(),
    )
    .await
    .ok()?
    .ok()?;
    if !resp.status().is_success() {
        return None;
    }

    let mut stream = resp.bytes_stream();
    let mut total_bytes: usize = 0;
    const TARGET_BYTES: usize = 256 * 1024;
    while total_bytes < TARGET_BYTES {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match tokio::time::timeout(left, stream.next()).await {
            Ok(Some(Ok(chunk))) => total_bytes += chunk.len(),
            _ => break,
        }
    }

    let elapsed = started.elapsed();
    if total_bytes >= 16 * 1024 && elapsed >= Duration::from_millis(50) {
        let kbps = (total_bytes as f64 / elapsed.as_secs_f64() / 1024.0).round() as u64;
        Some(kbps)
    } else {
        None
    }
}

pub async fn probe_edges(client: &Client, stream_name: &str) -> Vec<EdgeProbeResult> {
    let futs = KNOWN_EDGES.iter().map(|edge| {
        let client = client.clone();
        let edge_str = (*edge).to_string();
        let sname = stream_name.to_string();
        async move {
            let base = edge_base_url(&edge_str);
            match fetch_mist_json(&client, &base, &sname, Duration::from_secs(4)).await {
                Some((mist, ms)) => {
                    let speed_kbps = measure_edge_throughput_kbps(
                        &client,
                        &base,
                        &sname,
                        &mist,
                        Duration::from_millis(2500),
                    )
                    .await;
                    EdgeProbeResult {
                        edge: edge_str,
                        ok: true,
                        latency_ms: Some(ms),
                        speed_kbps,
                    }
                }
                None => EdgeProbeResult {
                    edge: edge_str,
                    ok: false,
                    latency_ms: None,
                    speed_kbps: None,
                },
            }
        }
    });
    let mut results = join_all(futs).await;
    sort_edge_probe_results(&mut results);
    results
}

fn apply_mist_json(status: &mut PicartoStatus, mist: MistJson) {
    if let Some(sources) = mist.source {
        for src in sources {
            let mime = src.mime.as_deref().unwrap_or("");
            let Some(u) = src.url else { continue };
            if mime == "ws/video/mp4" && status.ws_mp4_url.is_none() {
                status.ws_mp4_url = Some(u);
            } else if mime.contains("mpegurl") && status.hls_url.is_none() {
                status.hls_url = Some(u);
            } else if mime == "html5/video/mp4" && status.mp4_url.is_none() {
                status.mp4_url = Some(u);
            }
        }
    }
    if let Some(meta) = mist.meta {
        if let Some(tracks) = meta.get("tracks").and_then(|t| t.as_object()) {
            let mut parts = Vec::new();
            let mut total_bps: u64 = 0;
            for (_k, v) in tracks {
                let ttype = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
                if ttype == "video" || ttype == "audio" {
                    total_bps = total_bps.saturating_add(v.get("bps").and_then(|x| x.as_u64()).unwrap_or(0));
                }
                if ttype == "video" {
                    let w = v.get("width").and_then(|x| x.as_u64()).unwrap_or(0);
                    let h = v.get("height").and_then(|x| x.as_u64()).unwrap_or(0);
                    let fpks = v.get("fpks").and_then(|x| x.as_u64()).unwrap_or(0);
                    let codec = v.get("codec").and_then(|x| x.as_str()).unwrap_or("H264");
                    if w > 0 && h > 0 {
                        let fps = fpks as f64 / 1000.0;
                        parts.push(format!("{} {}x{} {:.0}fps", codec, w, h, fps));
                    }
                } else if ttype == "audio" {
                    let codec = v.get("codec").and_then(|x| x.as_str()).unwrap_or("AAC");
                    let rate = v.get("rate").and_then(|x| x.as_u64()).unwrap_or(48000);
                    parts.push(format!("{} {}Hz", codec, rate));
                }
            }
            if !parts.is_empty() {
                status.video_info = Some(parts.join(" / "));
            }
            if total_bps > 0 {
                status.video_bitrate_kbps = Some((total_bps + 512) / 1024);
            }
        }
    }
}

pub async fn fetch_picarto_status(
    client: &Client,
    channel: &str,
    preferred_edge: &str,
) -> Result<PicartoStatus> {
    let channel = channel.trim();
    let checked_at = crate::util::now_hms();

    // Primary endpoint: ptvintern.picarto.tv gives load balancer edge + MistServer stream_name
    let intern_url = format!(
        "https://ptvintern.picarto.tv/api/channel/detail/{}",
        urlencoding::encode(channel)
    );
    let intern_resp = client
        .get(&intern_url)
        .header("Referer", "https://picarto.tv/")
        .send()
        .await;

    let mut status = PicartoStatus {
        channel: channel.to_string(),
        online: false,
        streaming: false,
        title: String::new(),
        viewers: 0,
        followers: 0,
        avatar: None,
        thumbnail: None,
        last_live: None,
        adult: false,
        hls_url: None,
        mp4_url: None,
        ws_mp4_url: None,
        stream_name: None,
        edge_origin: None,
        edge_latency_ms: None,
        edge_speed_kbps: None,
        video_bitrate_kbps: None,
        video_info: None,
        checked_at: checked_at.clone(),
    };

    let mut lb_base: Option<String> = None;

    if let Ok(resp) = intern_resp {
        if resp.status().is_success() {
            if let Ok(detail) = resp.json::<PtvInternDetail>().await {
                if let Some(ch) = detail.channel {
                    status.channel = ch.name.unwrap_or_else(|| channel.to_string());
                    status.online = ch.online.unwrap_or(false);
                    status.streaming = ch.streaming.unwrap_or(status.online);
                    status.title = ch.title.unwrap_or_default();
                    status.viewers = ch.viewers.unwrap_or(0);
                    status.followers = ch.followers_count.unwrap_or(0);
                    status.avatar = ch.avatar;
                    status.adult = ch.adult.unwrap_or(false);
                }
                if let Some(lb) = detail.load_balancer {
                    status.edge_origin = lb.origin;
                    if let Some(u) = lb.url {
                        lb_base = Some(u.replace("http://", "https://").trim_end_matches('/').to_string());
                    }
                }
                if let Some(ms) = detail.multi_streams {
                    if let Some(streams) = ms.streams {
                        let matched = streams
                            .iter()
                            .find(|s| {
                                s.name
                                    .as_deref()
                                    .map(|n| n.eq_ignore_ascii_case(channel))
                                    .unwrap_or(false)
                            })
                            .or_else(|| streams.first());
                        if let Some(s) = matched {
                            status.stream_name = s.stream_name.clone();
                            status.thumbnail = s.thumbnail_image.clone();
                            if s.online.unwrap_or(false) || s.streaming.unwrap_or(false) {
                                status.online = true;
                                status.streaming = true;
                            }
                        }
                    }
                }
            }
        }
    }

    // Secondary v1 API for last_live / thumbnail / fallback when ptvintern is incomplete
    let v1_url = format!(
        "https://api.picarto.tv/api/v1/channel/name/{}",
        urlencoding::encode(channel)
    );
    if let Ok(resp) = client.get(&v1_url).send().await {
        if resp.status().is_success() {
            if let Ok(v1) = resp.json::<PicartoV1Channel>().await {
                if status.title.is_empty() {
                    status.title = v1.title.unwrap_or_default();
                }
                if !status.online && v1.online.unwrap_or(false) {
                    status.online = true;
                    status.streaming = true;
                }
                if status.viewers == 0 {
                    status.viewers = v1.viewers.unwrap_or(0);
                }
                if status.followers == 0 {
                    status.followers = v1.followers.unwrap_or(0);
                }
                if status.avatar.is_none() {
                    status.avatar = v1.avatar;
                }
                if status.thumbnail.is_none() {
                    if let Some(t) = v1.thumbnails {
                        status.thumbnail = t.web_large.or(t.web);
                    }
                }
                status.last_live = v1.last_live;
                status.adult = status.adult || v1.adult.unwrap_or(false);
                if let Some(n) = v1.name {
                    status.channel = n;
                }
            }
        }
    }

    // Resolve MistServer stream sources when online
    if status.online || status.streaming {
        let default_lb = lb_base.unwrap_or_else(|| "https://edge1-us-losangeles.picarto.tv".to_string());
        let stream_name = status
            .stream_name
            .clone()
            .unwrap_or_else(|| format!("golive+{}", status.channel));
        let encoded_name = urlencoding::encode(&stream_name);
        let pref = normalize_edge(preferred_edge);
        let ch_key = status.channel.to_ascii_lowercase();

        let mut chosen_base = default_lb.clone();
        let mut chosen_mist: Option<MistJson> = None;

        if pref != EDGE_AUTO {
            let pref_base = edge_base_url(&pref);
            if let Some((mist, ms)) =
                fetch_mist_json(client, &pref_base, &stream_name, Duration::from_secs(4)).await
            {
                chosen_base = pref_base;
                status.edge_origin = Some(pref.clone());
                status.edge_latency_ms = Some(ms);
                chosen_mist = Some(mist);
            } else if let Some((mist, ms)) =
                fetch_mist_json(client, &default_lb, &stream_name, Duration::from_secs(4)).await
            {
                status.edge_latency_ms = Some(ms);
                chosen_mist = Some(mist);
            }
        } else {
            let cached_edge = edge_cache().lock().ok().and_then(|g| {
                g.get(&ch_key).and_then(|(edge, ms, sp, at)| {
                    if at.elapsed() < EDGE_CACHE_TTL {
                        Some((edge.clone(), *ms, *sp))
                    } else {
                        None
                    }
                })
            });

            if let Some((edge, cached_ms, cached_sp)) = cached_edge {
                let cbase = edge_base_url(&edge);
                if let Some((mist, ms)) =
                    fetch_mist_json(client, &cbase, &stream_name, Duration::from_secs(4)).await
                {
                    chosen_base = cbase;
                    status.edge_origin = Some(edge.clone());
                    status.edge_latency_ms = Some(ms);
                    status.edge_speed_kbps = cached_sp;
                    chosen_mist = Some(mist);
                    if let Ok(mut g) = edge_cache().lock() {
                        g.insert(ch_key.clone(), (edge, ms.min(cached_ms.saturating_add(500)), cached_sp, Instant::now()));
                    }
                }
            }

            if chosen_mist.is_none() {
                let mut candidates: Vec<String> = KNOWN_EDGES.iter().map(|s| (*s).to_string()).collect();
                if let Some(ref origin) = status.edge_origin {
                    let norm = normalize_edge(origin);
                    if norm != EDGE_AUTO && !candidates.contains(&norm) {
                        candidates.push(norm);
                    }
                }
                let futs = candidates.into_iter().map(|edge| {
                    let c = client.clone();
                    let sname = stream_name.clone();
                    async move {
                        let base = edge_base_url(&edge);
                        fetch_mist_json(&c, &base, &sname, Duration::from_millis(3500))
                            .await
                            .map(|(mist, ms)| (edge, base, mist, ms))
                    }
                });
                let mut responders: Vec<_> = join_all(futs).await.into_iter().flatten().collect();
                responders.sort_by_key(|(_, _, _, ms)| *ms);
                let top_k: Vec<_> = responders.into_iter().take(3).collect();
                let sp_futs = top_k.into_iter().map(|(edge, base, mist, ms)| {
                    let c = client.clone();
                    let sname = stream_name.clone();
                    async move {
                        let speed = measure_edge_throughput_kbps(
                            &c,
                            &base,
                            &sname,
                            &mist,
                            Duration::from_millis(1800),
                        )
                        .await;
                        (edge, base, mist, ms, speed)
                    }
                });
                let best = join_all(sp_futs)
                    .await
                    .into_iter()
                    .min_by_key(|(_, _, _, ms, sp)| (std::cmp::Reverse(sp.unwrap_or(0)), *ms));
                if let Some((edge, base, mist, ms, sp)) = best {
                    log_info!(
                        "Auto-selected fastest Picarto edge for {}: {} ({}ms, {:?} KB/s)",
                        status.channel,
                        edge,
                        ms,
                        sp
                    );
                    chosen_base = base;
                    status.edge_origin = Some(edge.clone());
                    status.edge_latency_ms = Some(ms);
                    status.edge_speed_kbps = sp;
                    chosen_mist = Some(mist);
                    if let Ok(mut g) = edge_cache().lock() {
                        g.insert(ch_key, (edge, ms, sp, Instant::now()));
                    }
                } else if let Some((mist, ms)) =
                    fetch_mist_json(client, &default_lb, &stream_name, Duration::from_secs(4)).await
                {
                    status.edge_latency_ms = Some(ms);
                    chosen_mist = Some(mist);
                }
            }
        }

        if let Some(mist) = chosen_mist {
            apply_mist_json(&mut status, mist);
        }

        // Direct fallback URLs if json_*.js didn't list them
        if status.ws_mp4_url.is_none() {
            status.ws_mp4_url = Some(ws_mp4_fallback_url(&chosen_base, &encoded_name));
        }
        if status.hls_url.is_none() {
            status.hls_url = Some(format!("{}/stream/hls/{}/index.m3u8", chosen_base, encoded_name));
        }
        if status.mp4_url.is_none() {
            status.mp4_url = Some(format!("{}/stream/{}.mp4", chosen_base, encoded_name));
        }
    }

    Ok(status)
}

/// Extract the last `max_tail` non-playlist media segment URLs from an m3u8 body.
pub fn extract_segment_urls(base_url: &str, m3u8_body: &str, max_tail: usize) -> Vec<String> {
    if max_tail == 0 {
        return Vec::new();
    }
    let Ok(base) = Url::parse(base_url) else {
        return Vec::new();
    };
    let mut segs = Vec::new();
    for line in m3u8_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Ok(abs) = base.join(trimmed) {
            if !abs.path().to_ascii_lowercase().ends_with(".m3u8") {
                segs.push(abs.to_string());
            }
        }
    }
    let skip = segs.len().saturating_sub(max_tail);
    segs.into_iter().skip(skip).collect()
}

struct CachedSegment {
    data: Bytes,
    content_type: String,
    stored_at: Instant,
}

/// Concurrent in-memory ring cache for HLS segments (reduces cross-ocean single-connection stalls).
pub struct SegmentPrefetchCache {
    entries: RwLock<HashMap<String, CachedSegment>>,
    in_flight: Mutex<HashMap<String, Arc<Notify>>>,
    sem: Arc<Semaphore>,
}

impl SegmentPrefetchCache {
    pub fn new() -> Self {
        Self {
            entries: RwLock::new(HashMap::new()),
            in_flight: Mutex::new(HashMap::new()),
            sem: Arc::new(Semaphore::new(SEG_PREFETCH_CONCURRENCY)),
        }
    }

    pub async fn get(&self, url: &str) -> Option<(Bytes, String)> {
        let g = self.entries.read().await;
        g.get(url).and_then(|e| {
            if e.stored_at.elapsed() < SEG_CACHE_TTL {
                Some((e.data.clone(), e.content_type.clone()))
            } else {
                None
            }
        })
    }

    pub async fn put(&self, url: String, data: Bytes, content_type: String) {
        if data.len() > SEG_CACHE_MAX_BYTES {
            return;
        }
        let mut g = self.entries.write().await;
        g.retain(|_, v| v.stored_at.elapsed() < SEG_CACHE_TTL);
        while g.len() >= SEG_CACHE_MAX_ENTRIES {
            let oldest_key = g
                .iter()
                .min_by_key(|(_, v)| v.stored_at)
                .map(|(k, _)| k.clone());
            if let Some(k) = oldest_key {
                g.remove(&k);
            } else {
                break;
            }
        }
        g.insert(
            url,
            CachedSegment {
                data,
                content_type,
                stored_at: Instant::now(),
            },
        );
    }

    pub async fn get_or_await_inflight(
        &self,
        url: &str,
        wait_timeout: Duration,
    ) -> Option<(Bytes, String)> {
        if let Some(hit) = self.get(url).await {
            return Some(hit);
        }
        let notify = self
            .in_flight
            .lock()
            .ok()
            .and_then(|g| g.get(url).cloned());
        if let Some(n) = notify {
            let _ = tokio::time::timeout(wait_timeout, n.notified()).await;
            return self.get(url).await;
        }
        None
    }

    pub fn prefetch_many(self: &Arc<Self>, client: Client, urls: Vec<String>) {
        for url in urls {
            let cache = self.clone();
            let client = client.clone();
            tokio::spawn(async move {
                if cache.get(&url).await.is_some() {
                    return;
                }
                let notify = {
                    let Ok(mut g) = cache.in_flight.lock() else {
                        return;
                    };
                    if g.contains_key(&url) {
                        return;
                    }
                    let n = Arc::new(Notify::new());
                    g.insert(url.clone(), n.clone());
                    n
                };

                let _permit = match cache.sem.clone().acquire_owned().await {
                    Ok(p) => p,
                    Err(_) => {
                        if let Ok(mut g) = cache.in_flight.lock() {
                            g.remove(&url);
                        }
                        notify.notify_waiters();
                        return;
                    }
                };

                if let Ok(resp) = client
                    .get(&url)
                    .timeout(Duration::from_secs(10))
                    .header("Referer", "https://picarto.tv/")
                    .send()
                    .await
                {
                    if resp.status().is_success() {
                        let ct = resp
                            .headers()
                            .get(reqwest::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("video/mp2t")
                            .to_string();
                        if let Ok(bytes) = resp.bytes().await {
                            if !bytes.is_empty() && bytes.len() <= SEG_CACHE_MAX_BYTES {
                                cache.put(url.clone(), bytes, ct).await;
                            }
                        }
                    }
                }

                if let Ok(mut g) = cache.in_flight.lock() {
                    g.remove(&url);
                }
                notify.notify_waiters();
            });
        }
    }
}

/// Rewrite an HLS m3u8 playlist so that every sub-playlist and media segment routes through
/// our local proxy `/api/stream/proxy?url=...` (avoids all browser CORS issues).
pub fn rewrite_m3u8(base_url: &str, body: &str) -> Result<String> {
    let base = Url::parse(base_url).context("无效的 m3u8 URL")?;
    let mut out = String::with_capacity(body.len() + 512);

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            out.push('\n');
            continue;
        }
        if trimmed.starts_with('#') {
            if let Some(rewritten) = rewrite_tag_uri(&base, trimmed) {
                out.push_str(&rewritten);
            } else {
                out.push_str(trimmed);
            }
            out.push('\n');
        } else {
            match base.join(trimmed) {
                Ok(abs) => {
                    let endpoint = if abs.path().ends_with(".m3u8") {
                        "/api/stream/m3u8?url="
                    } else {
                        "/api/stream/proxy?url="
                    };
                    out.push_str(endpoint);
                    out.push_str(&urlencoding::encode(abs.as_str()));
                    out.push('\n');
                }
                Err(_) => {
                    out.push_str(trimmed);
                    out.push('\n');
                }
            }
        }
    }
    Ok(out)
}

fn rewrite_tag_uri(base: &Url, line: &str) -> Option<String> {
    let marker = "URI=\"";
    let start = line.find(marker)?;
    let rest = &line[start + marker.len()..];
    let end = rest.find('"')?;
    let uri = &rest[..end];
    let abs = base.join(uri).ok()?;
    let endpoint = if abs.path().ends_with(".m3u8") {
        "/api/stream/m3u8?url="
    } else {
        "/api/stream/proxy?url="
    };
    let proxied = format!("{}{}", endpoint, urlencoding::encode(abs.as_str()));
    Some(format!(
        "{}{}{}{}",
        &line[..start + marker.len()],
        proxied,
        "\"",
        &rest[end + 1..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_edge_accepts_known_and_strips_host() {
        assert_eq!(normalize_edge("auto"), "auto");
        assert_eq!(normalize_edge("edge1-us-newyork"), "edge1-us-newyork");
        assert_eq!(normalize_edge("https://edge1-eu-west.picarto.tv/"), "edge1-eu-west");
        assert_eq!(normalize_edge("unknown-edge"), "auto");
        assert_eq!(edge_base_url("edge1-us-miami"), "https://edge1-us-miami.picarto.tv");
    }

    #[test]
    fn ws_mp4_fallback_converts_scheme() {
        assert_eq!(
            ws_mp4_fallback_url("https://edge1-us-newyork.picarto.tv", "golive%2BTest"),
            "wss://edge1-us-newyork.picarto.tv/stream/golive%2BTest.mp4"
        );
    }

    #[test]
    fn extract_segment_urls_skips_playlists_and_takes_tail() {
        let m3u8 = "#EXTM3U\n#EXTINF:2.0,\n1.ts\n#EXTINF:2.0,\n2.ts\n#EXTINF:2.0,\n3.ts\n#EXTINF:2.0,\n4.ts\n";
        let tail = extract_segment_urls("https://edge1-us-losangeles.picarto.tv/stream/hls/a/1_0/index.m3u8", m3u8, 2);
        assert_eq!(
            tail,
            vec![
                "https://edge1-us-losangeles.picarto.tv/stream/hls/a/1_0/3.ts",
                "https://edge1-us-losangeles.picarto.tv/stream/hls/a/1_0/4.ts",
            ]
        );
        let master = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1000\n1_0/index.m3u8\n";
        assert!(extract_segment_urls("https://edge1-us-losangeles.picarto.tv/stream/hls/a/index.m3u8", master, 3).is_empty());
    }

    #[tokio::test]
    async fn segment_prefetch_cache_stores_and_evicts() {
        let cache = SegmentPrefetchCache::new();
        for i in 0..10 {
            cache
                .put(
                    format!("https://edge/seg{}.ts", i),
                    Bytes::from_static(b"tsdata"),
                    "video/mp2t".to_string(),
                )
                .await;
        }
        assert!(cache.get("https://edge/seg9.ts").await.is_some());
        assert!(cache.get("https://edge/seg0.ts").await.is_none());
        let len = cache.entries.read().await.len();
        assert_eq!(len, SEG_CACHE_MAX_ENTRIES);
    }

    #[test]
    fn apply_mist_json_extracts_video_bitrate_kbps() {
        let mut status = PicartoStatus {
            channel: "Test".to_string(),
            online: true,
            streaming: true,
            title: String::new(),
            viewers: 0,
            followers: 0,
            avatar: None,
            thumbnail: None,
            last_live: None,
            adult: false,
            hls_url: None,
            mp4_url: None,
            ws_mp4_url: None,
            stream_name: None,
            edge_origin: None,
            edge_latency_ms: None,
            edge_speed_kbps: None,
            video_bitrate_kbps: None,
            video_info: None,
            checked_at: "00:00:00".to_string(),
        };
        let mist: MistJson = serde_json::from_str(
            r#"{
              "meta": {
                "tracks": {
                  "v": {"type":"video","codec":"H264","width":1280,"height":720,"fpks":30000,"bps":437518},
                  "a": {"type":"audio","codec":"AAC","rate":48000,"bps":16000}
                }
              }
            }"#,
        )
        .unwrap();
        apply_mist_json(&mut status, mist);
        assert_eq!(status.video_bitrate_kbps, Some(443));
        assert!(status.video_info.as_deref().unwrap_or("").contains("1280x720"));
    }

    #[test]
    fn sort_edge_probe_results_prefers_higher_throughput_over_lower_ping() {
        let mut items = vec![
            EdgeProbeResult { edge: "la".to_string(), ok: true, latency_ms: Some(150), speed_kbps: Some(68) },
            EdgeProbeResult { edge: "eu".to_string(), ok: true, latency_ms: Some(210), speed_kbps: Some(220) },
            EdgeProbeResult { edge: "dead".to_string(), ok: false, latency_ms: None, speed_kbps: None },
        ];
        sort_edge_probe_results(&mut items);
        assert_eq!(items[0].edge, "eu");
        assert_eq!(items[1].edge, "la");
        assert_eq!(items[2].edge, "dead");
    }
}
