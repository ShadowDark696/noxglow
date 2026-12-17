use super::{engine, liquify};
use crate::contract::Lyrics;
use crate::error::{AppError, Result};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::AppHandle;

const BRIDGE: &str = include_str!("vocal_bridge.py");
const LIMIT: Duration = Duration::from_secs(25 * 60);
const PROBE: &str = "import importlib.util as u, sys; sys.exit(0 if u.find_spec(\"demucs\") and u.find_spec(\"faster_whisper\") else 1)";

static PYTHON: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);
static STUDIO: OnceLock<PathBuf> = OnceLock::new();

fn candidates() -> Vec<PathBuf> {
    let mut list = Vec::new();
    if let Some(path) = std::env::var_os("NOXGLOW_PYTHON") {
        list.push(PathBuf::from(path));
    }
    if let Some(path) = STUDIO.get().filter(|path| path.is_file()) {
        list.push(path.clone());
    }
    list.push(PathBuf::from("python"));
    list.push(PathBuf::from("python3"));
    list
}

fn probe(python: &PathBuf) -> bool {
    let mut command = std::process::Command::new(python);
    command
        .args(["-c", PROBE])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    engine::hide_std(&mut command);
    command
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn python() -> Option<PathBuf> {
    let mut slot = PYTHON.lock().ok()?;
    if slot.is_none() {
        *slot = Some(candidates().into_iter().find(probe));
    }
    slot.clone().flatten()
}

pub fn prefer(path: PathBuf) {
    let _ = STUDIO.set(path);
}

pub fn forget() {
    if let Ok(mut slot) = PYTHON.lock() {
        *slot = None;
    }
}

pub fn available() -> bool {
    python().is_some()
}

pub async fn align(
    app: &AppHandle,
    lyrics: &Lyrics,
    samples: &[i16],
    stage: impl Fn(&str),
) -> Result<(Lyrics, bool)> {
    #[cfg(feature = "native-sync")]
    if super::native::ready(app) {
        if let Ok(native) = native_align(app, lyrics, samples, &stage).await {
            return Ok(native);
        }
    }
    #[cfg(not(feature = "native-sync"))]
    let _ = app;
    let python = python()
        .ok_or_else(|| AppError::Message("Falta Python con demucs y faster-whisper".into()))?;
    let work =
        std::env::temp_dir().join(format!("noxglow-vocals-{}", uuid::Uuid::new_v4().simple()));
    tokio::fs::create_dir_all(&work).await?;
    let audio = work.join("song.wav");
    let text = work.join("lyrics.json");
    let script = work.join("vocal_bridge.py");
    tokio::fs::write(&audio, engine::wav(samples)).await?;
    let lines = lyrics
        .lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| {
            serde_json::json!({
                "text": line.text.trim(),
                "startMs": line.start_ms,
                "endMs": line.end_ms,
            })
        })
        .collect::<Vec<_>>();
    let payload = serde_json::json!({ "synced": lyrics.synced, "lines": lines });
    tokio::fs::write(&text, payload.to_string()).await?;
    tokio::fs::write(&script, BRIDGE).await?;
    let mut command = tokio::process::Command::new(python);
    command
        .env("PYTHONIOENCODING", "utf-8")
        .arg(&script)
        .arg(&audio)
        .arg(&text)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let result = tokio::time::timeout(LIMIT, liquify::read_output(command, stage)).await;
    let _ = tokio::fs::remove_dir_all(&work).await;
    let output =
        result.map_err(|_| AppError::Message("Separar la voz tardo demasiado".into()))??;
    let is_trusted = output.verdict.as_deref() == Some("ok");
    if !is_trusted {
        tracing::warn!("vocal aligner heard few lyric words, keeping provider line times");
    }
    let aligned = liquify::into_lyrics(output, format!("{} + whisper", lyrics.source))?;
    Ok((aligned, is_trusted))
}

#[cfg(feature = "native-sync")]
async fn native_align(
    app: &AppHandle,
    lyrics: &Lyrics,
    samples: &[i16],
    stage: &impl Fn(&str),
) -> Result<(Lyrics, bool)> {
    use super::native;
    use super::pure;
    stage("transcribir");
    let owned = samples.to_vec();
    let app = app.clone();
    let heard = tokio::task::spawn_blocking(move || native::transcribe(&app, &owned))
        .await
        .map_err(|_| AppError::Message("El motor de voz fallo".into()))??;
    stage("alinear");
    let lines: Vec<pure::SyncLine> = lyrics
        .lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| pure::SyncLine {
            text: line.text.trim().to_string(),
            start_ms: Some(line.start_ms as f64),
            end_ms: Some(line.end_ms as f64),
        })
        .collect();
    let (output, ratio) = pure::fallback_result(&lines, &heard, lyrics.synced)
        .ok_or_else(|| AppError::Message("no lyric word was heard in the song".into()))?;
    let is_trusted = ratio >= pure::GOOD_MATCH;
    if !is_trusted {
        tracing::warn!("vocal aligner heard few lyric words, keeping provider line times");
    }
    let lines: Vec<crate::contract::LyricLine> = output
        .into_iter()
        .map(|line| crate::contract::LyricLine {
            start_ms: line.start_ms.max(0.0) as u64,
            end_ms: line.end_ms.max(line.start_ms + 1.0) as u64,
            text: line.text,
            words: Some(
                line.words
                    .into_iter()
                    .map(|word| crate::contract::LyricWord {
                        start_ms: word.start_ms.max(0.0) as u64,
                        end_ms: word.end_ms.max(word.start_ms + 1.0) as u64,
                        text: word.text,
                        syllables: None,
                    })
                    .collect(),
            ),
            agent: None,
            background: None,
        })
        .collect();
    if lines.is_empty() {
        return Err(AppError::Message("El alineador no devolvio lineas".into()));
    }
    Ok((
        Lyrics {
            synced: true,
            lines,
            source: format!("{} + whisper", lyrics.source),
            timing_doubtful: None,
        },
        is_trusted,
    ))
}
