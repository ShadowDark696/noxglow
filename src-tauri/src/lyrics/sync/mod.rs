mod align;
mod anchor;
mod capture;
mod engine;
mod liquify;
#[cfg(feature = "native-sync")]
pub mod native;
pub mod pure;
mod studio;
mod vocals;

use crate::contract::{LyricSyncStage, LyricSyncStatus, Lyrics};
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::AppHandle;

pub use capture::{answer, receive};

static BUSY: AtomicBool = AtomicBool::new(false);

fn know_studio(app: &AppHandle) {
    if let Ok(home) = studio::home(app) {
        vocals::prefer(studio::python(&home));
    }
}

pub fn studio_ready(app: &AppHandle) -> bool {
    studio::installed(app)
}

pub async fn install_studio(app: &AppHandle, state: &AppState) -> Result<()> {
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err(AppError::Message("Ya estoy sincronizando una letra".into()));
    }
    know_studio(app);
    let last = std::sync::atomic::AtomicU64::new(u64::MAX);
    let result = studio::install(app, &state.http, |value| {
        let percent = (value * 100.0) as u64;
        if last.swap(percent, Ordering::Relaxed) != percent {
            report(app, LyricSyncStage::Download, value, Some("studio".into()));
        }
    })
    .await;
    BUSY.store(false, Ordering::SeqCst);
    vocals::forget();
    if let Err(error) = &result {
        report(app, LyricSyncStage::Error, 0.0, Some(error.to_string()));
    }
    result
}

pub fn ready(app: &AppHandle) -> bool {
    know_studio(app);
    #[cfg(feature = "native-sync")]
    if native::ready(app) {
        return true;
    }
    vocals::available() || liquify::available() || engine::ready(app)
}

fn report(app: &AppHandle, stage: LyricSyncStage, percent: f64, message: Option<String>) {
    events::emit(
        app,
        Event::LyricSync(LyricSyncStatus {
            stage,
            percent: (percent * 100.0).round().clamp(0.0, 100.0),
            message,
        }),
    );
}

fn hint(lyrics: &Lyrics) -> String {
    let joined = lyrics
        .lines
        .iter()
        .map(|line| line.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    joined.chars().take(400).collect()
}

pub async fn run(app: &AppHandle, state: &AppState, lyrics: &Lyrics) -> Result<Lyrics> {
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err(AppError::Message("Ya estoy sincronizando una letra".into()));
    }
    let result = steps(app, state, lyrics)
        .await
        .map(|(aligned, _is_trusted)| anchor::keep_lines(lyrics, aligned));
    BUSY.store(false, Ordering::SeqCst);
    match &result {
        Ok(_) => report(app, LyricSyncStage::Done, 1.0, None),
        Err(error) => report(app, LyricSyncStage::Error, 0.0, Some(error.to_string())),
    }
    result
}

fn stage_report(app: &AppHandle) -> impl Fn(&str) + '_ {
    move |name| match name {
        "separar" | "transcribir" => report(app, LyricSyncStage::Transcribe, 0.0, None),
        "alinear" => report(app, LyricSyncStage::Align, 0.0, None),
        _ => {}
    }
}

fn native_ready(app: &AppHandle) -> bool {
    #[cfg(feature = "native-sync")]
    {
        native::ready(app)
    }
    #[cfg(not(feature = "native-sync"))]
    {
        let _ = app;
        false
    }
}

#[cfg(feature = "native-sync")]
async fn native_setup(app: &AppHandle, state: &AppState) {
    if native::ready(app) {
        return;
    }
    report(app, LyricSyncStage::Download, 0.0, None);
    let last = std::sync::atomic::AtomicU64::new(u64::MAX);
    let installed = engine::install(app, &state.http, |value| {
        let percent = (value * 100.0) as u64;
        if last.swap(percent, Ordering::Relaxed) != percent {
            report(app, LyricSyncStage::Download, value, None);
        }
    })
    .await;
    if let Err(error) = installed {
        tracing::warn!(%error, "native voice models could not be installed, python takes over");
    }
}

async fn steps(app: &AppHandle, state: &AppState, lyrics: &Lyrics) -> Result<(Lyrics, bool)> {
    know_studio(app);
    #[cfg(feature = "native-sync")]
    native_setup(app, state).await;
    if vocals::available() || native_ready(app) {
        report(app, LyricSyncStage::Listen, 0.0, None);
        let samples = capture::request(state).await?;
        report(app, LyricSyncStage::Transcribe, 0.0, None);
        return vocals::align(app, lyrics, &samples, stage_report(app)).await;
    }
    legacy_steps(app, state, lyrics)
        .await
        .map(|aligned| (aligned, false))
}

async fn legacy_steps(app: &AppHandle, state: &AppState, lyrics: &Lyrics) -> Result<Lyrics> {
    if liquify::available() {
        report(app, LyricSyncStage::Listen, 0.0, None);
        let samples = capture::request(state).await?;
        report(app, LyricSyncStage::Transcribe, 0.0, None);
        let track = state.now_playing().track.ok_or(AppError::NoSession)?;
        return liquify::align(&track, lyrics, &samples, |name| {
            if name == "alinear" {
                report(app, LyricSyncStage::Align, 0.0, None);
            }
        })
        .await;
    }
    if !engine::ready(app) {
        let last = std::sync::atomic::AtomicU64::new(u64::MAX);
        engine::install(app, &state.http, |value| {
            let percent = (value * 100.0) as u64;
            if last.swap(percent, Ordering::Relaxed) != percent {
                report(app, LyricSyncStage::Download, value, None);
            }
        })
        .await?;
    }
    report(app, LyricSyncStage::Listen, 0.0, None);
    let samples = capture::request(state).await?;
    if samples.len() < 16_000 * 5 {
        return Err(AppError::Message("La cancion es demasiado corta".into()));
    }
    report(app, LyricSyncStage::Transcribe, 0.0, None);
    let heard = engine::transcribe(app, &samples, &hint(lyrics)).await?;
    report(app, LyricSyncStage::Align, 0.0, None);
    let sample = heard
        .iter()
        .take(40)
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    tracing::info!(
        words = heard.len(),
        seconds = samples.len() / 16_000,
        sample,
        "lyric sync heard words"
    );
    if cfg!(debug_assertions) {
        let _ = std::fs::write(
            std::env::temp_dir().join("noxglow-sync-last.pcm"),
            samples
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect::<Vec<u8>>(),
        );
    }
    align::align(lyrics, &heard)
        .ok_or_else(|| AppError::Message("No reconoci la letra en la cancion".into()))
}
