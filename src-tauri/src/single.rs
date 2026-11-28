use crate::contract::Track;
use crate::error::{AppError, Result};
use crate::sources::{local, play};
use crate::state::AppState;
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

const AUDIO_EXTENSIONS: [&str; 9] = [
    "mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "wma", "aiff",
];

pub fn audio_argument(args: &[String]) -> Option<&str> {
    args.iter().skip(1).find_map(|argument| {
        if argument.starts_with('-') {
            return None;
        }
        let extension = Path::new(argument)
            .extension()
            .and_then(|value| value.to_str())?
            .to_ascii_lowercase();
        AUDIO_EXTENSIONS
            .contains(&extension.as_str())
            .then_some(argument.as_str())
    })
}

fn play_path(app: &AppHandle, path: &str) -> Result<()> {
    let state = app
        .try_state::<Arc<AppState>>()
        .ok_or_else(|| AppError::Message("state missing".into()))?;
    let file = Path::new(path);
    if !file.is_file() {
        return Err(AppError::InvalidInput(format!(
            "audio file not found: {path}"
        )));
    }
    let track: Track = local::read_track(&state, file)
        .ok_or_else(|| AppError::InvalidInput(format!("unreadable audio file: {path}")))?;
    play::play(app, &state, &track)
}

pub fn handle(app: &AppHandle, args: &[String]) {
    crate::windows::show_desktop(app);
    let Some(path) = audio_argument(args) else {
        return;
    };
    if let Err(error) = play_path(app, path) {
        tracing::warn!(%error, path, "could not play file from argument");
    }
}

pub fn handle_startup(app: &AppHandle) {
    let args: Vec<String> = std::env::args().collect();
    let Some(path) = audio_argument(&args) else {
        return;
    };
    if let Err(error) = play_path(app, path) {
        tracing::warn!(%error, path, "could not play file from startup argument");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn finds_audio_path() {
        let list = args(&["noxglow.exe", "--flag", "C:/Música/canción ñandú.mp3"]);
        assert_eq!(audio_argument(&list), Some("C:/Música/canción ñandú.mp3"));
    }

    #[test]
    fn ignores_the_executable() {
        let list = args(&["C:/Program Files/Noxglow/noxglow.exe"]);
        assert_eq!(audio_argument(&list), None);
    }

    #[test]
    fn ignores_non_audio_files() {
        let list = args(&["noxglow.exe", "notas.txt", "video.mp4"]);
        assert_eq!(audio_argument(&list), None);
    }

    #[test]
    fn handles_relative_paths() {
        let list = args(&["noxglow.exe", "musica/tema.FLAC"]);
        assert_eq!(audio_argument(&list), Some("musica/tema.FLAC"));
    }

    #[test]
    fn empty_list_is_safe() {
        assert_eq!(audio_argument(&[]), None);
    }
}
