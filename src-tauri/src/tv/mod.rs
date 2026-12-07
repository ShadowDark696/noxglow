use crate::contract::TvCastStatus;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::stream::{self, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast;

pub mod audio;
mod cast;
mod discover;
mod media;

pub use cast::{cast, stop};
pub use discover::scan;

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
}

#[derive(Clone)]
pub(super) struct Tv {
    pub(super) app: AppHandle,
    pub(super) token: String,
}

#[derive(Deserialize)]
struct Auth {
    token: Option<String>,
}

#[derive(Deserialize)]
struct Call {
    command: String,
}

impl Tv {
    pub(super) fn allows(&self, token: Option<&str>) -> bool {
        token == Some(self.token.as_str())
    }
}

fn channel() -> &'static Channel {
    static CHANNEL: OnceLock<Channel> = OnceLock::new();
    CHANNEL.get_or_init(|| Channel {
        sender: broadcast::channel(512).0,
        latest: Mutex::new(HashMap::new()),
    })
}

pub fn latest() -> Vec<(&'static str, Value)> {
    channel()
        .latest
        .lock()
        .map(|latest| {
            latest
                .iter()
                .map(|(name, payload)| (*name, payload.clone()))
                .collect()
        })
        .unwrap_or_default()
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
        .route("/tv/audio", get(audio::stream))
        .route("/tv/invoke", post(invoke))
        .route("/tv/file", get(media::file))
        .route("/tv/proxy/{*rest}", get(media::proxy))
        .fallback(bundle)
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024))
        .layer(axum::middleware::map_response(crate::remote::harden))
        .with_state(Tv { app, token })
}

fn is_public_bundle_path(path: &str) -> bool {
    path.starts_with("assets/") && !path.contains("..")
}

async fn page(State(tv): State<Tv>, Query(auth): Query<Auth>) -> Response {
    if !tv.allows(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    bundle_file(&tv.app, "index.html")
}

async fn bundle(State(tv): State<Tv>, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if !is_public_bundle_path(path) {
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
        media::rewrite(&mut payload, token);
    }
    Event::default().data(json!({ "e": name, "p": payload }).to_string())
}

const RECONNECT_ATTEMPTS: u32 = 6;

fn reconnect_delay(attempt: u32) -> std::time::Duration {
    let seconds = [2u64, 4, 8, 16, 30, 30];
    std::time::Duration::from_secs(seconds[(attempt as usize).min(seconds.len() - 1)])
}

async fn retrying<F, Fut, C>(mut cast: F, cancelled: C) -> Option<TvCastStatus>
where
    F: FnMut(u32) -> Fut,
    Fut: std::future::Future<Output = TvCastStatus>,
    C: Fn() -> bool,
{
    for attempt in 0..RECONNECT_ATTEMPTS {
        if attempt > 0 {
            tokio::time::sleep(reconnect_delay(attempt - 1)).await;
        }
        if cancelled() {
            return None;
        }
        if cast(attempt).await == TvCastStatus::Playing {
            return Some(TvCastStatus::Playing);
        }
    }
    None
}

pub fn restore(app: AppHandle) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let Some(host) = state.settings().tv_host else {
            return;
        };
        let url = crate::remote::tv_url(&app);
        let Ok(cache) = app.path().app_cache_dir() else {
            return;
        };
        let guard = state.clone();
        let wanted = host.clone();
        let reached = retrying(
            |_| {
                let host = host.clone();
                let url = url.clone();
                let cache = cache.clone();
                async move {
                    tokio::task::spawn_blocking(move || cast(&host, &url, &cache))
                        .await
                        .unwrap_or(TvCastStatus::Failed)
                }
            },
            || guard.settings().tv_host.as_deref() != Some(wanted.as_str()),
        )
        .await;
        if reached.is_none() {
            tracing::warn!("tv did not come back after the restart");
        }
    });
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn the_tv_comes_back_after_failures() {
        let started = tokio::time::Instant::now();
        let mut calls = 0;
        let result = retrying(
            |_| {
                calls += 1;
                let answer = if calls < 3 {
                    TvCastStatus::Unreachable
                } else {
                    TvCastStatus::Playing
                };
                async move { answer }
            },
            || false,
        )
        .await;
        assert_eq!(result, Some(TvCastStatus::Playing));
        assert_eq!(calls, 3);
        assert_eq!(started.elapsed(), std::time::Duration::from_secs(6));
    }

    #[tokio::test(start_paused = true)]
    async fn clearing_the_host_cancels_the_restore() {
        let started = tokio::time::Instant::now();
        let calls = std::cell::Cell::new(0);
        let result = retrying(
            |_| {
                calls.set(calls.get() + 1);
                async move { TvCastStatus::Unreachable }
            },
            || calls.get() > 0,
        )
        .await;
        assert_eq!(result, None);
        assert_eq!(calls.get(), 1);
        assert_eq!(started.elapsed(), std::time::Duration::from_secs(2));
    }

    #[test]
    fn reconnect_delays_grow_and_stop_at_thirty_seconds() {
        assert_eq!(reconnect_delay(0), std::time::Duration::from_secs(2));
        assert_eq!(reconnect_delay(2), std::time::Duration::from_secs(8));
        assert_eq!(reconnect_delay(4), std::time::Duration::from_secs(30));
        assert_eq!(reconnect_delay(12), std::time::Duration::from_secs(30));
    }

    #[test]
    fn only_bundled_assets_are_public() {
        assert!(is_public_bundle_path("assets/index-a1b2.js"));
        assert!(is_public_bundle_path("assets/logo.svg"));
        assert!(!is_public_bundle_path("index.html"));
        assert!(!is_public_bundle_path("assets/../index.html"));
        assert!(!is_public_bundle_path(""));
        assert!(!is_public_bundle_path("tv"));
    }
}
