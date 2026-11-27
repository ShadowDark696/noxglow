use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn record_audio_start() {
    crate::audio::capture::tap_start();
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
pub async fn record_save(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err(AppError::InvalidInput(
            "recording body must be raw bytes".into(),
        ));
    };
    let name = request
        .headers()
        .get("x-name")
        .and_then(|value| value.to_str().ok())
        .filter(|value| {
            value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        })
        .unwrap_or("noxglow-lyrics.mp4")
        .to_string();
    let folder = app.path().download_dir()?;
    let target = folder.join(&name);
    let raw = folder.join(format!("{name}.part"));
    std::fs::write(&raw, data)?;
    let bundled = app
        .path()
        .resource_dir()
        .map(|dir| dir.join("ffmpeg.exe"))
        .ok()
        .filter(|path| path.is_file());
    let ffmpeg = bundled.unwrap_or_else(|| PathBuf::from("ffmpeg"));
    let finished = tauri::async_runtime::spawn_blocking(move || finalize(&ffmpeg, &raw, &target))
        .await
        .map_err(|error| AppError::Message(error.to_string()))??;
    Ok(finished.to_string_lossy().into_owned())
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
