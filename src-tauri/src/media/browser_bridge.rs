use crate::contract::{NowPlaying, Track};
use crate::error::{AppError, Result};
use crate::state::{now_ms, AppState};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio_tungstenite::tungstenite::Message;

const PORT: u16 = 47831;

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
    #[serde(default)]
    position_ms: Option<u64>,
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

async fn handle(stream: tokio::net::TcpStream, app: AppHandle, token: String) -> Result<()> {
    let mut socket = tokio_tungstenite::accept_async(stream)
        .await
        .map_err(|error| AppError::Message(error.to_string()))?;
    let state = app.state::<Arc<AppState>>().inner().clone();
    let mut commands = state.bridge_tx.subscribe();
    let mut authorized = false;
    loop {
        tokio::select! {
            incoming = socket.next() => {
                let Some(message) = incoming else { break };
                let message = message.map_err(|error| AppError::Message(error.to_string()))?;
                if !message.is_text() {
                    continue;
                }
                let Ok(payload) = serde_json::from_str::<Inbound>(message.to_text().unwrap_or_default()) else {
                    continue;
                };
                if payload.kind == "hello" {
                    authorized = payload.token.as_deref() == Some(token.as_str());
                    if !authorized {
                        let _ = socket.close(None).await;
                        break;
                    }
                    continue;
                }
                if !authorized || payload.kind != "state" {
                    continue;
                }
                if let Some(track) = payload.track {
                    publish(&app, &state, track, payload.playing.unwrap_or(false), payload.position_ms.unwrap_or(0));
                }
            }
            command = commands.recv() => {
                let Ok(command) = command else { continue };
                socket.send(Message::Text(command.into())).await
                    .map_err(|error| AppError::Message(error.to_string()))?;
            }
        }
    }
    Ok(())
}

fn publish(app: &AppHandle, state: &AppState, track: Track, playing: bool, position_ms: u64) {
    state.mark_browser_active();
    let previous = state.now_playing();
    let changed = previous.track.as_ref().map(|active| active.id.clone()) != Some(track.id.clone());
    if changed {
        let (generation, token) = state.begin_song();
        crate::media::pipeline::spawn(app.clone(), track.clone(), None, generation, token);
    }
    state
        .local_active
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let playing_now = NowPlaying {
        track: Some(track),
        is_playing: playing,
        position_ms,
        updated_at: now_ms(),
        shuffle: previous.shuffle,
        repeat: previous.repeat,
        volume: previous.volume,
    };
    if let Ok(mut slot) = state.now_playing.write() {
        *slot = playing_now.clone();
    }
    crate::events::emit(app, crate::events::Event::NowPlaying(playing_now));
}

pub fn send_command(state: &AppState, action: &str) -> Result<()> {
    let payload = serde_json::json!({ "type": "command", "action": action }).to_string();
    state
        .bridge_tx
        .send(payload)
        .map(|_| ())
        .map_err(|_| AppError::Message("browser extension is not connected".into()))
}

pub fn send_open(state: &AppState, url: &str) -> Result<()> {
    let payload =
        serde_json::json!({ "type": "command", "action": "open", "url": url }).to_string();
    state
        .bridge_tx
        .send(payload)
        .map(|_| ())
        .map_err(|_| AppError::Message("browser extension is not connected".into()))
}

pub fn send_seek(state: &AppState, position_ms: u64) -> Result<()> {
    let payload = serde_json::json!({
        "type": "command",
        "action": "seek",
        "positionMs": position_ms
    })
    .to_string();
    state
        .bridge_tx
        .send(payload)
        .map(|_| ())
        .map_err(|_| AppError::Message("browser extension is not connected".into()))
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
