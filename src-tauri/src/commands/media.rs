use crate::contract::{NowPlaying, RepeatMode, SourceId, Track};
use crate::error::Result;
use crate::events::{self, Event};
use crate::media;
use crate::state::{now_ms, AppState};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

fn state_of(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

fn own_track(current: &NowPlaying) -> Option<Track> {
    current
        .track
        .clone()
        .filter(|track| track.source == SourceId::Local && track.id.starts_with("local:"))
}

fn write(app: &AppHandle, state: &AppState, current: NowPlaying) {
    if let Ok(mut slot) = state.now_playing.write() {
        *slot = current.clone();
    }
    events::emit(app, Event::NowPlaying(current));
}

pub fn toggle_from(app: &AppHandle) -> Result<()> {
    let state = state_of(app);
    let current = state.now_playing();
    if let Some(track) = own_track(&current) {
        if state.local_player.status().finished {
            return crate::sources::play::play(app, &state, &track);
        }
        if current.is_playing {
            state.local_player.pause()?;
        } else {
            state.local_player.resume()?;
            state
                .local_active
                .store(true, std::sync::atomic::Ordering::SeqCst);
        }
        let mut updated = current;
        updated.is_playing = !updated.is_playing;
        updated.updated_at = now_ms();
        write(app, &state, updated);
        return Ok(());
    }
    if state.browser_is_active() {
        return crate::media::browser_bridge::send_command(&state, "play-pause");
    }
    media::current().play_pause()
}

pub fn pause_from(app: &AppHandle) -> Result<()> {
    let state = state_of(app);
    let current = state.now_playing();
    if own_track(&current).is_some() {
        state.local_player.pause()?;
        let mut updated = current;
        updated.is_playing = false;
        updated.updated_at = now_ms();
        write(app, &state, updated);
        return Ok(());
    }
    if state.now_playing().is_playing {
        if state.browser_is_active() {
            return crate::media::browser_bridge::send_command(&state, "pause");
        }
        media::current().play_pause()?;
    }
    Ok(())
}

fn play_from_queue(app: &AppHandle, state: &AppState, track: Track) -> Result<()> {
    state
        .queue_hold_until
        .store(now_ms() + 10_000, std::sync::atomic::Ordering::SeqCst);
    if let Err(error) = crate::sources::play::play(app, state, &track) {
        state
            .queue_hold_until
            .store(0, std::sync::atomic::Ordering::SeqCst);
        return Err(error);
    }
    let items = crate::commands::queue::lock(state)
        .map(|slot| slot.snapshot())
        .unwrap_or_default();
    events::emit(app, Event::UpNext(items));
    Ok(())
}

pub fn next_from(app: &AppHandle) -> Result<()> {
    let state = state_of(app);
    let current = state.now_playing();
    let mut failure = None;
    while let Some(track) = crate::commands::queue::lock(&state)
        .map(|mut slot| slot.take_next())
        .unwrap_or_default()
    {
        let is_own = track.source == SourceId::Local;
        let id = track.id.clone();
        match play_from_queue(app, &state, track) {
            Err(error) if is_own => {
                if let Ok(mut slot) = crate::commands::queue::lock(&state) {
                    slot.discard(&id);
                }
                failure = Some(error);
            }
            outcome => return outcome,
        }
    }
    if let Some(error) = failure {
        return Err(error);
    }
    match current.repeat {
        RepeatMode::One => {
            if let Some(track) = current.track {
                return play_from_queue(app, &state, track);
            }
        }
        RepeatMode::All => {
            let wrapped = crate::commands::queue::lock(&state)
                .map(|mut slot| {
                    slot.cycle();
                    slot.take_next()
                })
                .unwrap_or_default();
            if let Some(track) = wrapped {
                return play_from_queue(app, &state, track);
            }
        }
        RepeatMode::Off => {}
    }
    if state.browser_is_active() {
        return crate::media::browser_bridge::send_command(&state, "next");
    }
    media::current().next()
}

pub fn previous_from(app: &AppHandle) -> Result<()> {
    let state = state_of(app);
    let current = state.now_playing();
    let previous = crate::commands::queue::lock(&state)
        .map(|mut slot| {
            slot.take_previous().or_else(|| {
                if current.repeat == RepeatMode::All {
                    slot.cycle();
                    slot.take_last()
                } else {
                    None
                }
            })
        })
        .unwrap_or_default();
    if let Some(track) = previous {
        return play_from_queue(app, &state, track);
    }
    if state.browser_is_active() {
        return crate::media::browser_bridge::send_command(&state, "previous");
    }
    media::current().previous()
}

pub fn set_volume_from(app: &AppHandle, volume: f64, _current: &NowPlaying) -> Result<()> {
    let state = state_of(app);
    set_volume_impl(app, &state, volume)
}

fn clamped_volume(volume: f64) -> f64 {
    if volume.is_nan() {
        return 0.0;
    }
    volume.clamp(0.0, 1.0)
}

fn set_volume_impl(app: &AppHandle, state: &AppState, volume: f64) -> Result<()> {
    let mut current = state.now_playing();
    current.volume = clamped_volume(volume);
    current.updated_at = now_ms();
    if state.browser_is_active() {
        crate::media::browser_bridge::send_action(
            state,
            "volume",
            serde_json::json!({ "volume": current.volume }),
        )?;
    } else {
        state.local_player.set_volume(current.volume)?;
    }
    write(app, state, current);
    Ok(())
}

#[tauri::command]
pub async fn play_pause(app: AppHandle) -> Result<()> {
    toggle_from(&app)
}

#[tauri::command]
pub async fn next(app: AppHandle) -> Result<()> {
    next_from(&app)
}

#[tauri::command]
pub async fn previous(app: AppHandle) -> Result<()> {
    previous_from(&app)
}

#[tauri::command]
pub async fn seek(app: AppHandle, position_ms: u64) -> Result<()> {
    let state = state_of(&app);
    let current = state.now_playing();
    if let Some(track) = own_track(&current) {
        if state.local_player.status().finished {
            crate::sources::play::play(&app, &state, &track)?;
            return state.local_player.seek(position_ms);
        }
        state.local_player.seek(position_ms)?;
        let mut updated = current;
        updated.position_ms = position_ms;
        updated.updated_at = now_ms();
        write(&app, &state, updated);
        return Ok(());
    }
    if state.browser_is_active() {
        return crate::media::browser_bridge::send_seek(&state, position_ms);
    }
    media::current().seek(position_ms)
}

#[tauri::command]
pub async fn set_volume(app: AppHandle, volume: f64) -> Result<()> {
    let state = state_of(&app);
    set_volume_impl(&app, &state, volume)
}

#[tauri::command]
pub async fn set_shuffle(app: AppHandle, value: bool) -> Result<()> {
    let state = state_of(&app);
    let mut current = state.now_playing();
    current.shuffle = value;
    current.updated_at = now_ms();
    write(&app, &state, current);
    if let Ok(mut slot) = crate::commands::queue::lock(&state) {
        slot.set_shuffle(value);
        let items = slot.snapshot();
        drop(slot);
        events::emit(&app, Event::UpNext(items));
    }
    if state.browser_is_active() {
        let action = if value { "shuffle-on" } else { "shuffle-off" };
        return crate::media::browser_bridge::send_command(&state, action);
    }
    media::current().set_shuffle(value).or(Ok(()))
}

#[tauri::command]
pub async fn set_repeat(app: AppHandle, value: RepeatMode) -> Result<()> {
    let state = state_of(&app);
    let mut current = state.now_playing();
    current.repeat = value;
    current.updated_at = now_ms();
    write(&app, &state, current);
    if state.browser_is_active() {
        return crate::media::browser_bridge::send_action(
            &state,
            "repeat",
            serde_json::json!({ "mode": value }),
        );
    }
    media::current().set_repeat(value).or(Ok(()))
}

#[tauri::command]
pub async fn like(app: AppHandle, track: Track) -> Result<bool> {
    let state = state_of(&app);
    let mut current = state.now_playing();
    let is_current = current
        .track
        .as_ref()
        .is_some_and(|active| active.id == track.id);
    let liked = if is_current {
        !current.liked
    } else {
        !crate::playlists::is_liked(&state, &track.id)
    };
    crate::playlists::set_liked(&state, &track, liked)?;
    if is_current {
        if state.browser_is_active() {
            crate::media::browser_bridge::send_action(
                &state,
                "like",
                serde_json::json!({ "liked": liked }),
            )?;
        }
        current.liked = liked;
        current.updated_at = now_ms();
        write(&app, &state, current);
    }
    Ok(liked)
}

#[tauri::command]
pub async fn liked_tracks(state: State<'_, Arc<AppState>>) -> Result<Vec<Track>> {
    crate::playlists::liked_tracks(state.inner())
}

#[tauri::command]
pub async fn resolve_conflict(app: AppHandle, keep: crate::contract::ConflictChoice) -> Result<()> {
    use crate::contract::ConflictChoice;
    match keep {
        ConflictChoice::Here => {
            let here_is_browser = state_of(&app)
                .now_playing()
                .track
                .is_some_and(|track| track.source.is_browser());
            tokio::task::spawn_blocking(move || media::current().pause_elsewhere(here_is_browser))
                .await
                .map_err(|error| crate::error::AppError::Message(error.to_string()))??;
        }
        ConflictChoice::There => pause_from(&app)?,
        ConflictChoice::Both => crate::media::conflict::keep_both(),
    }
    Ok(())
}

#[tauri::command]
pub async fn history_list(
    state: State<'_, Arc<AppState>>,
    limit: Option<u32>,
    page: Option<u32>,
    filter: Option<String>,
) -> Result<Vec<crate::contract::HistoryEntry>> {
    let limit = limit.unwrap_or(100).clamp(1, 500);
    crate::playlists::history::list(state.inner(), limit, page.unwrap_or(0), filter.as_deref())
}

#[tauri::command]
pub async fn history_clear(state: State<'_, Arc<AppState>>, before: Option<i64>) -> Result<u32> {
    crate::playlists::history::clear(state.inner())?;
    crate::playlists::plays::clear(state.inner(), before)
}

#[tauri::command]
pub async fn history_stats(
    state: State<'_, Arc<AppState>>,
    range: crate::contract::HistoryRange,
) -> Result<crate::contract::HistoryStats> {
    crate::playlists::plays::stats(state.inner(), range)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_above_one_is_clamped() {
        assert_eq!(clamped_volume(4.2), 1.0);
    }

    #[test]
    fn negative_volume_is_clamped() {
        assert_eq!(clamped_volume(-1.5), 0.0);
    }

    #[test]
    fn nan_volume_becomes_silence() {
        assert_eq!(clamped_volume(f64::NAN), 0.0);
    }

    #[test]
    fn volume_inside_range_is_kept() {
        assert_eq!(clamped_volume(0.42), 0.42);
    }
}
