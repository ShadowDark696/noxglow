use crate::contract::{LyricLine, Lyrics, Track};
use crate::error::{AppError, Result};
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn lyrics_offset_get(state: State<'_, Arc<AppState>>, track_key: String) -> i64 {
    crate::lyrics::cache::get_offset(state.inner(), &track_key)
}

#[tauri::command]
pub fn lyrics_offset_set(
    state: State<'_, Arc<AppState>>,
    track_key: String,
    ms: i64,
) -> Result<()> {
    crate::lyrics::cache::set_offset(state.inner(), &track_key, ms)
}

#[tauri::command]
pub async fn lyrics_search(state: State<'_, Arc<AppState>>, query: String) -> Result<Vec<Lyrics>> {
    Ok(crate::lyrics::search(state.inner(), &query).await)
}

#[tauri::command]
pub async fn lyrics_apply(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    lyrics: Lyrics,
) -> Result<()> {
    store(&app, state.inner(), lyrics)
}

fn store(app: &AppHandle, state: &AppState, lyrics: Lyrics) -> Result<()> {
    if let Some(track) = state.now_playing().track {
        let key = crate::lyrics::cache::key_for(&track.artist, &track.title, track.duration_ms);
        crate::lyrics::cache::put(state, &key, &lyrics)?;
        tracing::info!(title = %track.title, source = %lyrics.source, "lyrics replaced by hand");
        crate::lyrics::deliver(app, state, &track, lyrics);
    }
    Ok(())
}

#[tauri::command]
pub async fn lyrics_sync(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    lyrics: Lyrics,
) -> Result<Lyrics> {
    let state = state.inner().clone();
    let timed = crate::lyrics::sync::run(&app, &state, &lyrics).await?;
    store(&app, &state, timed.clone())?;
    Ok(timed)
}

#[tauri::command]
pub fn lyrics_studio_ready(app: AppHandle) -> bool {
    crate::lyrics::sync::studio_ready(&app)
}

#[tauri::command]
pub async fn lyrics_studio_install(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<()> {
    let state = state.inner().clone();
    crate::lyrics::sync::install_studio(&app, &state).await
}

#[tauri::command]
pub fn lyrics_sync_listen(state: State<'_, Arc<AppState>>, accept: bool) -> Result<()> {
    crate::lyrics::sync::answer(&state, accept)
}

#[tauri::command]
pub async fn lyrics_sync_ready(app: AppHandle) -> bool {
    tokio::task::spawn_blocking(move || crate::lyrics::sync::ready(&app))
        .await
        .unwrap_or(false)
}

fn prepared_target(target_lang: &str) -> Result<String> {
    let target = target_lang.trim().to_string();
    if !crate::lyrics::translate::valid_target(&target) {
        return Err(AppError::InvalidInput(
            "translation target language is invalid".into(),
        ));
    }
    Ok(target)
}

#[tauri::command]
pub fn lyrics_translate_ready(state: State<'_, Arc<AppState>>) -> bool {
    crate::lyrics::translate::configured(&state.settings())
}

#[tauri::command]
pub fn estimate_word_timing(lines: Vec<LyricLine>) -> Result<Vec<LyricLine>> {
    Ok(crate::lyrics::words::estimate(&lines))
}

#[tauri::command]
pub async fn translate_lyrics(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    lines: Vec<LyricLine>,
    target_lang: String,
) -> Result<Vec<LyricLine>> {
    let target = prepared_target(&target_lang)?;
    if lines.is_empty() {
        return Ok(lines);
    }
    let settings = state.settings();
    if !crate::lyrics::translate::configured(&settings) {
        return Ok(lines);
    }
    Ok(
        crate::lyrics::translate::translate_cached(&app, &state.http, &settings, &lines, &target)
            .await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_language_is_trimmed() {
        assert_eq!(prepared_target(" en ").expect("valid target"), "en");
    }

    #[test]
    fn blank_target_is_an_error() {
        let error = prepared_target("  ").expect_err("blank target");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn target_with_spaces_is_an_error() {
        assert!(prepared_target("en us").is_err());
    }
}

#[tauri::command]
pub async fn lyrics_share(
    state: State<'_, Arc<AppState>>,
    track: Track,
    lyrics: Lyrics,
) -> Result<u64> {
    crate::lyrics::providers::glowverse::share(&state.http, &track, &lyrics).await
}
