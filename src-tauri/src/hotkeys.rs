use crate::contract::ShortcutSettings;
use crate::error::{AppError, Result};
use crate::state::AppState;
use std::str::FromStr;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PlayPause,
    Next,
    Previous,
    ToggleLyrics,
}

fn bindings(shortcuts: &ShortcutSettings) -> [(String, Action); 4] {
    [
        (shortcuts.play_pause.clone(), Action::PlayPause),
        (shortcuts.next.clone(), Action::Next),
        (shortcuts.previous.clone(), Action::Previous),
        (shortcuts.toggle_lyrics.clone(), Action::ToggleLyrics),
    ]
}

fn parse_shortcut(keys: &str) -> Result<Shortcut> {
    Shortcut::from_str(keys.trim())
        .map_err(|error| AppError::InvalidInput(format!("invalid shortcut \"{keys}\": {error}")))
}

pub fn install(app: &AppHandle) -> Result<()> {
    reload(app)
}

pub fn reload(app: &AppHandle) -> Result<()> {
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| AppError::Message(format!("hotkeys could not be reset: {error}")))?;
    let state = app.state::<Arc<AppState>>().inner().clone();
    let shortcuts = state.settings().shortcuts;
    for (keys, action) in bindings(&shortcuts) {
        if keys.trim().is_empty() {
            continue;
        }
        let shortcut = match parse_shortcut(&keys) {
            Ok(shortcut) => shortcut,
            Err(error) => {
                tracing::warn!(%error, "shortcut ignored");
                continue;
            }
        };
        let registered = app
            .global_shortcut()
            .on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    dispatch(app, action);
                }
            });
        if let Err(error) = registered {
            tracing::warn!(keys = %keys, %error, "shortcut could not be registered");
        }
    }
    Ok(())
}

fn dispatch(app: &AppHandle, action: Action) {
    let result = match action {
        Action::PlayPause => crate::commands::media::toggle_from(app),
        Action::Next => crate::commands::media::next_from(app),
        Action::Previous => crate::commands::media::previous_from(app),
        Action::ToggleLyrics => {
            crate::events::emit(app, crate::events::Event::ToggleLyrics);
            Ok(())
        }
    };
    if let Err(error) = result {
        tracing::debug!(%error, "hotkey action failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_keys_parse() {
        assert!(parse_shortcut("MediaPlayPause").is_ok());
        assert!(parse_shortcut("MediaTrackNext").is_ok());
        assert!(parse_shortcut("MediaTrackPrevious").is_ok());
    }

    #[test]
    fn chord_with_modifiers_parses() {
        assert!(parse_shortcut("Control+Alt+L").is_ok());
    }

    #[test]
    fn garbage_shortcut_is_a_typed_error() {
        let error = parse_shortcut("NotAKey+Banana").expect_err("garbage should fail");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn every_action_has_a_binding() {
        let defaults = ShortcutSettings::default();
        let actions: Vec<Action> = bindings(&defaults)
            .into_iter()
            .map(|(_, action)| action)
            .collect();
        assert_eq!(
            actions,
            vec![
                Action::PlayPause,
                Action::Next,
                Action::Previous,
                Action::ToggleLyrics
            ]
        );
    }
}
