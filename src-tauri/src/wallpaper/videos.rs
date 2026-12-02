use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

const EXTENSIONS: [&str; 4] = ["mp4", "webm", "mov", "m4v"];

fn folder(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_local_data_dir()?.join("videos");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn asset_url(path: &str) -> String {
    let encoded: String = path
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    format!("http://asset.localhost/{encoded}")
}

pub fn list(app: &AppHandle) -> Result<Vec<String>> {
    let mut entries: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(folder(app)?)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| is_video(path))
        .map(|path| {
            let modified = path
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (modified, path.to_string_lossy().into_owned())
        })
        .collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    Ok(entries.into_iter().map(|(_, path)| path).collect())
}

pub fn add(app: &AppHandle, window: &tauri::WebviewWindow) -> Result<Option<String>> {
    let Some(picked) = app
        .dialog()
        .file()
        .set_parent(window)
        .set_title("Choose a video for your wallpaper")
        .add_filter("Video", &EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let source = picked
        .into_path()
        .map_err(|error| AppError::Message(error.to_string()))?;
    if !is_video(&source) {
        return Err(AppError::Message("not a video file".into()));
    }
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "video.mp4".into());
    let target = folder(app)?.join(name);
    std::fs::copy(&source, &target)?;
    tracing::info!(path = %target.display(), "wallpaper video added");
    Ok(Some(target.to_string_lossy().into_owned()))
}

pub fn remove(app: &AppHandle, path: &str) -> Result<()> {
    let target = PathBuf::from(path);
    if target.parent() != Some(folder(app)?.as_path()) {
        return Err(AppError::Message("video outside the library".into()));
    }
    std::fs::remove_file(target)?;
    Ok(())
}

fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_video_extensions_are_listed() {
        assert!(is_video(Path::new("clip.mp4")));
        assert!(is_video(Path::new("clip.WEBM")));
        assert!(!is_video(Path::new("cover.jpg")));
        assert!(!is_video(Path::new("clip")));
    }

    #[test]
    fn asset_urls_escape_what_the_webview_cannot_read() {
        assert_eq!(
            asset_url("C:\\videos\\my clip.mp4"),
            "http://asset.localhost/C%3A%5Cvideos%5Cmy%20clip.mp4"
        );
    }
}
