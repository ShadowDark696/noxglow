use crate::contract::{SearchResult, SourceId, Track};
use crate::error::Result;
use crate::sources;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn search(
    state: State<'_, Arc<AppState>>,
    query: String,
    source: SourceId,
) -> Result<SearchResult> {
    sources::search(state.inner(), &query, source).await
}

#[tauri::command]
pub async fn play_track(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    track: Track,
) -> Result<()> {
    let state = state.inner().clone();
    state
        .queue_hold_until
        .store(0, std::sync::atomic::Ordering::SeqCst);
    tracing::info!(title = %track.title, id = %track.id, "play requested from the app");
    let track = with_video_id(&state, track).await;
    let result = sources::play::play(&app, &state, &track);
    if let Err(error) = &result {
        tracing::warn!(%error, title = %track.title, "play failed");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eleven_character_ids_are_video_ids() {
        assert!(is_video_id("dQw4w9WgXcQ"));
        assert!(is_video_id("a_b-c_D1234"));
    }

    #[test]
    fn short_ids_are_not_video_ids() {
        assert!(!is_video_id("dQw4w9WgXc"));
        assert!(!is_video_id(""));
    }

    #[test]
    fn ids_with_spaces_are_not_video_ids() {
        assert!(!is_video_id("dQw4w9WgX Q"));
    }
}

fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

pub async fn with_video_id(state: &AppState, mut track: Track) -> Track {
    if matches!(track.source, SourceId::Apple | SourceId::Auto) {
        if let Some(id) = sources::youtube_video::search_id(&state.http, &track).await {
            track.id = format!("ytmusic:{id}");
            track.source = SourceId::Ytmusic;
            return track;
        }
        track.source = SourceId::Ytmusic;
    }
    if track.source != SourceId::Ytmusic || is_video_id(track.id.trim_start_matches("ytmusic:")) {
        return track;
    }
    let query = format!("{} {}", track.title, track.artist);
    let Ok(found) = sources::ytmusic::search(&state.http, query.trim()).await else {
        return track;
    };
    let title = track.title.to_lowercase();
    let best = found
        .top
        .iter()
        .find(|candidate| candidate.title.to_lowercase() == title)
        .or_else(|| found.top.first());
    if let Some(best) = best {
        track.id = best.id.clone();
    }
    track
}

#[tauri::command]
pub async fn play_album(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    album_id: String,
    source: SourceId,
) -> Result<()> {
    let state = state.inner().clone();
    if matches!(source, SourceId::Apple | SourceId::Auto) {
        if let Some(found) = youtube_album(&state, &album_id).await {
            return sources::play::play_album(&app, &state, &found, SourceId::Ytmusic);
        }
    }
    sources::play::play_album(&app, &state, &album_id, source)
}

async fn youtube_album(state: &AppState, album_id: &str) -> Option<String> {
    let term = sources::itunes_search::album_term(&state.http, album_id).await?;
    let found = sources::ytmusic::search(&state.http, &term).await.ok()?;
    found.albums.into_iter().next().map(|album| album.id)
}
