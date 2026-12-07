use crate::contract::MonitorInfo;
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, EventTarget, State, WebviewWindow};

#[tauri::command]
pub fn replay_events(window: WebviewWindow) {
    let target = EventTarget::labeled(window.label());
    for (name, payload) in crate::tv::latest() {
        let _ = window.emit_to(target.clone(), name, payload);
    }
}

#[tauri::command]
pub fn monitors(app: AppHandle) -> Vec<MonitorInfo> {
    crate::windows::monitors::list(&app)
}

#[tauri::command]
pub fn wallpaper_cache_size() -> u64 {
    crate::wallpaper::motion::cache_size()
}

#[tauri::command]
pub fn wallpaper_cache_clear() {
    crate::wallpaper::motion::cache_clear();
}

#[tauri::command]
pub fn storage_usage(state: State<'_, Arc<AppState>>) -> crate::contract::StorageUsage {
    crate::storage::usage(state.inner())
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
    let Some(delay) = sleep_target(minutes) else {
        return Ok(());
    };
    let token = tokio_util::sync::CancellationToken::new();
    if let Ok(mut slot) = state.sleep_timer.lock() {
        *slot = Some(token.clone());
    }
    tokio::spawn(async move {
        tokio::select! {
            _ = token.cancelled() => {}
            _ = tokio::time::sleep(delay) => {
                let _ = crate::commands::media::pause_from(&app);
            }
        }
    });
    Ok(())
}

fn sleep_target(minutes: Option<u32>) -> Option<Duration> {
    minutes
        .filter(|value| *value > 0)
        .map(|value| Duration::from_secs(value as u64 * 60))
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
pub async fn wallpaper_other_clip(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<bool> {
    Ok(crate::wallpaper::other_clip(&app, state.inner()).await)
}

#[tauri::command]
pub async fn wallpaper_remove_video(app: tauri::AppHandle, path: String) -> Result<()> {
    crate::wallpaper::videos::remove(&app, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_minutes_means_no_timer() {
        assert_eq!(sleep_target(None), None);
    }

    #[test]
    fn zero_minutes_cancels_the_timer() {
        assert_eq!(sleep_target(Some(0)), None);
    }

    #[test]
    fn minutes_become_a_delay() {
        assert_eq!(sleep_target(Some(5)), Some(Duration::from_secs(300)));
    }
}
