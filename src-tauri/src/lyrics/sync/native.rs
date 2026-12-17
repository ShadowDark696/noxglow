use super::engine;
use super::pure::{self, Heard};
use crate::error::{AppError, Result};
use serde::Deserialize;
use tauri::AppHandle;

pub fn ready(app: &AppHandle) -> bool {
    engine::home(app)
        .map(|dir| engine::binary(&dir).is_file() && engine::model(&dir).is_file())
        .unwrap_or(false)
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

pub fn transcribe(app: &AppHandle, samples: &[i16]) -> Result<Vec<Heard>> {
    let dir = engine::home(app)?;
    let work =
        std::env::temp_dir().join(format!("noxglow-native-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&work).map_err(AppError::from)?;
    let input = work.join("song.wav");
    std::fs::write(&input, engine::wav(samples)).map_err(AppError::from)?;
    let output = work.join("song");
    let threads = std::thread::available_parallelism()
        .map(|count| count.get().clamp(2, 8))
        .unwrap_or(4);
    let status = std::process::Command::new(engine::binary(&dir))
        .current_dir(engine::binary_dir(&dir))
        .env("LD_LIBRARY_PATH", engine::binary_dir(&dir))
        .arg("-m")
        .arg(engine::model(&dir))
        .arg("-f")
        .arg(&input)
        .args(["-l", "auto", "-ml", "1", "-sow", "-oj", "-np", "-t"])
        .arg(threads.to_string())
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
