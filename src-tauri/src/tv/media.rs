use super::Tv;
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;

const ASSET_ORIGIN: &str = "http://asset.localhost/";
const MAX_SHARED_FILES: usize = 256;

#[derive(Deserialize)]
pub(super) struct FileQuery {
    token: Option<String>,
    p: Option<String>,
}

fn shared_files() -> &'static Mutex<HashSet<PathBuf>> {
    static FILES: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    FILES.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(super) fn rewrite(value: &mut Value, token: &str) {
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
    let mut files = shared_files().lock().ok()?;
    if files.len() >= MAX_SHARED_FILES {
        files.clear();
    }
    files.insert(PathBuf::from(decoded));
    Some(format!("/tv/file?token={token}&p={shown}"))
}

pub(super) async fn file(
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
    let is_shared = shared_files()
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

pub(super) async fn proxy(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types_follow_the_extension() {
        assert_eq!(mime_for(&PathBuf::from("a.MP4")), "video/mp4");
        assert_eq!(mime_for(&PathBuf::from("a.jpeg")), "image/jpeg");
        assert_eq!(mime_for(&PathBuf::from("a")), "application/octet-stream");
    }

    #[test]
    fn shared_files_get_a_token_url() {
        let url = shared_file_url("file%3A%2F%2F%2FC%3A%2Fclip.mp4", "abc").expect("url");
        assert!(url.starts_with("/tv/file?token=abc&p="));
        assert!(shared_files()
            .lock()
            .map(|files| files.iter().any(|path| path.ends_with("clip.mp4")))
            .unwrap_or(false));
    }

    #[test]
    fn only_the_local_proxy_is_rewritten() {
        assert_eq!(lan_url("https://example.com/a.mp4", "abc"), None);
        crate::wallpaper::proxy::set_port_for_test(4321);
        assert_eq!(
            lan_url("http://127.0.0.1:4321/video?u=https%3A%2F%2Fx", "abc").as_deref(),
            Some("/tv/proxy/video?u=https%3A%2F%2Fx&token=abc")
        );
        assert_eq!(
            lan_url("http://localhost:4321/motion/clip.mp4", "abc").as_deref(),
            Some("/tv/proxy/motion/clip.mp4?token=abc")
        );
        crate::wallpaper::proxy::set_port_for_test(0);
    }
}
