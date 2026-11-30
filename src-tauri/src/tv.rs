use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::stream::{self, StreamExt};
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast;

const ASSET_ORIGIN: &str = "http://asset.localhost/";
const MAX_SHARED_FILES: usize = 256;
const SHARED_EVENTS: [&str; 9] = [
    "now-playing",
    "palette",
    "beat",
    "lyrics",
    "wallpaper-media",
    "settings",
    "power",
    "artist-albums",
    "up-next",
];

type Message = (&'static str, Value);

struct Channel {
    sender: broadcast::Sender<Message>,
    latest: Mutex<HashMap<&'static str, Value>>,
    files: Mutex<HashSet<PathBuf>>,
}

#[derive(Clone)]
struct Tv {
    app: AppHandle,
    token: String,
}

#[derive(Deserialize)]
struct Auth {
    token: Option<String>,
}

#[derive(Deserialize)]
struct FileQuery {
    token: Option<String>,
    p: Option<String>,
}

#[derive(Deserialize)]
struct Call {
    command: String,
}

impl Tv {
    fn allows(&self, token: Option<&str>) -> bool {
        token == Some(self.token.as_str())
    }
}

fn channel() -> &'static Channel {
    static CHANNEL: OnceLock<Channel> = OnceLock::new();
    CHANNEL.get_or_init(|| Channel {
        sender: broadcast::channel(512).0,
        latest: Mutex::new(HashMap::new()),
        files: Mutex::new(HashSet::new()),
    })
}

pub fn publish(name: &'static str, payload: &Value) {
    if !SHARED_EVENTS.contains(&name) {
        return;
    }
    let channel = channel();
    if name != "beat" {
        if let Ok(mut latest) = channel.latest.lock() {
            latest.insert(name, payload.clone());
        }
    }
    if channel.sender.receiver_count() > 0 {
        let _ = channel.sender.send((name, payload.clone()));
    }
}

pub fn router(app: AppHandle, token: String) -> Router {
    Router::new()
        .route("/tv", get(page))
        .route("/tv/events", get(events))
        .route("/tv/invoke", post(invoke))
        .route("/tv/file", get(file))
        .route("/tv/proxy/{*rest}", get(proxy))
        .fallback(bundle)
        .with_state(Tv { app, token })
}

async fn page(State(tv): State<Tv>, Query(auth): Query<Auth>) -> Response {
    if !tv.allows(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    bundle_file(&tv.app, "index.html")
}

async fn bundle(State(tv): State<Tv>, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.is_empty() || path.contains("..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    bundle_file(&tv.app, path)
}

fn bundle_file(app: &AppHandle, path: &str) -> Response {
    match app.asset_resolver().get(path.to_string()) {
        Some(asset) => ([(header::CONTENT_TYPE, asset.mime_type)], asset.bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn events(State(tv): State<Tv>, Query(auth): Query<Auth>) -> Response {
    if !tv.allows(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let channel = channel();
    let receiver = channel.sender.subscribe();
    let snapshot: Vec<Message> = channel
        .latest
        .lock()
        .map(|latest| {
            latest
                .iter()
                .map(|(name, value)| (*name, value.clone()))
                .collect()
        })
        .unwrap_or_default();
    let hello: Message = ("hello", json!({ "now": now_ms() }));
    let live = stream::unfold(receiver, |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(message) => return Some((message, receiver)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    });
    let token = tv.token.clone();
    let body = stream::iter(std::iter::once(hello).chain(snapshot))
        .chain(live)
        .map(move |(name, payload)| Ok::<Event, Infallible>(sse_event(name, payload, &token)));
    Sse::new(body)
        .keep_alive(KeepAlive::default())
        .into_response()
}

fn sse_event(name: &str, mut payload: Value, token: &str) -> Event {
    if name != "beat" {
        rewrite(&mut payload, token);
    }
    Event::default().data(json!({ "e": name, "p": payload }).to_string())
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0)
}

fn rewrite(value: &mut Value, token: &str) {
    match value {
        Value::String(text) => {
            if let Some(shared) = lan_url(text, token) {
                *text = shared;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| rewrite(item, token)),
        Value::Object(fields) => fields.values_mut().for_each(|item| rewrite(item, token)),
        _ => {}
    }
}

fn lan_url(text: &str, token: &str) -> Option<String> {
    if let Some(encoded) = text.strip_prefix(ASSET_ORIGIN) {
        return shared_file_url(encoded, token);
    }
    let port = crate::wallpaper::proxy::port();
    if port == 0 {
        return None;
    }
    ["http://127.0.0.1", "http://localhost"]
        .iter()
        .find_map(|host| text.strip_prefix(&format!("{host}:{port}/")))
        .map(|rest| {
            let joiner = if rest.contains('?') { '&' } else { '?' };
            format!("/tv/proxy/{rest}{joiner}token={token}")
        })
}

fn shared_file_url(encoded: &str, token: &str) -> Option<String> {
    let decoded = percent_decode_str(encoded).decode_utf8().ok()?.into_owned();
    let shown = utf8_percent_encode(&decoded, NON_ALPHANUMERIC).to_string();
    let mut files = channel().files.lock().ok()?;
    if files.len() >= MAX_SHARED_FILES {
        files.clear();
    }
    files.insert(PathBuf::from(decoded));
    Some(format!("/tv/file?token={token}&p={shown}"))
}

async fn file(
    State(tv): State<Tv>,
    Query(query): Query<FileQuery>,
    headers: HeaderMap,
) -> Response {
    if !tv.allows(query.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(path) = query.p.map(PathBuf::from) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let is_shared = channel()
        .files
        .lock()
        .map(|files| files.contains(&path))
        .unwrap_or(false);
    if !is_shared {
        return StatusCode::FORBIDDEN.into_response();
    }
    match tokio::fs::read(&path).await {
        Ok(bytes) => ranged(bytes, mime_for(&path), &headers),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn mime_for(path: &std::path::Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        _ => "application/octet-stream",
    }
}

fn ranged(bytes: Vec<u8>, mime: &str, headers: &HeaderMap) -> Response {
    let total = bytes.len() as u64;
    if total == 0 {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (start, end) = crate::wallpaper::proxy::requested_range(headers);
    let end = end.unwrap_or(total - 1).min(total - 1);
    if start > end {
        return StatusCode::RANGE_NOT_SATISFIABLE.into_response();
    }
    let body = bytes[start as usize..=end as usize].to_vec();
    let mut builder = Response::builder()
        .header(header::CONTENT_TYPE, mime)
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
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn proxy(
    State(tv): State<Tv>,
    Path(rest): Path<String>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let pairs: Vec<(String, String)> =
        url::form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let token = pairs
        .iter()
        .find(|(key, _)| key == "token")
        .map(|(_, value)| value.as_str());
    if !tv.allows(token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let port = crate::wallpaper::proxy::port();
    if port == 0 {
        return StatusCode::NOT_FOUND.into_response();
    }
    let query = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs.iter().filter(|(key, _)| key != "token"))
        .finish();
    let client = tv.app.state::<Arc<AppState>>().http.clone();
    let mut request = client.get(format!("http://127.0.0.1:{port}/{rest}?{query}"));
    if let Some(range) = headers.get(header::RANGE) {
        request = request.header(header::RANGE, range.clone());
    }
    let Ok(upstream) = request.send().await else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let status =
        StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut builder = Response::builder().status(status);
    for name in [
        header::CONTENT_TYPE,
        header::CONTENT_LENGTH,
        header::CONTENT_RANGE,
        header::ACCEPT_RANGES,
    ] {
        if let Some(value) = upstream.headers().get(&name) {
            builder = builder.header(name, value.clone());
        }
    }
    builder
        .body(Body::from_stream(upstream.bytes_stream()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn invoke(
    State(tv): State<Tv>,
    Query(auth): Query<Auth>,
    Json(call): Json<Call>,
) -> Response {
    if !tv.allows(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let result = match call.command.as_str() {
        "get_settings" => {
            let state = tv.app.state::<Arc<AppState>>().inner().clone();
            return Json(state.settings()).into_response();
        }
        "play_pause" => crate::commands::media::toggle_from(&tv.app),
        "next" => crate::commands::media::next_from(&tv.app),
        "previous" => crate::commands::media::previous_from(&tv.app),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    match result {
        Ok(()) => Json(Value::Null).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}
