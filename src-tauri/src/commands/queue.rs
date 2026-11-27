use crate::contract::Track;
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

pub fn publish(app: &AppHandle, state: &AppState, items: Vec<Track>) {
    if let Ok(mut slot) = state.up_next.lock() {
        *slot = items.clone();
    }
    events::emit(app, Event::UpNext(items));
}

fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, Vec<Track>>> {
    state
        .up_next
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
    if from >= slot.len() || to >= slot.len() || from == to {
        return Err(AppError::InvalidInput("queue index out of range".into()));
    }
    let track = slot.remove(from);
    slot.insert(to, track);
    let items = slot.clone();
    drop(slot);
    publish(&app, &state, items.clone());
    Ok(items)
}

#[tauri::command]
pub fn queue_remove(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    index: usize,
) -> Result<Vec<Track>> {
    let mut slot = lock(&state)?;
    if index >= slot.len() {
        return Err(AppError::InvalidInput("queue index out of range".into()));
    }
    slot.remove(index);
    let items = slot.clone();
    drop(slot);
    publish(&app, &state, items.clone());
    Ok(items)
}
