use crate::contract::{NowPlaying, RepeatMode, Track};
use crate::error::{AppError, Result};
use crate::state::{now_ms, AppState};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::Message;

const PORT: u16 = 47831;
const MAX_MESSAGE_BYTES: usize = 6 * 1024 * 1024;
const EXTENSION_ORIGINS: [&str; 3] = ["chrome-extension://", "moz-extension://", "extension://"];

fn socket_config() -> tokio_tungstenite::tungstenite::protocol::WebSocketConfig {
    tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default()
        .max_message_size(Some(MAX_MESSAGE_BYTES))
        .max_frame_size(Some(MAX_MESSAGE_BYTES))
}

const STALE_STATE_MS: i64 = 5000;

static CONNECTED: AtomicUsize = AtomicUsize::new(0);
static LATEST_SENT: AtomicI64 = AtomicI64::new(0);
static LAST_TRACK: std::sync::Mutex<Option<(crate::contract::SourceId, String)>> =
    std::sync::Mutex::new(None);

const LOCAL_GRACE_MS: i64 = 3000;
static LOCAL_SINCE: AtomicI64 = AtomicI64::new(0);
const OPENING_MS: i64 = 20_000;
static OPENED_AT: AtomicI64 = AtomicI64::new(0);

pub fn yield_to_local(state: &AppState) {
    let current = state.now_playing();
    let is_browser = current
        .track
        .as_ref()
        .is_some_and(|track| track.source.is_browser());
    let since_open_ms = now_ms() - OPENED_AT.swap(0, Ordering::SeqCst);
    if !must_quiet(is_browser && current.is_playing, since_open_ms) || !is_connected() {
        return;
    }
    LOCAL_SINCE.store(now_ms(), Ordering::SeqCst);
    if let Err(error) = send_command(state, "pause") {
        tracing::warn!(%error, "browser did not pause for the local song");
    }
}

fn must_quiet(plays_there: bool, since_open_ms: i64) -> bool {
    plays_there || (0..OPENING_MS).contains(&since_open_ms)
}

fn local_keeps_the_screen(is_playing_here: bool, plays_there: bool, since_ms: i64) -> bool {
    is_playing_here && (!plays_there || (0..LOCAL_GRACE_MS).contains(&since_ms))
}

pub fn is_connected() -> bool {
    CONNECTED.load(Ordering::SeqCst) > 0
}

pub fn last_track() -> Option<(crate::contract::SourceId, String)> {
    if !is_connected() {
        return None;
    }
    LAST_TRACK.lock().ok().and_then(|slot| slot.clone())
}

fn remember(source: crate::contract::SourceId, title: &str) {
    if let Ok(mut slot) = LAST_TRACK.lock() {
        *slot = Some((source, title.to_string()));
    }
}

struct Connection {
    is_counted: bool,
}

impl Connection {
    fn count(&mut self) {
        if !self.is_counted {
            self.is_counted = true;
            CONNECTED.fetch_add(1, Ordering::SeqCst);
            tracing::info!("browser extension connected");
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        if self.is_counted {
            CONNECTED.fetch_sub(1, Ordering::SeqCst);
            if let Ok(mut slot) = LAST_TRACK.lock() {
                *slot = None;
            }
            tracing::info!("browser extension disconnected");
        }
    }
}

#[derive(Debug, Deserialize)]
struct Inbound {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    track: Option<Track>,
    #[serde(default)]
    playing: Option<bool>,
    #[serde(default, alias = "positionMs")]
    position_ms: Option<u64>,
    #[serde(default, alias = "sentAt")]
    sent_at: Option<i64>,
    #[serde(default)]
    repeat: Option<RepeatMode>,
    #[serde(default)]
    liked: Option<bool>,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    detail: Option<String>,
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let token = read_token(&app);
        let listener = match tokio::net::TcpListener::bind(("127.0.0.1", PORT)).await {
            Ok(listener) => listener,
            Err(error) => {
                tracing::warn!(%error, "browser bridge port unavailable");
                return;
            }
        };
        tracing::info!(port = PORT, "browser bridge listening");
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            let app = app.clone();
            let token = token.clone();
            tokio::spawn(async move {
                if let Err(error) = handle(stream, app, token).await {
                    tracing::debug!(%error, "browser bridge session ended");
                }
            });
        }
    });
}

#[allow(clippy::result_large_err)]
async fn handle(stream: tokio::net::TcpStream, app: AppHandle, token: String) -> Result<()> {
    let mut origin = String::new();
    let mut socket = tokio_tungstenite::accept_hdr_async_with_config(
        stream,
        |request: &Request, response: Response| {
            origin = request
                .headers()
                .get("origin")
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_string();
            Ok(response)
        },
        Some(socket_config()),
    )
    .await
    .map_err(|error| AppError::Message(error.to_string()))?;
    let is_extension = EXTENSION_ORIGINS
        .iter()
        .any(|prefix| origin.starts_with(prefix));
    let state = app.state::<Arc<AppState>>().inner().clone();
    let mut commands = state.bridge_tx.subscribe();
    let mut connection = Connection { is_counted: false };
    let mut authorized = false;
    loop {
        tokio::select! {
            incoming = socket.next() => {
                let Some(message) = incoming else { break };
                let message = message.map_err(|error| AppError::Message(error.to_string()))?;
                if !message.is_text() {
                    continue;
                }
                let text = message.to_text().unwrap_or_default();
                let Ok(payload) = serde_json::from_str::<Inbound>(text) else {
                    continue;
                };
                if payload.kind == "hello" {
                    authorized = is_extension || payload.token.as_deref() == Some(token.as_str());
                    if !authorized {
                        tracing::warn!(%origin, "browser bridge rejected a hello with a wrong token");
                        let _ = socket.close(None).await;
                        break;
                    }
                    connection.count();
                    let effects = serde_json::json!({
                        "type": "command",
                        "action": "effects",
                        "effects": state.settings().effects,
                    });
                    socket.send(Message::Text(effects.to_string().into())).await
                        .map_err(|error| AppError::Message(error.to_string()))?;
                    continue;
                }
                if authorized && payload.kind == "audio" {
                    crate::lyrics::sync::receive(&app, text);
                    continue;
                }
                if authorized && payload.kind == "web-playlists" {
                    crate::playlists::web::receive(text);
                    continue;
                }
                if authorized && payload.kind == "ack" {
                    tracing::info!(
                        action = payload.action.as_deref().unwrap_or_default(),
                        detail = payload.detail.as_deref().unwrap_or_default(),
                        "browser extension ack"
                    );
                    continue;
                }
                if !authorized || payload.kind != "state" {
                    continue;
                }
                if let Some(track) = payload.track.clone() {
                    publish(&app, &state, track, &payload);
                }
            }
            command = commands.recv() => {
                let Ok(command) = command else { continue };
                if !authorized {
                    continue;
                }
                socket.send(Message::Text(command.into())).await
                    .map_err(|error| AppError::Message(error.to_string()))?;
            }
        }
    }
    Ok(())
}

static BRIDGE_SONG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn is_new_here(track: &Track) -> bool {
    let song = format!("{}|{}", track.title.trim(), track.artist.trim()).to_lowercase();
    let Ok(mut last) = BRIDGE_SONG.lock() else {
        return false;
    };
    if *last == song {
        return false;
    }
    *last = song;
    true
}

fn publish(app: &AppHandle, state: &AppState, mut track: Track, payload: &Inbound) {
    let playing = payload.playing.unwrap_or(false);
    let position_ms = payload.position_ms.unwrap_or(0);
    let previous = state.now_playing();
    let is_playing_here = previous.is_playing && state.local_active.load(Ordering::SeqCst);
    let since_ms = now_ms() - LOCAL_SINCE.load(Ordering::SeqCst);
    if local_keeps_the_screen(is_playing_here, playing, since_ms) {
        return;
    }
    let differs = previous
        .track
        .as_ref()
        .is_none_or(|active| !crate::media::same_song(active, &track));
    let latest = payload
        .sent_at
        .map_or(0, |sent| LATEST_SENT.fetch_max(sent, Ordering::SeqCst));
    if !differs && playing == previous.is_playing && is_stale(payload.sent_at, latest, now_ms()) {
        return;
    }
    state.mark_browser_active();
    remember(track.source, &track.title);
    let changed = is_new_here(&track) || differs;
    if changed {
        let (generation, token) = state.begin_song();
        crate::media::pipeline::spawn(app.clone(), track.clone(), None, generation, token);
    } else if track
        .artwork_url
        .as_deref()
        .is_none_or(|url| url.is_empty() || !url.starts_with("http"))
        || previous
            .track
            .as_ref()
            .and_then(|active| active.artwork_url.as_deref())
            .is_some_and(|url| !url.starts_with("http"))
    {
        track.artwork_url = previous.track.and_then(|active| active.artwork_url);
    }
    if state.local_active.swap(false, Ordering::SeqCst) {
        if let Err(error) = state.local_player.pause() {
            tracing::warn!(%error, "local playback did not pause");
        }
    }
    let track_id = track.id.clone();
    let is_ending = playing && track.duration_ms > 0 && position_ms + 3000 >= track.duration_ms;
    let stored = crate::playlists::is_liked(state, &track.id);
    let liked = remote_like(&track.id, payload.liked).unwrap_or(stored);
    if liked != stored {
        if let Err(error) = crate::playlists::set_liked(state, &track, liked) {
            tracing::warn!(%error, "like sync failed");
        }
    }
    let now = now_ms();
    let lag = payload
        .sent_at
        .map(|sent| now - sent)
        .filter(|lag| (0..5000).contains(lag))
        .unwrap_or(0);
    if lag > 1000 {
        tracing::info!(lag_ms = lag, "browser state arrived late");
    }
    let playing_now = NowPlaying {
        track: Some(track),
        is_playing: playing,
        position_ms,
        updated_at: now - lag,
        shuffle: previous.shuffle,
        repeat: payload.repeat.unwrap_or(previous.repeat),
        volume: previous.volume,
        liked,
        track_gain: previous.track_gain,
    };
    if let Ok(mut slot) = state.now_playing.write() {
        *slot = playing_now.clone();
    }
    crate::events::emit(app, crate::events::Event::NowPlaying(playing_now));
    if is_ending {
        let should_advance = crate::commands::queue::lock(state)
            .map(|mut slot| slot.should_advance(&track_id))
            .unwrap_or(false);
        if should_advance {
            if let Err(error) = crate::commands::media::next_from(app) {
                tracing::warn!(%error, "queued song did not start");
            }
        }
    }
}

fn is_stale(sent_at: Option<i64>, latest: i64, now: i64) -> bool {
    sent_at.is_some_and(|sent| sent < latest || now - sent >= STALE_STATE_MS)
}

fn remote_like(track_id: &str, reported: Option<bool>) -> Option<bool> {
    static LAST: std::sync::Mutex<Option<(String, bool)>> = std::sync::Mutex::new(None);
    let reported = reported?;
    let mut last = LAST.lock().ok()?;
    let previous = last
        .as_ref()
        .filter(|(id, _)| id == track_id)
        .map(|(_, value)| *value);
    *last = Some((track_id.to_string(), reported));
    match previous {
        Some(before) if before != reported => Some(reported),
        None if reported => Some(true),
        _ => None,
    }
}

fn broadcast(state: &AppState, payload: serde_json::Value) -> Result<()> {
    if CONNECTED.load(Ordering::SeqCst) == 0 {
        return Err(AppError::Message(
            "browser extension is not connected".into(),
        ));
    }
    state
        .bridge_tx
        .send(payload.to_string())
        .map(|_| ())
        .map_err(|_| AppError::Message("browser extension is not connected".into()))
}

pub fn send_command(state: &AppState, action: &str) -> Result<()> {
    broadcast(
        state,
        serde_json::json!({ "type": "command", "action": action }),
    )
}

pub fn send_open(state: &AppState, url: &str) -> Result<()> {
    OPENED_AT.store(now_ms(), Ordering::SeqCst);
    broadcast(
        state,
        serde_json::json!({
            "type": "command",
            "action": "open",
            "url": url,
            "newTab": state.settings().player.new_tab,
        }),
    )
}

pub fn send_action(state: &AppState, action: &str, extra: serde_json::Value) -> Result<()> {
    let mut payload = serde_json::json!({ "type": "command", "action": action });
    if let (Some(target), Some(fields)) = (payload.as_object_mut(), extra.as_object()) {
        target.extend(fields.clone());
    }
    broadcast(state, payload)
}

pub fn send_seek(state: &AppState, position_ms: u64) -> Result<()> {
    broadcast(
        state,
        serde_json::json!({ "type": "command", "action": "seek", "positionMs": position_ms }),
    )
}

fn token_path(app: &AppHandle) -> PathBuf {
    let base = app
        .path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&base);
    base.join("browser-token")
}

fn read_token(app: &AppHandle) -> String {
    let path = token_path(app);
    if let Ok(value) = std::fs::read_to_string(&path) {
        let trimmed = value.trim().to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let _ = std::fs::write(&path, &token);
    tracing::info!(path = %path.display(), "browser bridge token created");
    token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_or_out_of_order_states_are_stale() {
        assert!(!super::is_stale(None, 9_000, 10_000));
        assert!(!super::is_stale(Some(9_000), 9_000, 10_000));
        assert!(super::is_stale(Some(8_000), 9_000, 10_000));
        assert!(super::is_stale(Some(4_000), 0, 10_000));
    }

    #[test]
    fn the_socket_refuses_oversized_messages() {
        let config = socket_config();
        assert_eq!(config.max_message_size, Some(MAX_MESSAGE_BYTES));
        assert_eq!(config.max_frame_size, Some(MAX_MESSAGE_BYTES));
        const { assert!(MAX_MESSAGE_BYTES > 2 * 1024 * 1024) };
    }

    #[test]
    fn a_paused_tab_does_not_cover_a_local_song() {
        assert!(local_keeps_the_screen(true, false, 60_000));
        assert!(!local_keeps_the_screen(false, false, 60_000));
    }

    #[test]
    fn a_late_browser_report_does_not_cut_the_local_song() {
        assert!(local_keeps_the_screen(true, true, 0));
        assert!(local_keeps_the_screen(true, true, LOCAL_GRACE_MS - 1));
        assert!(!local_keeps_the_screen(true, true, LOCAL_GRACE_MS));
        assert!(!local_keeps_the_screen(false, true, 0));
    }

    #[test]
    fn a_song_still_opening_in_the_browser_is_quieted() {
        assert!(must_quiet(false, 3000));
        assert!(must_quiet(true, OPENING_MS));
        assert!(!must_quiet(false, OPENING_MS));
        assert!(!must_quiet(false, now_ms()));
    }
}
