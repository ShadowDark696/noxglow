use crate::contract::TrackAnalysis;
use crate::error::{AppError, Result};
use crate::state::AppState;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tokio_util::sync::CancellationToken;

const CACHE_FOLDER: &str = "analysis";

#[tauri::command]
pub async fn analyze_track(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<TrackAnalysis> {
    let state = state.inner().clone();
    let token = start_job(&state)?;
    tokio::task::spawn_blocking(move || analyze(&app, &state, Path::new(&path), &token))
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
}

fn start_job(state: &AppState) -> Result<CancellationToken> {
    let mut slot = state
        .analysis_cancel
        .lock()
        .map_err(|_| AppError::Message("analysis lock poisoned".into()))?;
    if let Some(previous) = slot.take() {
        previous.cancel();
    }
    let token = CancellationToken::new();
    *slot = Some(token.clone());
    Ok(token)
}

fn cache_name(digest: &str) -> String {
    format!("{}.json", &digest[..digest.len().min(32)])
}

pub fn cache_path(app: &AppHandle, digest: &str) -> Result<PathBuf> {
    let dir = app.path().app_cache_dir()?.join(CACHE_FOLDER);
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(cache_name(digest)))
}

fn analyze(
    app: &AppHandle,
    state: &AppState,
    path: &Path,
    token: &CancellationToken,
) -> Result<TrackAnalysis> {
    if !path.is_file() {
        return Err(AppError::InvalidInput("audio file not found".into()));
    }
    let bytes = std::fs::read(path)?;
    let digest = hex::encode(Sha256::digest(&bytes));
    let cached = cache_path(app, &digest)?;
    if let Ok(raw) = std::fs::read_to_string(&cached) {
        if let Ok(analysis) = serde_json::from_str::<TrackAnalysis>(&raw) {
            return Ok(analysis);
        }
    }
    let extension = path.extension().and_then(|value| value.to_str());
    let analysis = crate::audio::offline::analyze_bytes(&bytes, extension, token)?;
    if token.is_cancelled() {
        return Err(AppError::Message("audio analysis cancelled".into()));
    }
    let _ = state;
    std::fs::write(&cached, serde_json::to_string(&analysis)?)?;
    Ok(analysis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_name_is_shortened() {
        assert_eq!(
            cache_name(&"b".repeat(64)),
            format!("{}.json", "b".repeat(32))
        );
    }

    #[test]
    fn short_digest_does_not_panic() {
        assert_eq!(cache_name("ab"), "ab.json");
    }
}
