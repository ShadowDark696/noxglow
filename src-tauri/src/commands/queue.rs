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

fn reorder_items(items: &mut Vec<Track>, from: usize, to: usize) -> Result<()> {
    if from >= items.len() || to >= items.len() || from == to {
        return Err(AppError::InvalidInput("queue index out of range".into()));
    }
    let track = items.remove(from);
    items.insert(to, track);
    Ok(())
}

fn remove_item(items: &mut Vec<Track>, index: usize) -> Result<()> {
    if index >= items.len() {
        return Err(AppError::InvalidInput("queue index out of range".into()));
    }
    items.remove(index);
    Ok(())
}

#[tauri::command]
pub fn queue_reorder(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    from: usize,
    to: usize,
) -> Result<Vec<Track>> {
    let mut slot = lock(&state)?;
    reorder_items(&mut slot, from, to)?;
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
    remove_item(&mut slot, index)?;
    let items = slot.clone();
    drop(slot);
    publish(&app, &state, items.clone());
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Local,
            title: id.into(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    #[test]
    fn reorder_moves_a_track_down() {
        let mut items = vec![track("a"), track("b"), track("c")];
        reorder_items(&mut items, 0, 2).expect("valid move");
        assert_eq!(
            items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["b", "c", "a"]
        );
    }

    #[test]
    fn reorder_rejects_out_of_range() {
        let mut items = vec![track("a")];
        assert!(reorder_items(&mut items, 0, 4).is_err());
        assert!(reorder_items(&mut items, 4, 0).is_err());
    }

    #[test]
    fn reorder_rejects_same_index() {
        let mut items = vec![track("a"), track("b")];
        assert!(reorder_items(&mut items, 1, 1).is_err());
    }

    #[test]
    fn remove_drops_the_right_track() {
        let mut items = vec![track("a"), track("b")];
        remove_item(&mut items, 0).expect("valid removal");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "b");
    }

    #[test]
    fn remove_from_empty_queue_is_an_error() {
        let mut items: Vec<Track> = Vec::new();
        let error = remove_item(&mut items, 0).expect_err("empty queue");
        assert_eq!(error.code(), "invalid-input");
    }
}
