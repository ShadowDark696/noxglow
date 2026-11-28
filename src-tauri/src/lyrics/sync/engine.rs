use crate::error::{AppError, Result};
use futures_util::StreamExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tokio::io::AsyncWriteExt;

const ENGINE_URL: &str =
    "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
const ENGINE_SHA: &str = "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b";
const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin";
const MODEL_SHA: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";
const RATE: u32 = 16_000;
const STALL: std::time::Duration = std::time::Duration::from_secs(20);
const CEILING: std::time::Duration = std::time::Duration::from_secs(600);

pub struct HeardWord {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

fn home(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("whisper"))
}

fn binary(dir: &Path) -> PathBuf {
    dir.join("Release").join("whisper-cli.exe")
}

fn model(dir: &Path) -> PathBuf {
    dir.join("ggml-small-q5_1.bin")
}

pub fn ready(app: &AppHandle) -> bool {
    home(app)
        .map(|dir| binary(&dir).is_file() && model(&dir).is_file())
        .unwrap_or(false)
}

pub async fn install(
    app: &AppHandle,
    http: &reqwest::Client,
    progress: impl Fn(f64),
) -> Result<()> {
    if !cfg!(windows) {
        return Err(AppError::Message("Por ahora solo en Windows".into()));
    }
    let dir = home(app)?;
    tokio::fs::create_dir_all(&dir).await?;
    if !binary(&dir).is_file() {
        let archive = dir.join("engine.zip");
        download(http, ENGINE_URL, ENGINE_SHA, &archive, |value| {
            progress(value * 0.05)
        })
        .await?;
        extract(&archive, &dir).await?;
        let _ = tokio::fs::remove_file(&archive).await;
    }
    if !model(&dir).is_file() {
        download(http, MODEL_URL, MODEL_SHA, &model(&dir), |value| {
            progress(0.05 + value * 0.95)
        })
        .await?;
    }
    progress(1.0);
    Ok(())
}

async fn download(
    http: &reqwest::Client,
    url: &str,
    expected: &str,
    target: &Path,
    progress: impl Fn(f64),
) -> Result<()> {
    let response = http
        .get(url)
        .timeout(CEILING)
        .send()
        .await?
        .error_for_status()?;
    let size = response.content_length().unwrap_or(0).max(1) as f64;
    let partial = target.with_extension("part");
    let mut file = tokio::fs::File::create(&partial).await?;
    let mut hasher = Sha256::new();
    let mut received = 0u64;
    let mut stream = response.bytes_stream();
    loop {
        let Ok(next) = tokio::time::timeout(STALL, stream.next()).await else {
            let _ = tokio::fs::remove_file(&partial).await;
            return Err(AppError::Message(
                "La descarga se trabo, proba de nuevo".into(),
            ));
        };
        let Some(chunk) = next else {
            break;
        };
        let chunk = chunk?;
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        received += chunk.len() as u64;
        progress((received as f64 / size).min(1.0));
    }
    file.flush().await?;
    drop(file);
    if hex::encode(hasher.finalize()) != expected {
        let _ = tokio::fs::remove_file(&partial).await;
        return Err(AppError::Message(
            "La descarga llego distinta, proba de nuevo".into(),
        ));
    }
    tokio::fs::rename(&partial, target).await?;
    Ok(())
}

async fn extract(archive: &Path, dir: &Path) -> Result<()> {
    let mut command = tokio::process::Command::new("tar");
    command.arg("-xf").arg(archive).arg("-C").arg(dir);
    hide(&mut command);
    if command.status().await?.success() {
        Ok(())
    } else {
        Err(AppError::Message(
            "No se pudo descomprimir el motor de voz".into(),
        ))
    }
}

#[cfg(windows)]
pub(super) fn hide(command: &mut tokio::process::Command) {
    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
pub(super) fn hide(_command: &mut tokio::process::Command) {}

#[cfg(windows)]
pub(super) fn hide_std(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
pub(super) fn hide_std(_command: &mut std::process::Command) {}

pub(super) fn wav(samples: &[i16]) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

#[derive(Deserialize)]
struct Output {
    transcription: Vec<Segment>,
}

#[derive(Deserialize)]
struct Segment {
    offsets: Offsets,
    text: String,
}

#[derive(Deserialize)]
struct Offsets {
    from: u64,
    to: u64,
}

fn read_words(bytes: &[u8]) -> Result<Vec<HeardWord>> {
    let output: Output = serde_json::from_str(&String::from_utf8_lossy(bytes))?;
    Ok(output
        .transcription
        .into_iter()
        .filter_map(|segment| {
            let text = segment.text.trim().to_string();
            let noise = text.is_empty() || text.starts_with('[') || text.starts_with('(');
            (!noise).then_some(HeardWord {
                start_ms: segment.offsets.from,
                end_ms: segment.offsets.to.max(segment.offsets.from + 1),
                text,
            })
        })
        .collect())
}

pub async fn transcribe(app: &AppHandle, samples: &[i16], hint: &str) -> Result<Vec<HeardWord>> {
    let dir = home(app)?;
    let work = std::env::temp_dir().join(format!("noxglow-sync-{}", uuid::Uuid::new_v4().simple()));
    tokio::fs::create_dir_all(&work).await?;
    let input = work.join("song.wav");
    tokio::fs::write(&input, wav(samples)).await?;
    let output = work.join("song");
    let threads = std::thread::available_parallelism()
        .map(|count| count.get().clamp(2, 8))
        .unwrap_or(4);
    let mut command = tokio::process::Command::new(binary(&dir));
    command
        .current_dir(dir.join("Release"))
        .arg("-m")
        .arg(model(&dir))
        .arg("-f")
        .arg(&input)
        .args(["-l", "auto", "-ml", "1", "-sow", "-oj", "-np", "-t"])
        .arg(threads.to_string())
        .arg("--prompt")
        .arg(hint)
        .arg("-of")
        .arg(&output);
    hide(&mut command);
    let done = command.output().await;
    let words = match done {
        Ok(done) if done.status.success() => tokio::fs::read(output.with_extension("json"))
            .await
            .map_err(AppError::from)
            .and_then(|bytes| read_words(&bytes)),
        Ok(done) => Err(AppError::Message(format!(
            "El motor de voz fallo: {}",
            String::from_utf8_lossy(&done.stderr)
                .chars()
                .take(200)
                .collect::<String>()
        ))),
        Err(error) => Err(AppError::from(error)),
    };
    let _ = tokio::fs::remove_dir_all(&work).await;
    words
}
