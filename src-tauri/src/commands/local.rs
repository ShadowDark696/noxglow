use crate::contract::{LocalFolderAdded, LocalFolders};
use crate::error::{AppError, Result};
use crate::sources::folders;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
}

#[tauri::command]
pub async fn local_folders(state: State<'_, Arc<AppState>>) -> Result<LocalFolders> {
    let state = state.inner().clone();
    blocking(move || folders::list(&state)).await
}

#[tauri::command]
pub async fn local_add_folder(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<LocalFolderAdded> {
    let state = state.inner().clone();
    blocking(move || folders::add(&app, &state, &path)).await
}

#[tauri::command]
pub async fn local_remove_folder(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: Option<String>,
) -> Result<LocalFolders> {
    let state = state.inner().clone();
    blocking(move || folders::remove(&app, &state, path.as_deref())).await
}

#[tauri::command]
pub async fn local_pick_folder(
    app: AppHandle,
    window: tauri::WebviewWindow,
    state: State<'_, Arc<AppState>>,
) -> Result<Option<LocalFolderAdded>> {
    let state = state.inner().clone();
    blocking(move || {
        let Some(picked) = app
            .dialog()
            .file()
            .set_parent(&window)
            .blocking_pick_folder()
        else {
            return Ok(None);
        };
        let path = picked
            .into_path()
            .map_err(|error| AppError::Message(error.to_string()))?;
        folders::add(&app, &state, &path.to_string_lossy()).map(Some)
    })
    .await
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
