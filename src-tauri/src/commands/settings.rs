use crate::contract::{Settings, SourceId};
use crate::error::Result;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    patch: serde_json::Value,
) -> Result<Settings> {
    let state = state.inner().clone();
    let mut current = state.settings();
    crate::settings::apply_patch(&mut current, patch)?;
    crate::settings::save(&state.config_dir, &current)?;
    if let Ok(mut slot) = state.settings.write() {
        *slot = current.clone();
    }
    events::emit(&app, Event::Settings(current.clone()));
    crate::windows::edge::set_visible(&app, current.edge.enabled);
    if let Some(window) = app.get_webview_window(crate::windows::wallpaper::LABEL) {
        if current.wallpaper.enabled {
            let _ = window.show();
        } else {
            let _ = window.hide();
        }
    }
    Ok(current)
}

#[tauri::command]
pub fn set_source(app: AppHandle, state: State<'_, Arc<AppState>>, source: SourceId) -> Result<()> {
    let state = state.inner().clone();
    state
        .local_active
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let mut current = state.settings();
    current.source = source;
    crate::settings::save(&state.config_dir, &current)?;
    if let Ok(mut slot) = state.settings.write() {
        *slot = current.clone();
    }
    events::emit(&app, Event::Settings(current));
    Ok(())
}
