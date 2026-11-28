use crate::contract::MonitorInfo;
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn monitors(app: AppHandle) -> Vec<MonitorInfo> {
    crate::windows::monitors::list(&app)
}

#[tauri::command]
pub async fn sleep_timer(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    minutes: Option<u32>,
) -> Result<()> {
    let state = state.inner().clone();
    let token = state
        .sleep_timer
        .lock()
        .map(|mut slot| slot.take())
        .unwrap_or_default();
    if let Some(previous) = token {
        previous.cancel();
    }
    let Some(minutes) = minutes else {
        return Ok(());
    };
    let token = tokio_util::sync::CancellationToken::new();
    if let Ok(mut slot) = state.sleep_timer.lock() {
        *slot = Some(token.clone());
    }
    tokio::spawn(async move {
        tokio::select! {
            _ = token.cancelled() => {}
            _ = tokio::time::sleep(Duration::from_secs(minutes as u64 * 60)) => {
                let _ = crate::commands::media::pause_from(&app);
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn open_logs() -> Result<()> {
    let Some(dir) = crate::logs::dir() else {
        return Ok(());
    };
    std::fs::create_dir_all(&dir)?;
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let program = "xdg-open";
    std::process::Command::new(program).arg(&dir).spawn()?;
    Ok(())
}

#[tauri::command]
pub fn open_settings(app: tauri::AppHandle) {
    crate::windows::open_settings(&app);
}

#[tauri::command]
pub async fn wallpaper_videos(app: tauri::AppHandle) -> Result<Vec<String>> {
    crate::wallpaper::videos::list(&app)
}

#[tauri::command]
pub async fn wallpaper_add_video(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Option<String>> {
    tokio::task::spawn_blocking(move || crate::wallpaper::videos::add(&app, &window))
        .await
        .map_err(|error| crate::error::AppError::Message(error.to_string()))?
}

#[tauri::command]
pub async fn wallpaper_remove_video(app: tauri::AppHandle, path: String) -> Result<()> {
    crate::wallpaper::videos::remove(&app, &path)
}
