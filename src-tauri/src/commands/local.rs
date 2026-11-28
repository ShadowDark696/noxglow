use crate::contract::Track;
use crate::error::{AppError, Result};
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn local_add_folder(state: State<'_, Arc<AppState>>, path: String) -> Result<Vec<Track>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || crate::sources::local::add_folder(&state, &path))
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
}

#[tauri::command]
pub async fn local_pick_folder(
    app: AppHandle,
    window: tauri::WebviewWindow,
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<Track>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let Some(picked) = app
            .dialog()
            .file()
            .set_parent(&window)
            .blocking_pick_folder()
        else {
            return Ok(Vec::new());
        };
        let path = picked
            .into_path()
            .map_err(|error| AppError::Message(error.to_string()))?;
        crate::sources::local::add_folder(&state, &path.to_string_lossy())
    })
    .await
    .map_err(|error| AppError::Message(error.to_string()))?
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_folder_is_rejected() {
        let error = crate::sources::local::folder("C:/noxglow-folder-that-does-not-exist")
            .expect_err("missing folder");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn empty_folder_is_rejected() {
        assert!(crate::sources::local::folder("").is_err());
    }

    #[test]
    fn existing_folder_is_accepted() {
        let dir = std::env::temp_dir();
        assert!(crate::sources::local::folder(&dir.to_string_lossy()).is_ok());
    }
}
