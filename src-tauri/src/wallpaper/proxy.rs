use super::resolver::{MAX_ZOOM, MIN_ZOOM};
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, OnceLock};
use tauri::{AppHandle, Manager};

const CHUNK_SIZES: [u64; 4] = [4 * 1024 * 1024, 1024 * 1024, 256 * 1024, 64 * 1024];
const RETRY_ROUNDS: u32 = 16;
const RETRY_WAIT_MS: u64 = 600;
const ALLOWED_SUFFIX: &str = ".googlevideo.com";

static PORT: AtomicU16 = AtomicU16::new(0);
static FILE_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn port() -> u16 {
    PORT.load(Ordering::SeqCst)
}

#[cfg(test)]
pub(crate) fn set_port_for_test(value: u16) {
    PORT.store(value, Ordering::SeqCst);
}

pub fn file_dir() -> Option<&'static Path> {
    FILE_DIR.get().map(PathBuf::as_path)
}

pub fn file_url(path: &Path) -> Option<String> {
    let port = PORT.load(Ordering::SeqCst);
    let name = path.file_name()?.to_str()?;
    (port != 0).then(|| format!("http://127.0.0.1:{port}/file?n={name}"))
}

fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains("..")
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
}

async fn file(Query(query): Query<HashMap<String, String>>, headers: HeaderMap) -> Response {
    let (Some(name), Some(folder)) = (query.get("n").filter(|name| is_safe_name(name)), file_dir())
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(bytes) = tokio::fs::read(folder.join(name)).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let total = bytes.len() as u64;
    if total == 0 {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (start, end) = requested_range(&headers);
    let end = end.unwrap_or(total - 1).min(total - 1);
    if start > end {
        return StatusCode::RANGE_NOT_SATISFIABLE.into_response();
    }
    let body = bytes[start as usize..=end as usize].to_vec();
    let mut builder = Response::builder()
        .header(header::CONTENT_TYPE, "video/mp4")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, body.len());
    builder = if headers.contains_key(header::RANGE) {
        builder.status(StatusCode::PARTIAL_CONTENT).header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{total}"),
        )
    } else {
        builder.status(StatusCode::OK)
    };
    builder
        .body(axum::body::Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub fn wrap(upstream: &str) -> Option<String> {
    let port = PORT.load(Ordering::SeqCst);
    if port == 0 {
        return None;
    }
    let encoded = utf8_percent_encode(upstream, NON_ALPHANUMERIC);
    Some(format!("http://127.0.0.1:{port}/v?u={encoded}"))
}

const EMBED_PAGE: &str = r#"<!doctype html><html><head><meta charset="utf-8"><style>html,body{margin:0;height:100%;background:#000;overflow:hidden}#p{position:fixed;top:50%;left:50%;width:max(125vw,222.2vh);height:max(70.3vw,125vh);transform:translate(-50%,-50%) scale(__ZOOM__);pointer-events:none}</style></head><body><div id="p"></div><script>
var want={pos:0,playing:true},player=null,ready=false,quiet=0,last=-1;
function hush(){quiet=Date.now()+5000;parent.postMessage({t:"visible",v:false},"*")}
function hideCaptions(){try{var c=player.getOption("captions","track");if(c&&c.languageCode){player.setOption("captions","track",{});player.unloadModule("captions");player.unloadModule("cc")}}catch(x){}}
function apply(){if(!ready)return;hideCaptions();var t=player.getCurrentTime(),d=player.getDuration()||0,end=d>0?d-2:Infinity;if(t>=end){player.seekTo(0,true);hush();t=0}if(want.pos>0&&want.pos<end&&Math.abs(t-want.pos)>2.5){player.seekTo(want.pos,true);hush()}var s=player.getPlayerState();if(want.playing&&s!==1&&s!==3){player.playVideo();hush()}if(!want.playing&&s===1)player.pauseVideo();if(s===1||s===2)parent.postMessage({t:"playing"},"*");if(s!==last){if(s===1&&last!==-1)quiet=Math.max(quiet,Date.now()+4000);last=s}parent.postMessage({t:"visible",v:s===1&&Date.now()>quiet&&t<(d>12?d-12:end-0.5)},"*")}
window.addEventListener("message",function(e){if(e.data&&e.data.t==="sync"){want=e.data;apply()}});
setInterval(apply,250);setTimeout(function(){if(!ready)location.reload()},10000);
function onYouTubeIframeAPIReady(){player=new YT.Player("p",{videoId:"__ID__",playerVars:{autoplay:1,mute:1,controls:0,disablekb:1,fs:0,modestbranding:1,rel:0,playsinline:1,iv_load_policy:3,cc_load_policy:0,loop:1,playlist:"__ID__",enablejsapi:1,origin:"__ORIGIN__"},events:{onReady:function(){ready=true;player.mute();hideCaptions();player.setPlaybackQuality("hd1080");player.playVideo()},onStateChange:function(e){if(e.data===1||e.data===2)parent.postMessage({t:"playing"},"*");if(e.data===0){player.seekTo(0,true);player.playVideo()}if(e.data!==1)hush()},onApiChange:hideCaptions,onError:function(e){parent.postMessage({t:"error",code:e.data},"*")}}})}
var tag=document.createElement("script");tag.src="https://www.youtube.com/iframe_api";document.head.appendChild(tag);
</script></body></html>"#;

pub fn embed(id: &str, zoom: f64) -> Option<String> {
    let port = PORT.load(Ordering::SeqCst);
    if port == 0 {
        return None;
    }
    Some(format!("http://localhost:{port}/embed?v={id}&z={zoom:.3}"))
}

async fn embed_page(Query(query): Query<HashMap<String, String>>) -> Response {
    let id = query.get("v").cloned().unwrap_or_default();
    let zoom = query
        .get("z")
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| (MIN_ZOOM..=MAX_ZOOM).contains(value))
        .unwrap_or(1.0);
    let valid = id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let origin = format!("http://localhost:{}", PORT.load(Ordering::SeqCst));
    Html(
        EMBED_PAGE
            .replace("__ID__", &id)
            .replace("__ZOOM__", &format!("{zoom:.3}"))
            .replace("__ORIGIN__", &origin),
    )
    .into_response()
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let client = app.state::<Arc<AppState>>().http.clone();
        if let Ok(cache) = app.path().app_cache_dir() {
            let _ = FILE_DIR.set(cache.join("motion"));
        }
        let router = Router::new()
            .route("/v", get(video))
            .route("/embed", get(embed_page))
            .route("/file", get(file))
            .with_state(client);
        let Ok(listener) = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await else {
            tracing::warn!("video proxy port unavailable");
            return;
        };
        if let Ok(address) = listener.local_addr() {
            PORT.store(address.port(), Ordering::SeqCst);
            tracing::info!(port = address.port(), "video proxy ready");
        }
        let _ = axum::serve(listener, router).await;
    });
}

pub(crate) fn requested_range(headers: &HeaderMap) -> (u64, Option<u64>) {
    let value = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("bytes="))
        .unwrap_or("0-");
    let mut parts = value.splitn(2, '-');
    let start = parts
        .next()
        .and_then(|part| part.parse::<u64>().ok())
        .unwrap_or(0);
    let end = parts.next().and_then(|part| part.parse::<u64>().ok());
    (start, end)
}

async fn fetch_chunk(
    client: &reqwest::Client,
    target: &url::Url,
    start: u64,
    wanted_last: u64,
) -> Option<(reqwest::Response, u64, bool)> {
    for attempt in 0..RETRY_ROUNDS {
        for size in CHUNK_SIZES {
            let last = wanted_last.min(start + size - 1);
            let mut by_query = target.clone();
            by_query
                .query_pairs_mut()
                .append_pair("range", &format!("{start}-{last}"));
            let queried = client
                .get(by_query)
                .header("User-Agent", "Mozilla/5.0")
                .send()
                .await;
            if let Ok(response) = queried {
                if response.status().is_success() {
                    return Some((response, last, true));
                }
            }
            let response = client
                .get(target.clone())
                .header("User-Agent", "Mozilla/5.0")
                .header(header::RANGE, format!("bytes={start}-{last}"))
                .send()
                .await;
            match response {
                Ok(response) if response.status().is_success() => {
                    return Some((response, last, false))
                }
                Ok(response) if response.status() == reqwest::StatusCode::FORBIDDEN => continue,
                Ok(response) => return Some((response, last, false)),
                Err(error) => {
                    tracing::warn!(%error, start, last, "video proxy request failed");
                    return None;
                }
            }
        }
        if attempt + 1 < RETRY_ROUNDS {
            tokio::time::sleep(std::time::Duration::from_millis(RETRY_WAIT_MS)).await;
        }
    }
    None
}

async fn video(
    State(client): State<reqwest::Client>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(target) = query.get("u").and_then(|value| url::Url::parse(value).ok()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let allowed = target.scheme() == "https"
        && target
            .host_str()
            .is_some_and(|host| host.ends_with(ALLOWED_SUFFIX));
    if !allowed {
        return StatusCode::FORBIDDEN.into_response();
    }
    let (start, end) = requested_range(&headers);
    let wanted_last = end.unwrap_or(u64::MAX);
    let Some((upstream, last, by_query)) = fetch_chunk(&client, &target, start, wanted_last).await
    else {
        tracing::warn!(start, "video proxy gave up on upstream");
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let status = if by_query {
        StatusCode::PARTIAL_CONTENT
    } else {
        StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY)
    };
    let total = target
        .query_pairs()
        .find(|(key, _)| key == "clen")
        .map(|(_, value)| value.into_owned());
    tracing::debug!(start, last, "video proxy served");
    let content_range = if by_query {
        Some(format!(
            "bytes {start}-{last}/{}",
            total.unwrap_or_else(|| "*".to_string())
        ))
    } else {
        upstream
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    let body = match upstream.bytes().await {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(%error, start, last, "video proxy body failed");
            return StatusCode::BAD_GATEWAY.into_response();
        }
    };
    let mut response = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "video/mp4")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CONTENT_LENGTH, body.len());
    if let Some(range) = content_range {
        response = response.header(header::CONTENT_RANGE, range);
    }
    response
        .body(axum::body::Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, value.parse().expect("range"));
        headers
    }

    #[test]
    fn a_range_keeps_its_bounds() {
        assert_eq!(requested_range(&range("bytes=0-99")), (0, Some(99)));
        assert_eq!(requested_range(&range("bytes=50-")), (50, None));
    }

    #[test]
    fn a_missing_or_broken_range_starts_at_zero() {
        assert_eq!(requested_range(&HeaderMap::new()), (0, None));
        assert_eq!(requested_range(&range("bytes=abc-def")), (0, None));
        assert_eq!(requested_range(&range("bytes=-100")), (0, Some(100)));
    }

    #[test]
    fn file_names_cannot_escape_the_cache_folder() {
        assert!(is_safe_name("clip-1.mp4"));
        assert!(!is_safe_name("../secret"));
        assert!(!is_safe_name(".hidden"));
        assert!(!is_safe_name(""));
        assert!(!is_safe_name("a/b"));
    }
}
