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
    let track = with_video_id(&state, track).await;
    sources::play::play(&app, &state, &track)
}

fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

async fn with_video_id(state: &AppState, mut track: Track) -> Track {
    if track.source != crate::contract::SourceId::Ytmusic
        || is_video_id(track.id.trim_start_matches("ytmusic:"))
    {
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
    sources::play::play_album(&app, state.inner(), &album_id, source)
}
