use crate::contract::Track;
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::queue::Queue;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

pub fn publish(app: &AppHandle, state: &AppState, items: Vec<Track>) {
    let snapshot = if let Ok(mut slot) = state.queue.lock() {
        slot.set_items(items);
        slot.snapshot()
    } else {
        items
    };
    events::emit(app, Event::UpNext(snapshot));
}

pub fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, Queue>> {
    state
        .queue
        .lock()
        .map_err(|_| AppError::Message("queue lock poisoned".into()))
}

#[tauri::command]
pub fn queue_reorder(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    from: usize,
    to: usize,
) -> Result<Vec<Track>> {
    let mut slot = lock(&state)?;
    slot.reorder(from, to)?;
    let items = slot.snapshot();
    drop(slot);
    events::emit(&app, Event::UpNext(items.clone()));
    Ok(items)
}

#[tauri::command]
pub fn queue_remove(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    index: usize,
) -> Result<Vec<Track>> {
    let mut slot = lock(&state)?;
    slot.remove(index)?;
    let items = slot.snapshot();
    drop(slot);
    events::emit(&app, Event::UpNext(items.clone()));
    Ok(items)
}

#[tauri::command]
pub async fn queue_add(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    track: Track,
    next: bool,
) -> Result<Vec<Track>> {
    let state = state.inner().clone();
    enqueue(&app, &state, track, next).await
}

pub async fn enqueue(
    app: &AppHandle,
    state: &AppState,
    track: Track,
    next: bool,
) -> Result<Vec<Track>> {
    let track = crate::commands::search::with_video_id(state, track).await;
    let items = {
        let mut slot = lock(state)?;
        slot.add(track, next);
        slot.snapshot()
    };
    events::emit(app, Event::UpNext(items.clone()));
    Ok(items)
}
