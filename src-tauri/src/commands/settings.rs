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

fn refresh_windows(app: &AppHandle, has_moved: bool) {
    let app = app.clone();
    std::thread::spawn(move || {
        events::on_main(&app, move |main| apply_to_windows(main, has_moved));
    });
}

fn apply_to_windows(app: &AppHandle, has_moved: bool) {
    if let Err(error) = crate::windows::edge::sync(app) {
        tracing::warn!(%error, "edge windows could not be synced");
    }
    if has_moved {
        crate::windows::monitors::apply_main(app);
    }
    let Some(window) = app.get_webview_window(crate::windows::wallpaper::LABEL) else {
        if let Err(error) = crate::windows::wallpaper::create(app) {
            tracing::warn!(%error, "wallpaper window could not be created");
        }
        return;
    };
    let is_enabled = app.state::<Arc<AppState>>().settings().wallpaper.enabled;
    let _ = if is_enabled {
        window.show()
    } else {
        window.hide()
    };
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    patch: serde_json::Value,
) -> Result<Settings> {
    let state = state.inner().clone();
    let mut current = state.settings();
    let previous_custom = current.wallpaper.custom_video.clone();
    let previous_translate = current.lyrics.translate.clone();
    let previous_display = current.display.main.clone();
    crate::settings::apply_patch(&mut current, patch)?;
    crate::settings::save(&state.config_dir, &current)?;
    if let Ok(mut slot) = state.settings.write() {
        *slot = current.clone();
    }
    events::emit(&app, Event::Settings(Box::new(current.clone())));
    if let Err(error) = crate::hotkeys::reload(&app) {
        tracing::warn!(%error, "global shortcuts could not be reloaded");
    }
    if current.lyrics.translate != previous_translate {
        if let Some(track) = state.now_playing().track {
            let generation = state.generation_now();
            let app = app.clone();
            let state = state.clone();
            tokio::spawn(async move {
                crate::lyrics::publish(&app, &state, &track, generation).await;
            });
        }
    }
    state.local_player.set_effects(&current.effects);
    let _ = crate::media::browser_bridge::send_action(
        &state,
        "effects",
        serde_json::json!({ "effects": current.effects }),
    );
    refresh_windows(&app, current.display.main != previous_display);
    if current.wallpaper.custom_video.is_some() {
        crate::wallpaper::refresh_custom(&app, &state);
    } else if previous_custom.is_some() {
        if let Some(track) = state.now_playing().track {
            let generation = state.generation_now();
            let app = app.clone();
            let state = state.clone();
            tokio::spawn(async move {
                crate::wallpaper::publish(&app, &state, &track, generation).await;
            });
        }
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_patch_is_applied() {
        let mut settings = Settings::default();
        crate::settings::apply_patch(
            &mut settings,
            serde_json::json!({ "shortcuts": { "toggleLyrics": "Control+Alt+K" } }),
        )
        .expect("valid patch");
        assert_eq!(settings.shortcuts.toggle_lyrics, "Control+Alt+K");
        assert_eq!(settings.shortcuts.play_pause, "MediaPlayPause");
    }

    #[test]
    fn patch_with_a_wrong_type_is_an_error() {
        let mut settings = Settings::default();
        let result = crate::settings::apply_patch(
            &mut settings,
            serde_json::json!({ "edge": "not an object" }),
        );
        assert!(result.is_err());
    }

    #[test]
    fn source_patch_changes_only_the_source() {
        let mut settings = Settings::default();
        crate::settings::apply_patch(&mut settings, serde_json::json!({ "source": "local" }))
            .expect("valid patch");
        assert_eq!(settings.source, SourceId::Local);
        assert!(settings.edge.enabled);
    }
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
    events::emit(&app, Event::Settings(Box::new(current)));
    Ok(())
}
