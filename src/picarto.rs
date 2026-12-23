use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use url::Url;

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
    pub stream_name: Option<String>,
    pub edge_origin: Option<String>,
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

pub async fn fetch_picarto_status(client: &Client, channel: &str) -> Result<PicartoStatus> {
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
        stream_name: None,
        edge_origin: None,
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
        let lb = lb_base.unwrap_or_else(|| "https://edge1-us-losangeles.picarto.tv".to_string());
        let stream_name = status
            .stream_name
            .clone()
            .unwrap_or_else(|| format!("golive+{}", status.channel));
        let encoded_name = urlencoding::encode(&stream_name);
        let json_url = format!("{}/stream/json_{}.js", lb, stream_name);

        if let Ok(resp) = client
            .get(&json_url)
            .header("Referer", "https://picarto.tv/")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(mist) = resp.json::<MistJson>().await {
                    if let Some(sources) = mist.source {
                        for src in sources {
                            let mime = src.mime.as_deref().unwrap_or("");
                            let Some(u) = src.url else { continue };
                            if mime.contains("mpegurl") && status.hls_url.is_none() {
                                status.hls_url = Some(u);
                            } else if mime == "html5/video/mp4" && status.mp4_url.is_none() {
                                status.mp4_url = Some(u);
                            }
                        }
                    }
                    if let Some(meta) = mist.meta {
                        if let Some(tracks) = meta.get("tracks").and_then(|t| t.as_object()) {
                            let mut parts = Vec::new();
                            for (_k, v) in tracks {
                                let ttype = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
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
                        }
                    }
                }
            }
        }

        // Direct fallback URLs if json_*.js didn't list them
        if status.hls_url.is_none() {
            status.hls_url = Some(format!("{}/stream/hls/{}/index.m3u8", lb, encoded_name));
        }
        if status.mp4_url.is_none() {
            status.mp4_url = Some(format!("{}/stream/{}.mp4", lb, encoded_name));
        }
    }

    Ok(status)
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
            // Handle URI="..." attributes inside #EXT-X-MAP or #EXT-X-KEY or #EXT-X-MEDIA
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
