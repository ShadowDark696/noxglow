use crate::contract::{Sticker, StickerSpot};
use crate::error::{AppError, Result};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
}

#[tauri::command]
pub async fn stickers_list(app: AppHandle) -> Result<Vec<Sticker>> {
    blocking(move || crate::stickers::list(&app)).await
}

#[tauri::command]
pub async fn sticker_add(
    app: AppHandle,
    window: tauri::WebviewWindow,
    spot: Option<StickerSpot>,
) -> Result<Option<Sticker>> {
    blocking(move || {
        let Some(picked) = app
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("Image", &EXTENSIONS)
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        let path = picked
            .into_path()
            .map_err(|error| AppError::Message(error.to_string()))?;
        crate::stickers::add(&app, &path, spot.unwrap_or(StickerSpot::Player)).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn sticker_update(app: AppHandle, sticker: Sticker) -> Result<Vec<Sticker>> {
    blocking(move || crate::stickers::update(&app, sticker)).await
}

#[tauri::command]
pub async fn sticker_remove(app: AppHandle, id: String) -> Result<Vec<Sticker>> {
    blocking(move || crate::stickers::remove(&app, &id)).await
}

#[tauri::command]
pub async fn stickers_clear(app: AppHandle) -> Result<Vec<Sticker>> {
    blocking(move || crate::stickers::clear(&app)).await
}

#[tauri::command]
pub fn sticker_url(app: AppHandle, id: String) -> Option<String> {
    crate::stickers::asset_url(&app, &id)
}

#[tauri::command]
pub async fn cut_sticker(app: AppHandle, image_path: String) -> Result<String> {
    blocking(move || {
        let path = crate::stickers::cut_file(&app, std::path::Path::new(&image_path))?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
}
