use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

const CHUNK_SIZES: [u64; 4] = [4 * 1024 * 1024, 1024 * 1024, 256 * 1024, 64 * 1024];
const RETRY_ROUNDS: u32 = 16;
const RETRY_WAIT_MS: u64 = 600;
const ALLOWED_SUFFIX: &str = ".googlevideo.com";

static PORT: AtomicU16 = AtomicU16::new(0);

pub fn wrap(upstream: &str) -> Option<String> {
    let port = PORT.load(Ordering::SeqCst);
    if port == 0 {
        return None;
    }
    let encoded = utf8_percent_encode(upstream, NON_ALPHANUMERIC);
    Some(format!("http://127.0.0.1:{port}/v?u={encoded}"))
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let client = app.state::<Arc<AppState>>().http.clone();
        let router = Router::new().route("/v", get(video)).with_state(client);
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

fn requested_range(headers: &HeaderMap) -> (u64, Option<u64>) {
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
    let wanted_last = end.map_or(u64::MAX, |end| end);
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
