use super::engine;
use super::pure::{self, Heard};
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

const ENGINE_URL: &str =
    "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
const ENGINE_SHA: &str = "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b";
const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin";
const MODEL_SHA: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";

pub fn models_dir() -> PathBuf {
    std::env::var_os("NOXGLOW_MODELS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target-agent").join("models"))
}

fn binary(dir: &Path) -> PathBuf {
    dir.join("Release").join("whisper-cli.exe")
}

fn model(dir: &Path) -> PathBuf {
    dir.join("ggml-small-q5_1.bin")
}

pub fn ready() -> bool {
    let dir = models_dir();
    binary(&dir).is_file() && model(&dir).is_file()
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

pub fn heard(bytes: &[u8]) -> Result<Vec<Heard>> {
    let output: Output = serde_json::from_str(&String::from_utf8_lossy(bytes))?;
    Ok(output
        .transcription
        .into_iter()
        .filter_map(|segment| {
            let key = pure::norm(segment.text.trim());
            (!key.is_empty()).then_some(Heard {
                key,
                start_ms: segment.offsets.from as f64,
                end_ms: segment.offsets.to.max(segment.offsets.from + 1) as f64,
            })
        })
        .collect())
}

pub fn install() -> Result<()> {
    if !cfg!(windows) {
        return Err(AppError::Message("Por ahora solo en Windows".into()));
    }
    let dir = models_dir();
    std::fs::create_dir_all(&dir).map_err(AppError::from)?;
    if !binary(&dir).is_file() {
        let archive = dir.join("engine.zip");
        download(ENGINE_URL, ENGINE_SHA, &archive)?;
        extract(&archive, &dir)?;
        let _ = std::fs::remove_file(&archive);
    }
    if !model(&dir).is_file() {
        download(MODEL_URL, MODEL_SHA, &model(&dir))?;
    }
    Ok(())
}

fn download(url: &str, expected: &str, target: &Path) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let response = std::process::Command::new("curl")
        .args(["-fsSL", "-o"])
        .arg(target)
        .arg(url)
        .output()
        .map_err(AppError::from)?;
    if !response.status.success() {
        return Err(AppError::Message(
            "La descarga del motor de voz fallo".into(),
        ));
    }
    let mut file = std::fs::File::open(target).map_err(AppError::from)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65_536];
    loop {
        let read = file.read(&mut buffer).map_err(AppError::from)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    if hex::encode(hasher.finalize()) != expected {
        let _ = std::fs::remove_file(target);
        return Err(AppError::Message(
            "La descarga llego distinta, proba de nuevo".into(),
        ));
    }
    Ok(())
}

fn extract(archive: &Path, dir: &Path) -> Result<()> {
    let status = std::process::Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(dir)
        .status()
        .map_err(AppError::from)?;
    if status.success() {
        Ok(())
    } else {
        Err(AppError::Message(
            "No se pudo descomprimir el motor de voz".into(),
        ))
    }
}

pub fn transcribe(samples: &[i16], prompt: &str) -> Result<Vec<Heard>> {
    let dir = models_dir();
    let work =
        std::env::temp_dir().join(format!("noxglow-native-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&work).map_err(AppError::from)?;
    let input = work.join("song.wav");
    std::fs::write(&input, engine::wav(samples)).map_err(AppError::from)?;
    let output = work.join("song");
    let threads = std::thread::available_parallelism()
        .map(|count| count.get().clamp(2, 8))
        .unwrap_or(4);
    let hint: String = prompt.chars().take(220).collect();
    let status = std::process::Command::new(binary(&dir))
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
        .arg(&output)
        .status()
        .map_err(AppError::from)?;
    let result = if status.success() {
        std::fs::read(output.with_extension("json"))
            .map_err(AppError::from)
            .and_then(|bytes| heard(&bytes))
    } else {
        Err(AppError::Message("El motor de voz fallo".into()))
    };
    let _ = std::fs::remove_dir_all(&work);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_with_a_key_survive() {
        let payload = r#"{"transcription":[
            {"offsets":{"from":100,"to":700},"text":"  Hola  "},
            {"offsets":{"from":800,"to":900},"text":"[Musica]"},
            {"offsets":{"from":1000,"to":1100},"text":"corazón"},
            {"offsets":{"from":1200,"to":1200},"text":"mundo"}
        ]}"#;
        let words = heard(payload.as_bytes()).expect("words");
        assert_eq!(words.len(), 4);
        assert_eq!(words[0].key, "hola");
        assert_eq!(words[0].start_ms, 100.0);
        assert_eq!(words[1].key, "musica");
        assert_eq!(words[2].key, "corazón");
        assert_eq!(words[3].end_ms, 1201.0);
    }

    #[test]
    fn a_broken_transcript_is_an_error() {
        assert!(heard(b"not json").is_err());
        assert!(heard(b"{\"transcription\":[]}").is_ok());
    }
}
