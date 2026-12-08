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
use std::path::{Path as FsPath, PathBuf};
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
    remember(&mut files, PathBuf::from(decoded));
    Some(format!("/tv/file?token={token}&p={shown}"))
}

fn remember(shared: &mut HashSet<PathBuf>, path: PathBuf) {
    if shared.len() >= MAX_SHARED_FILES {
        shared.clear();
    }
    shared.insert(path);
}

fn may_serve(shared: &HashSet<PathBuf>, requested: &FsPath) -> bool {
    shared.contains(requested)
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
        .map(|files| may_serve(&files, &path))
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
    use axum::http::HeaderValue;
    use serde_json::json;

    async fn body_of(response: Response) -> Vec<u8> {
        axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body")
            .to_vec()
    }

    fn range(value: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, HeaderValue::from_static(value));
        headers
    }

    #[test]
    fn mime_types_follow_the_extension() {
        assert_eq!(mime_for(&PathBuf::from("a.MP4")), "video/mp4");
        assert_eq!(mime_for(&PathBuf::from("a.jpeg")), "image/jpeg");
        assert_eq!(mime_for(&PathBuf::from("a")), "application/octet-stream");
    }

    #[test]
    fn every_shared_format_has_a_type() {
        assert_eq!(mime_for(FsPath::new("a.png")), "image/png");
        assert_eq!(mime_for(FsPath::new("a.webp")), "image/webp");
        assert_eq!(mime_for(FsPath::new("a.gif")), "image/gif");
        assert_eq!(mime_for(FsPath::new("a.m4v")), "video/mp4");
        assert_eq!(mime_for(FsPath::new("a.mov")), "video/quicktime");
        assert_eq!(mime_for(FsPath::new("a.webm")), "video/webm");
        assert_eq!(mime_for(FsPath::new("a.txt")), "application/octet-stream");
    }

    #[tokio::test]
    async fn a_plain_request_gets_the_whole_file() {
        let response = ranged(b"abcdef".to_vec(), "video/mp4", &HeaderMap::new());
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::ACCEPT_RANGES], "bytes");
        assert_eq!(body_of(response).await, b"abcdef");
    }

    #[tokio::test]
    async fn a_range_gets_a_partial_answer() {
        let response = ranged(b"abcdef".to_vec(), "video/mp4", &range("bytes=2-4"));
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(response.headers()[header::CONTENT_RANGE], "bytes 2-4/6");
        assert_eq!(body_of(response).await, b"cde");
    }

    #[tokio::test]
    async fn an_open_range_stops_at_the_last_byte() {
        let response = ranged(b"abcdef".to_vec(), "video/mp4", &range("bytes=4-"));
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(response.headers()[header::CONTENT_RANGE], "bytes 4-5/6");
        assert_eq!(body_of(response).await, b"ef");
    }

    #[tokio::test]
    async fn an_end_past_the_file_is_clamped() {
        let response = ranged(b"abcdef".to_vec(), "video/mp4", &range("bytes=4-99"));
        assert_eq!(response.headers()[header::CONTENT_RANGE], "bytes 4-5/6");
        assert_eq!(body_of(response).await, b"ef");
    }

    #[tokio::test]
    async fn a_range_that_starts_past_the_end_is_refused() {
        let response = ranged(b"abcdef".to_vec(), "video/mp4", &range("bytes=9-"));
        assert_eq!(response.status(), StatusCode::RANGE_NOT_SATISFIABLE);
    }

    #[tokio::test]
    async fn an_empty_file_is_not_found() {
        let response = ranged(Vec::new(), "image/png", &HeaderMap::new());
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn only_files_announced_earlier_can_be_served() {
        let mut shared = HashSet::new();
        assert!(!may_serve(&shared, FsPath::new("C:/Windows/win.ini")));
        assert!(!may_serve(&shared, FsPath::new("../../secret.mp4")));
        remember(&mut shared, PathBuf::from("C:/clips/a.mp4"));
        assert!(may_serve(&shared, FsPath::new("C:/clips/a.mp4")));
        assert!(!may_serve(&shared, FsPath::new("C:/clips/a.mp4/../secret")));
    }

    #[test]
    fn the_shared_list_stops_growing_at_the_cap() {
        let mut shared = HashSet::new();
        for index in 0..MAX_SHARED_FILES {
            remember(&mut shared, PathBuf::from(format!("C:/a/{index}.mp4")));
        }
        assert_eq!(shared.len(), MAX_SHARED_FILES);
        remember(&mut shared, PathBuf::from("C:/a/last.mp4"));
        assert_eq!(shared.len(), 1);
        assert!(may_serve(&shared, FsPath::new("C:/a/last.mp4")));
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

    #[test]
    fn rewriting_walks_objects_and_arrays() {
        let mut value = json!({
            "a": ["http://asset.localhost/file%3A%2F%2Fx%2Fa.jpg"],
            "b": { "c": "asset://localhost/x" },
        });
        rewrite(&mut value, "tok");
        let rewritten = value["a"][0].as_str().expect("url");
        assert!(
            rewritten.starts_with("/tv/file?token=tok&p="),
            "{rewritten}"
        );
        assert_eq!(value["b"]["c"], "asset://localhost/x");
    }

    #[test]
    fn numbers_flags_and_nulls_survive_the_rewrite() {
        let mut value = json!({ "n": 1, "t": true, "z": null });
        rewrite(&mut value, "tok");
        assert_eq!(value, json!({ "n": 1, "t": true, "z": null }));
    }

    #[test]
    fn other_hosts_are_left_alone() {
        let mut value = json!({ "u": "https://i.ytimg.com/a.jpg" });
        rewrite(&mut value, "tok");
        assert_eq!(value["u"], "https://i.ytimg.com/a.jpg");
    }
}
