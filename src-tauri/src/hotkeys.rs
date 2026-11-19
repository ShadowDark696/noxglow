use crate::error::{AppError, Result};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Copy)]
pub enum Action {
    PlayPause,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
}

pub fn install(app: &AppHandle) -> Result<()> {
    let bindings = [
        (Shortcut::new(None, Code::MediaPlayPause), Action::PlayPause),
        (Shortcut::new(None, Code::MediaTrackNext), Action::Next),
        (
            Shortcut::new(None, Code::MediaTrackPrevious),
            Action::Previous,
        ),
        (Shortcut::new(None, Code::AudioVolumeUp), Action::VolumeUp),
        (
            Shortcut::new(None, Code::AudioVolumeDown),
            Action::VolumeDown,
        ),
    ];
    for (shortcut, action) in bindings {
        app.global_shortcut()
            .on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    dispatch(app, action);
                }
            })
            .map_err(|error| AppError::Message(format!("hotkey registration failed: {error}")))?;
    }
    Ok(())
}

fn dispatch(app: &AppHandle, action: Action) {
    let result = match action {
        Action::PlayPause => crate::commands::media::toggle_from(app),
        Action::Next => crate::commands::media::next_from(app),
        Action::Previous => crate::commands::media::previous_from(app),
        Action::VolumeUp => crate::commands::media::volume_step(app, 0.05),
        Action::VolumeDown => crate::commands::media::volume_step(app, -0.05),
    };
    if let Err(error) = result {
        tracing::debug!(%error, "hotkey action failed");
    }
}
