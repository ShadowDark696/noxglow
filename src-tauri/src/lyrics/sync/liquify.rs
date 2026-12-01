use super::engine;
use crate::contract::{LyricLine, LyricWord, Lyrics, Track};
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

const BRIDGE: &str = include_str!("liquify_bridge.py");
const LIMIT: Duration = Duration::from_secs(15 * 60);

#[derive(Deserialize)]
struct Word {
    #[serde(rename = "startMs")]
    start_ms: f64,
    #[serde(rename = "endMs")]
    end_ms: f64,
    text: String,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "startMs")]
    start_ms: f64,
    #[serde(rename = "endMs")]
    end_ms: f64,
    text: String,
    words: Vec<Word>,
    #[serde(default)]
    background: Vec<Word>,
}

#[derive(Deserialize)]
pub(super) struct Output {
    lines: Vec<Line>,
    #[serde(default)]
    pub(super) verdict: Option<String>,
}

fn root() -> Option<PathBuf> {
    let base = std::env::var_os("NOXGLOW_ALIGNER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Liquify\tools\aligner"));
    python(&base).is_file().then_some(base)
}

fn python(base: &std::path::Path) -> PathBuf {
    base.join(".venv").join("Scripts").join("python.exe")
}

pub fn available() -> bool {
    root().is_some()
}

fn words(items: Vec<Word>) -> Vec<LyricWord> {
    items
        .into_iter()
        .map(|word| LyricWord {
            start_ms: word.start_ms.max(0.0) as u64,
            end_ms: word.end_ms.max(word.start_ms + 1.0) as u64,
            text: word.text,
            syllables: None,
        })
        .collect()
}

pub async fn align(
    track: &Track,
    lyrics: &Lyrics,
    samples: &[i16],
    stage: impl Fn(&str),
) -> Result<Lyrics> {
    let base =
        root().ok_or_else(|| AppError::Message("No encontre el alineador de Liquify".into()))?;
    let work =
        std::env::temp_dir().join(format!("noxglow-align-{}", uuid::Uuid::new_v4().simple()));
    tokio::fs::create_dir_all(&work).await?;
    let audio = work.join("song.wav");
    let text = work.join("lyrics.txt");
    let script = work.join("bridge.py");
    tokio::fs::write(&audio, engine::wav(samples)).await?;
    let joined = lyrics
        .lines
        .iter()
        .map(|line| line.text.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    tokio::fs::write(&text, joined).await?;
    tokio::fs::write(&script, BRIDGE).await?;
    let result =
        tokio::time::timeout(LIMIT, run(&base, &[&script, &audio, &text], track, stage)).await;
    let _ = tokio::fs::remove_dir_all(&work).await;
    let output = result.map_err(|_| AppError::Message("El alineador tardo demasiado".into()))??;
    if output.verdict.as_deref() == Some("dudosa") {
        tracing::warn!("liquify aligner marked the sync as doubtful");
    }
    into_lyrics(output, format!("{} + liquify", lyrics.source))
}

pub(super) fn into_lyrics(output: Output, source: String) -> Result<Lyrics> {
    let lines: Vec<LyricLine> = output
        .lines
        .into_iter()
        .map(|line| {
            let background = words(line.background);
            LyricLine {
                start_ms: line.start_ms.max(0.0) as u64,
                end_ms: line.end_ms.max(line.start_ms + 1.0) as u64,
                text: line.text,
                words: Some(words(line.words)),
                agent: None,
                background: (!background.is_empty()).then_some(background),
            }
        })
        .collect();
    if lines.is_empty() {
        return Err(AppError::Message("El alineador no devolvio lineas".into()));
    }
    Ok(Lyrics {
        synced: true,
        lines,
        source,
        timing_doubtful: None,
    })
}

async fn run(
    base: &std::path::Path,
    files: &[&std::path::Path; 3],
    track: &Track,
    stage: impl Fn(&str),
) -> Result<Output> {
    let mut command = tokio::process::Command::new(python(base));
    command
        .current_dir(base)
        .env("PYTHONPATH", base)
        .env("PYTHONIOENCODING", "utf-8")
        .args(files)
        .arg(&track.title)
        .arg(&track.artist)
        .arg((track.duration_ms as f64 / 1000.0).to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    read_output(command, stage).await
}

pub(super) async fn read_output(
    mut command: tokio::process::Command,
    stage: impl Fn(&str),
) -> Result<Output> {
    engine::hide(&mut command);
    let mut child = command.spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Message("El alineador no respondio".into()))?;
    let mut reader = BufReader::new(stdout).lines();
    let mut output = None;
    while let Some(line) = reader.next_line().await? {
        if let Some(path) = line.strip_prefix("saved:") {
            tracing::info!(path, "lyrics saved to the liquify database");
        } else if let Some(name) = line.strip_prefix("stage:") {
            stage(name);
        } else if let Some(json) = line.strip_prefix("result:") {
            output = Some(serde_json::from_str::<Output>(json)?);
        }
    }
    let finished = child.wait_with_output().await?;
    match output {
        Some(value) => Ok(value),
        None => Err(AppError::Message(format!(
            "El alineador fallo: {}",
            String::from_utf8_lossy(&finished.stderr)
                .lines()
                .last()
                .unwrap_or_default()
        ))),
    }
}
