pub mod browser_bridge;
pub mod conflict;
pub mod pipeline;

#[cfg(target_os = "macos")]
mod applescript;
#[cfg(target_os = "windows")]
mod gsmtc;
#[cfg(target_os = "linux")]
mod mpris;

use crate::contract::{NowPlaying, RepeatMode};
use crate::error::Result;
use crate::events::{self, Event};
use crate::state::{now_ms, AppState};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub trait MediaSource: Send + Sync {
    fn now_playing(&self) -> Result<NowPlaying>;
    fn artwork(&self) -> Option<Vec<u8>>;
    fn play_pause(&self) -> Result<()>;
    fn next(&self) -> Result<()>;
    fn previous(&self) -> Result<()>;
    fn seek(&self, position_ms: u64) -> Result<()>;
    fn set_shuffle(&self, value: bool) -> Result<()>;
    fn set_repeat(&self, value: RepeatMode) -> Result<()>;
    fn playing_elsewhere(&self) -> Option<String> {
        None
    }
    fn pause_elsewhere(&self) -> Result<()> {
        Ok(())
    }
}

pub fn current() -> &'static dyn MediaSource {
    #[cfg(target_os = "windows")]
    {
        &gsmtc::WINDOWS_MEDIA
    }
    #[cfg(target_os = "macos")]
    {
        &applescript::AppleScriptMedia
    }
    #[cfg(target_os = "linux")]
    {
        &mpris::MprisMedia
    }
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let source = current();
        let mut last_key = String::new();
        loop {
            if is_browser_active(&app) || is_local_active(&app) {
                check_conflict(&app, source).await;
                tokio::time::sleep(Duration::from_millis(1500)).await;
                continue;
            }
            conflict::clear();
            let snapshot = tokio::task::spawn_blocking(move || source.now_playing()).await;
            match snapshot {
                Ok(Ok(mut playing)) => {
                    let key = track_key(&playing);
                    let changed = key != last_key;
                    if changed {
                        last_key = key;
                        let artwork = tokio::task::spawn_blocking(move || source.artwork())
                            .await
                            .ok()
                            .flatten();
                        handle_change(&app, &mut playing, artwork);
                    }
                    publish(&app, playing);
                }
                Ok(Err(error)) => {
                    if !matches!(error, crate::error::AppError::NoSession) {
                        tracing::debug!(%error, "media session read failed");
                    }
                    if !last_key.is_empty() {
                        last_key.clear();
                        publish(&app, NowPlaying::default());
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "media polling task failed");
                }
            }
            let idle =
                last_key.is_empty() && !app.state::<Arc<AppState>>().now_playing().is_playing;
            tokio::time::sleep(if idle {
                Duration::from_millis(3000)
            } else {
                Duration::from_millis(1000)
            })
            .await;
        }
    });
}

async fn check_conflict(app: &AppHandle, source: &'static dyn MediaSource) {
    let here = app.state::<Arc<AppState>>().now_playing();
    if !here.is_playing {
        return;
    }
    let other = tokio::task::spawn_blocking(move || source.playing_elsewhere())
        .await
        .ok()
        .flatten();
    let Some(there) = other else {
        conflict::clear();
        return;
    };
    if !conflict::should_raise(&there) {
        return;
    }
    let label = here
        .track
        .as_ref()
        .map(|track| track.source.as_str().to_string())
        .unwrap_or_default();
    tracing::info!(here = %label, there = %there, "music playing in two places");
    events::emit(
        app,
        Event::Conflict(crate::contract::Conflict { here: label, there }),
    );
}

fn is_browser_active(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>().browser_is_active()
}

fn is_local_active(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>()
        .local_active
        .load(std::sync::atomic::Ordering::SeqCst)
}

fn track_key(playing: &NowPlaying) -> String {
    match &playing.track {
        Some(track) => format!(
            "{}|{}|{}|{}",
            track.source.as_str(),
            track.id,
            track.title,
            track.artist
        ),
        None => String::new(),
    }
}

pub fn same_song(first: &crate::contract::Track, second: &crate::contract::Track) -> bool {
    let clean = |text: &str| text.trim().to_lowercase();
    clean(&first.title) == clean(&second.title) && clean(&first.artist) == clean(&second.artist)
}

fn handle_change(app: &AppHandle, playing: &mut NowPlaying, artwork: Option<Vec<u8>>) {
    let state = app.state::<Arc<AppState>>().inner().clone();
    state
        .browser_active_until
        .store(0, std::sync::atomic::Ordering::SeqCst);
    let is_same_song = state
        .now_playing()
        .track
        .as_ref()
        .zip(playing.track.as_ref())
        .is_some_and(|(active, incoming)| same_song(active, incoming));
    if is_same_song {
        return;
    }
    let (generation, token) = state.begin_song();
    if let Some(track) = playing.track.clone() {
        tracing::info!(title = %track.title, artist = %track.artist, source = track.source.as_str(), "track changed");
        if let Ok(mut current) = state.now_playing.write() {
            if let Some(track) = playing.track.as_ref() {
                playing.liked = crate::playlists::is_liked(&state, &track.id);
            }
            *current = playing.clone();
        }
        pipeline::spawn(app.clone(), track, artwork, generation, token);
    }
    events::emit(app, Event::NowPlaying(playing.clone()));
}

fn publish(app: &AppHandle, mut playing: NowPlaying) {
    let state = app.state::<Arc<AppState>>();
    if !state.browser_is_active() {
        if let Ok(mut current) = state.now_playing.write() {
            playing.volume = current.volume;
            if current.track.as_ref().map(|track| track.id.clone())
                == playing.track.as_ref().map(|track| track.id.clone())
            {
                playing.shuffle = current.shuffle;
                playing.repeat = current.repeat;
                if let (Some(incoming), Some(existing)) =
                    (playing.track.as_mut(), current.track.as_ref())
                {
                    if incoming.artwork_url.is_none() {
                        incoming.artwork_url = existing.artwork_url.clone();
                    }
                }
            }
            *current = playing.clone();
        }
        let now = now_ms();
        let mut outgoing = playing;
        if outgoing.is_playing {
            let elapsed = (now - outgoing.updated_at).max(0) as u64;
            let limit = outgoing
                .track
                .as_ref()
                .map(|track| track.duration_ms)
                .filter(|duration| *duration > 0)
                .unwrap_or(u64::MAX);
            outgoing.position_ms = (outgoing.position_ms + elapsed).min(limit);
        }
        outgoing.updated_at = now;
        events::emit(app, Event::NowPlaying(outgoing));
    }
}
