pub mod browser_bridge;
pub mod conflict;
pub mod pipeline;
mod prefetch;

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
    fn playing_elsewhere(&self, _here_is_browser: bool) -> Option<String> {
        None
    }
    fn pause_elsewhere(&self, _here_is_browser: bool) -> Result<()> {
        Ok(())
    }
    fn unconfirmed_browser(&self) -> Option<String> {
        None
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
        let mut hinted = false;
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
                    if !hinted {
                        hinted = hint_browser(&app, source).await;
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
    let here_is_browser = here
        .track
        .as_ref()
        .is_some_and(|track| track.source.is_browser());
    let other = tokio::task::spawn_blocking(move || source.playing_elsewhere(here_is_browser))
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

async fn hint_browser(app: &AppHandle, source: &'static dyn MediaSource) -> bool {
    let found = tokio::task::spawn_blocking(move || source.unconfirmed_browser())
        .await
        .ok()
        .flatten();
    let Some(browser) = found else {
        return false;
    };
    tracing::info!(%browser, "browser playing without the extension");
    events::emit(app, Event::BrowserHint(browser));
    true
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

fn normalize_title(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn same_title(first: &str, second: &str) -> bool {
    let left = normalize_title(first);
    let right = normalize_title(second);
    if left.is_empty() || right.is_empty() {
        return false;
    }
    left == right
        || left.starts_with(&format!("{right} "))
        || right.starts_with(&format!("{left} "))
}

pub fn is_browser_app(app_id: &str) -> bool {
    let lower = app_id.to_ascii_lowercase();
    crate::contract::BROWSER_APPS
        .iter()
        .any(|name| lower.contains(name))
}

pub fn resolve_browser_source(
    app_id: &str,
    title: &str,
    reported: Option<(crate::contract::SourceId, String)>,
) -> Option<crate::contract::SourceId> {
    if !is_browser_app(app_id) {
        return Some(crate::contract::SourceId::from_app_id(app_id));
    }
    let (source, reported_title) = reported?;
    if source == crate::contract::SourceId::Auto || !same_title(title, &reported_title) {
        return None;
    }
    Some(source)
}

pub struct Candidate {
    pub app_id: String,
    pub title: String,
    pub playing: bool,
    pub sticky: bool,
}

pub fn choose_candidate(
    candidates: &[Candidate],
    reported: Option<(crate::contract::SourceId, String)>,
) -> Option<usize> {
    let mut ranked: Vec<(bool, bool, usize)> = Vec::new();
    for (index, candidate) in candidates.iter().enumerate() {
        if resolve_browser_source(&candidate.app_id, &candidate.title, reported.clone()).is_none() {
            continue;
        }
        ranked.push((candidate.sticky, candidate.playing, index));
    }
    ranked.sort();
    ranked.last().map(|(_, _, index)| *index)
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
        prefetch::maybe(app, &outgoing);
        events::emit(app, Event::NowPlaying(outgoing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn candidate(app_id: &str, title: &str, playing: bool) -> Candidate {
        Candidate {
            app_id: app_id.into(),
            title: title.into(),
            playing,
            sticky: false,
        }
    }

    #[test]
    fn a_tiktok_tab_never_becomes_youtube_music() {
        let reported = Some((SourceId::Ytmusic, "Song X".to_string()));
        assert_eq!(
            resolve_browser_source("brave.exe", "TikTok video", reported.clone()),
            None
        );
        assert_eq!(
            resolve_browser_source("chrome.exe", "Song X", reported),
            Some(SourceId::Ytmusic)
        );
    }

    #[test]
    fn a_browser_without_the_extension_is_ignored() {
        assert_eq!(resolve_browser_source("brave.exe", "Song X", None), None);
        assert_eq!(
            resolve_browser_source("spotify.exe", "Song X", None),
            Some(SourceId::Spotify)
        );
    }

    #[test]
    fn titles_match_across_browser_suffixes() {
        assert!(same_title("Song X", "Song X - Artist"));
        assert!(same_title("Song X (Official Video)", "song x"));
        assert!(!same_title("TikTok video", "Song X"));
        assert!(!same_title("", "Song X"));
    }

    #[test]
    fn the_extension_tab_wins_over_a_noisy_browser_session() {
        let candidates = [
            candidate("brave.exe", "TikTok video", true),
            candidate("chrome.exe", "Song X", true),
        ];
        let reported = Some((SourceId::Ytmusic, "Song X".to_string()));
        let chosen = choose_candidate(&candidates, reported).expect("a candidate");
        assert_eq!(candidates[chosen].app_id, "chrome.exe");
    }

    #[test]
    fn an_unconfirmed_browser_session_is_never_chosen() {
        let candidates = [candidate("brave.exe", "TikTok video", true)];
        let reported = Some((SourceId::Ytmusic, "Song X".to_string()));
        assert!(choose_candidate(&candidates, reported).is_none());
        assert!(choose_candidate(&candidates, None).is_none());
    }
}
