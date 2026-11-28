pub mod discord;
pub mod lastfm;
pub mod listenbrainz;

use crate::state::{now_ms, AppState};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

struct Watch {
    key: String,
    started_at: i64,
    discord_key: String,
}

pub fn ready() -> crate::contract::IntegrationsReady {
    crate::contract::IntegrationsReady {
        lastfm: lastfm::configured(),
        listenbrainz: listenbrainz::configured(),
        discord: discord::app_id().is_some(),
    }
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let mut watch = Watch {
            key: String::new(),
            started_at: 0,
            discord_key: String::new(),
        };
        let discord = if discord::app_id().is_some() {
            discord::Discord::start()
        } else {
            None
        };
        let mut interval = tokio::time::interval(Duration::from_millis(2000));
        loop {
            interval.tick().await;
            let current = state.now_playing();
            let settings = state.settings();
            let Some(track) = current.track.clone() else {
                continue;
            };
            if watch.key != track.id {
                scrobble_previous(&state, &watch, &track).await;
                watch.key = track.id.clone();
                watch.started_at = now_ms() / 1000;
                if current.is_playing && settings.integrations.lastfm && lastfm::configured() {
                    if let Err(error) = lastfm::now_playing(&state.http, &track).await {
                        tracing::debug!(%error, "lastfm now playing failed");
                    }
                }
                if current.is_playing
                    && settings.integrations.listenbrainz
                    && listenbrainz::configured()
                {
                    if let Err(error) = listenbrainz::now_playing(&state.http, &track).await {
                        tracing::debug!(%error, "listenbrainz now playing failed");
                    }
                }
            }
            if settings.integrations.discord {
                if watch.discord_key != track.title {
                    watch.discord_key = track.title.clone();
                    if let Some(presence) = discord.as_ref() {
                        presence.update(Some(track.clone()));
                    }
                }
            } else if !watch.discord_key.is_empty() {
                watch.discord_key.clear();
                if let Some(presence) = discord.as_ref() {
                    presence.update(None);
                }
            }
        }
    });
}

async fn scrobble_previous(state: &AppState, watch: &Watch, current: &crate::contract::Track) {
    if watch.key.is_empty() || watch.key == current.id {
        return;
    }
    let settings = state.settings();
    let now = now_ms();
    let elapsed = now - watch.started_at * 1000;
    if elapsed < 30_000 {
        return;
    }
    let Some(previous) = state.now_playing().track else {
        return;
    };
    if previous.id != watch.key {
        return;
    }
    if settings.integrations.lastfm && lastfm::configured() {
        if let Err(error) = lastfm::scrobble(&state.http, &previous, watch.started_at).await {
            tracing::debug!(%error, "lastfm scrobble failed");
        }
    }
    if settings.integrations.listenbrainz && listenbrainz::configured() {
        if let Err(error) = listenbrainz::listen(&state.http, &previous, watch.started_at).await {
            tracing::debug!(%error, "listenbrainz scrobble failed");
        }
    }
}
