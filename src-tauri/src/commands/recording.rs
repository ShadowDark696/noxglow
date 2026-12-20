use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn record_audio_start(app: AppHandle) {
    let is_local = app
        .try_state::<std::sync::Arc<crate::state::AppState>>()
        .is_some_and(|state| state.local_active.load(std::sync::atomic::Ordering::SeqCst));
    crate::audio::capture::tap_start(is_local);
}

#[tauri::command]
pub fn record_audio_drain() -> Vec<f32> {
    crate::audio::capture::tap_drain()
}

#[tauri::command]
pub fn record_audio_stop() {
    crate::audio::capture::tap_stop();
}

#[tauri::command]
pub async fn record_ffmpeg_ready(app: AppHandle) -> bool {
    let ffmpeg = ffmpeg_path(&app);
    tauri::async_runtime::spawn_blocking(move || runs(&ffmpeg))
        .await
        .unwrap_or(false)
}

fn ffmpeg_path(app: &AppHandle) -> PathBuf {
    app.path()
        .resource_dir()
        .map(|dir| dir.join("ffmpeg.exe"))
        .ok()
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from("ffmpeg"))
}

fn runs(ffmpeg: &Path) -> bool {
    let mut command = std::process::Command::new(ffmpeg);
    command.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[tauri::command]
pub async fn record_save(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err(AppError::InvalidInput(
            "recording body must be raw bytes".into(),
        ));
    };
    let name = safe_name(
        request
            .headers()
            .get("x-name")
            .and_then(|value| value.to_str().ok()),
    );
    let folder = app.path().download_dir()?;
    let target = folder.join(&name);
    let raw = folder.join(format!("{name}.part"));
    std::fs::write(&raw, data)?;
    let ffmpeg = ffmpeg_path(&app);
    let finished = tauri::async_runtime::spawn_blocking(move || finalize(&ffmpeg, &raw, &target))
        .await
        .map_err(|error| AppError::Message(error.to_string()))??;
    Ok(finished.to_string_lossy().into_owned())
}

fn safe_name(raw: Option<&str>) -> String {
    raw.filter(|value| {
        !value.is_empty()
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    })
    .unwrap_or("noxglow-lyrics.mp4")
    .to_string()
}

fn finalize(ffmpeg: &Path, raw: &Path, target: &Path) -> Result<PathBuf> {
    let mut command = std::process::Command::new(ffmpeg);
    command
        .args(["-y", "-v", "error", "-i"])
        .arg(raw)
        .args([
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "20",
            "-r",
            "60",
            "-fps_mode",
            "cfr",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
        ])
        .arg(target);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let remuxed = command
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if remuxed {
        std::fs::remove_file(raw)?;
    } else {
        tracing::warn!("ffmpeg not available, keeping the fragmented recording");
        std::fs::rename(raw, target)?;
    }
    Ok(target.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("noxglow-rec-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn safe_name_is_kept() {
        assert_eq!(safe_name(Some("clip.mp4")), "clip.mp4");
    }

    #[test]
    fn traversal_in_name_is_replaced() {
        assert_eq!(safe_name(Some("../../evil.mp4")), "noxglow-lyrics.mp4");
    }

    #[test]
    fn missing_name_falls_back() {
        assert_eq!(safe_name(None), "noxglow-lyrics.mp4");
        assert_eq!(safe_name(Some("")), "noxglow-lyrics.mp4");
    }

    #[test]
    fn missing_ffmpeg_keeps_the_fragmented_file() {
        let dir = temp_dir();
        let raw = dir.join("clip.mp4.part");
        let target = dir.join("clip.mp4");
        std::fs::write(&raw, b"fragmented").expect("raw file");
        let finished =
            finalize(Path::new("C:/noxglow-missing-ffmpeg"), &raw, &target).expect("fallback copy");
        assert_eq!(finished, target);
        assert!(target.is_file());
        assert!(!raw.exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
