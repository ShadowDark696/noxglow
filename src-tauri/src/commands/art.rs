use crate::contract::CoverPalette;
use crate::error::{AppError, Result};
use crate::state::AppState;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

const CACHE_FOLDER: &str = "palettes";

#[tauri::command]
pub async fn cover_palette(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    image_path: String,
) -> Result<CoverPalette> {
    tokio::task::spawn_blocking(move || palette_for(&app, Path::new(&image_path)))
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
}

fn cache_name(digest: &str) -> String {
    format!("{}.json", &digest[..digest.len().min(32)])
}

fn cache_path(app: &AppHandle, digest: &str) -> Result<PathBuf> {
    let dir = app.path().app_cache_dir()?.join(CACHE_FOLDER);
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(cache_name(digest)))
}

fn palette_for(app: &AppHandle, source: &Path) -> Result<CoverPalette> {
    if !source.is_file() {
        return Err(AppError::InvalidInput("cover image not found".into()));
    }
    let bytes = std::fs::read(source)?;
    let digest = hex::encode(Sha256::digest(&bytes));
    let path = cache_path(app, &digest)?;
    if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(palette) = serde_json::from_str::<CoverPalette>(&raw) {
            return Ok(palette);
        }
    }
    let image = image::load_from_memory(&bytes)?.to_rgba8();
    let palette = CoverPalette {
        colors: crate::art::colors::hex_colors(&image),
        accent: crate::art::colors::readable_accent(&image),
    };
    std::fs::write(&path, serde_json::to_string(&palette)?)?;
    Ok(palette)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_name_uses_the_digest_prefix() {
        assert_eq!(
            cache_name(&"a".repeat(64)),
            format!("{}.json", "a".repeat(32))
        );
    }

    #[test]
    fn short_digest_does_not_panic() {
        assert_eq!(cache_name("abc"), "abc.json");
    }

    #[test]
    fn corrupt_cover_is_an_image_error() {
        let error = image::load_from_memory(b"not an image")
            .map_err(AppError::from)
            .expect_err("corrupt image");
        assert_eq!(error.code(), "image");
    }
}
