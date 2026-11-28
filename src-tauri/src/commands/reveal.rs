use crate::error::{AppError, Result};
use crate::state::AppState;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::State;

fn existing_file(path: &str) -> Result<PathBuf> {
    if path.trim().is_empty() {
        return Err(AppError::InvalidInput("the path is empty".into()));
    }
    let candidate = std::fs::canonicalize(path)
        .map_err(|_| AppError::InvalidInput("the file is not there anymore".into()))?;
    if !candidate.is_file() {
        return Err(AppError::InvalidInput("the path is not a file".into()));
    }
    Ok(candidate)
}

fn library_file(state: &AppState, path: &str) -> Result<PathBuf> {
    let resolved = if path.starts_with("local:") {
        crate::sources::local::path_for(state, path)
            .map(|file| file.to_string_lossy().to_string())
            .ok_or_else(|| AppError::InvalidInput("unknown local track".into()))?
    } else {
        path.to_string()
    };
    let candidate = existing_file(&resolved)?;
    if !crate::sources::local::is_indexed(state, &candidate) {
        return Err(AppError::InvalidInput(
            "the file is not part of the local library".into(),
        ));
    }
    Ok(candidate)
}

#[cfg(target_os = "windows")]
fn reveal_command(path: &Path) -> (String, Vec<String>) {
    (
        "explorer".into(),
        vec![format!("/select,{}", path.display())],
    )
}

#[cfg(target_os = "macos")]
fn reveal_command(path: &Path) -> (String, Vec<String>) {
    ("open".into(), vec!["-R".into(), path.display().to_string()])
}

#[cfg(all(unix, not(target_os = "macos")))]
fn reveal_command(path: &Path) -> (String, Vec<String>) {
    let folder = path
        .parent()
        .map(|value| value.display().to_string())
        .unwrap_or_else(|| path.display().to_string());
    ("xdg-open".into(), vec![folder])
}

fn reveal(path: &Path) -> Result<()> {
    let (program, args) = reveal_command(path);
    std::process::Command::new(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|error| AppError::Message(format!("cannot open the folder: {error}")))
}

#[tauri::command]
pub fn reveal_in_folder(state: State<'_, Arc<AppState>>, path: String) -> Result<()> {
    let file = library_file(&state, &path)?;
    reveal(&file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_rejected() {
        let error = existing_file("C:/noxglow-nope/nope.mp3").expect_err("missing file");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn a_folder_is_not_a_file() {
        let folder = std::env::temp_dir();
        assert!(existing_file(&folder.to_string_lossy()).is_err());
    }

    #[test]
    fn an_existing_file_is_accepted() {
        let file = std::env::temp_dir().join(format!("noxglow-reveal-{}.mp3", std::process::id()));
        std::fs::write(&file, b"x").expect("temp file");
        assert!(existing_file(&file.to_string_lossy()).is_ok());
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn an_empty_path_is_rejected() {
        assert!(existing_file("").is_err());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_selects_the_file_in_explorer() {
        let path = Path::new("C:/Music/a song.mp3");
        let (program, args) = reveal_command(path);
        assert_eq!(program, "explorer");
        assert_eq!(args, vec!["/select,C:/Music/a song.mp3".to_string()]);
    }
}
