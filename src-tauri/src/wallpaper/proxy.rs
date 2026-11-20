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

const CHUNK_BYTES: u64 = 4 * 1024 * 1024;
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
    let last = end.map_or(start + CHUNK_BYTES - 1, |end| {
        end.min(start + CHUNK_BYTES - 1)
    });
    let upstream = client
        .get(target)
        .header("User-Agent", "Mozilla/5.0")
        .header(header::RANGE, format!("bytes={start}-{last}"))
        .send()
        .await;
    let upstream = match upstream {
        Ok(upstream) => upstream,
        Err(error) => {
            tracing::warn!(%error, start, last, "video proxy request failed");
            return StatusCode::BAD_GATEWAY.into_response();
        }
    };
    if !upstream.status().is_success() {
        tracing::warn!(status = %upstream.status(), start, last, "video proxy upstream refused");
    }
    let status =
        StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let content_range = upstream
        .headers()
        .get(header::CONTENT_RANGE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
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
