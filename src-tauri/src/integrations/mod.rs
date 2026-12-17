pub mod discord;
pub mod keys;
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
    track: Option<crate::contract::Track>,
}

pub fn ready() -> crate::contract::IntegrationsReady {
    crate::contract::IntegrationsReady {
        lastfm: lastfm::configured(),
        listenbrainz: listenbrainz::configured(),
        discord: discord::app_id().is_some(),
        lastfm_user: keys::get().lastfm_user,
        listenbrainz_user: keys::get().listenbrainz_user,
        discord_app_id: discord::app_id().unwrap_or_default(),
    }
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let mut watch = Watch {
            key: String::new(),
            started_at: 0,
            discord_key: String::new(),
            track: None,
        };
        if let Ok(dir) = app.path().app_config_dir() {
            keys::load(dir.join("integrations.json"));
        }
        let mut discord_id = discord::app_id();
        let mut discord = discord_id.as_ref().and_then(|_| discord::Discord::start());
        let mut interval = tokio::time::interval(Duration::from_millis(2000));
        loop {
            interval.tick().await;
            let current = state.now_playing();
            let settings = state.settings();
            let wanted = discord::app_id();
            if wanted != discord_id {
                discord_id = wanted;
                discord = discord_id.as_ref().and_then(|_| discord::Discord::start());
                watch.discord_key.clear();
            }
            let Some(track) = current.track.clone() else {
                continue;
            };
            if watch.key != track.id {
                let now = now_ms();
                scrobble_previous(&state, &watch, now).await;
                watch.key = track.id.clone();
                watch.started_at = now / 1000;
                watch.track = Some(track.clone());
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

const MIN_SCROBBLE_MS: i64 = 30_000;

fn scrobble_target(watch: &Watch, now: i64) -> Option<&crate::contract::Track> {
    if watch.key.is_empty() || now - watch.started_at * 1000 < MIN_SCROBBLE_MS {
        return None;
    }
    watch
        .track
        .as_ref()
        .filter(|previous| previous.id == watch.key)
}

async fn scrobble_previous(state: &AppState, watch: &Watch, now: i64) {
    let Some(previous) = scrobble_target(watch, now) else {
        return;
    };
    let settings = state.settings();
    if settings.integrations.lastfm && lastfm::configured() {
        if let Err(error) = lastfm::scrobble(&state.http, previous, watch.started_at).await {
            tracing::debug!(%error, "lastfm scrobble failed");
        }
    }
    if settings.integrations.listenbrainz && listenbrainz::configured() {
        if let Err(error) = listenbrainz::listen(&state.http, previous, watch.started_at).await {
            tracing::debug!(%error, "listenbrainz scrobble failed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{SourceId, Track};

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Spotify,
            title: "Song".into(),
            artist: "Band".into(),
            album: "Album".into(),
            artwork_url: None,
            duration_ms: 200_000,
            explicit: false,
        }
    }

    fn watch(id: &str, started_at: i64) -> Watch {
        Watch {
            key: id.into(),
            started_at,
            discord_key: String::new(),
            track: Some(track(id)),
        }
    }

    #[test]
    fn the_previous_track_is_scrobbled_after_thirty_seconds() {
        let watched = watch("a", 100);
        assert!(scrobble_target(&watched, 100_000 + 29_999).is_none());
        let target = scrobble_target(&watched, 100_000 + 30_000).expect("scrobble");
        assert_eq!(target.id, "a");
    }

    #[test]
    fn a_fresh_watch_has_nothing_to_scrobble() {
        let watched = Watch {
            key: String::new(),
            started_at: 0,
            discord_key: String::new(),
            track: None,
        };
        assert!(scrobble_target(&watched, 600_000).is_none());
    }

    #[test]
    fn a_stored_track_that_does_not_match_the_key_is_skipped() {
        let mut watched = watch("a", 100);
        watched.track = Some(track("b"));
        assert!(scrobble_target(&watched, 600_000).is_none());
    }
}
