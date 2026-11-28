use crate::contract::LyricLine;
use crate::error::{AppError, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use tauri::{AppHandle, Manager};

const ENV_ENDPOINT: &str = "NOXGLOW_TRANSLATE_ENDPOINT";
const ENV_KEY: &str = "NOXGLOW_TRANSLATE_KEY";
const CACHE_FOLDER: &str = "translations";

pub type TranslationFuture<'a> = Pin<Box<dyn Future<Output = Result<Vec<String>>> + Send + 'a>>;

pub trait TranslationProvider: Send + Sync {
    fn name(&self) -> &'static str;
    fn translate<'a>(
        &'a self,
        client: &'a reqwest::Client,
        texts: &'a [String],
        target: &'a str,
    ) -> TranslationFuture<'a>;
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum TranslatedText {
    Single(String),
    Many(Vec<String>),
}

#[derive(Debug, Deserialize)]
struct LibreResponse {
    #[serde(rename = "translatedText")]
    translated: TranslatedText,
}

pub struct LibreTranslateProvider {
    endpoint: String,
    api_key: String,
}

impl LibreTranslateProvider {
    pub fn new(endpoint: String) -> Self {
        let api_key = std::env::var(ENV_KEY).unwrap_or_default();
        Self { endpoint, api_key }
    }
}

impl TranslationProvider for LibreTranslateProvider {
    fn name(&self) -> &'static str {
        "libretranslate"
    }

    fn translate<'a>(
        &'a self,
        client: &'a reqwest::Client,
        texts: &'a [String],
        target: &'a str,
    ) -> TranslationFuture<'a> {
        Box::pin(async move {
            let body = serde_json::json!({
                "q": texts,
                "source": "auto",
                "target": target,
                "format": "text",
                "api_key": self.api_key,
            });
            let response = client.post(&self.endpoint).json(&body).send().await?;
            if !response.status().is_success() {
                return Err(AppError::Message(format!(
                    "translation service answered {}",
                    response.status()
                )));
            }
            let payload: LibreResponse = response.json().await?;
            match payload.translated {
                TranslatedText::Many(lines) => Ok(lines),
                TranslatedText::Single(line) => Ok(vec![line]),
            }
        })
    }
}

pub fn provider() -> Result<Box<dyn TranslationProvider>> {
    let endpoint = std::env::var(ENV_ENDPOINT)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::NotConfigured("translation endpoint".into()))?;
    Ok(Box::new(LibreTranslateProvider::new(endpoint)))
}

pub fn configured() -> bool {
    provider().is_ok()
}

pub fn valid_target(target: &str) -> bool {
    !target.is_empty()
        && target.len() <= 16
        && target
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

pub fn cache_key(lines: &[LyricLine], target: &str) -> String {
    let mut hasher = Sha256::new();
    for line in lines {
        hasher.update(line.text.as_bytes());
        hasher.update(b"\n");
    }
    hasher.update(b"|");
    hasher.update(target.as_bytes());
    hex::encode(hasher.finalize())
}

fn cache_path(app: &AppHandle, key: &str) -> Option<PathBuf> {
    let short = key.get(..32).unwrap_or(key);
    app.path()
        .app_cache_dir()
        .ok()
        .map(|dir| dir.join(CACHE_FOLDER).join(format!("{short}.json")))
}

pub fn cached(app: &AppHandle, key: &str) -> Option<Vec<LyricLine>> {
    let raw = std::fs::read_to_string(cache_path(app, key)?).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn store(app: &AppHandle, key: &str, lines: &[LyricLine]) -> Result<()> {
    let path = cache_path(app, key)
        .ok_or_else(|| AppError::Message("translation cache is unavailable".into()))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_string(lines)?)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

pub async fn translate_lines(
    client: &reqwest::Client,
    provider: &dyn TranslationProvider,
    lines: &[LyricLine],
    target: &str,
) -> Result<Vec<LyricLine>> {
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    let texts: Vec<String> = lines.iter().map(|line| line.text.clone()).collect();
    let translated = provider.translate(client, &texts, target).await?;
    if translated.len() != lines.len() {
        return Err(AppError::Message(format!(
            "translation service returned {} lines for {}",
            translated.len(),
            lines.len()
        )));
    }
    let mut result = lines.to_vec();
    for (line, text) in result.iter_mut().zip(translated) {
        if !text.trim().is_empty() {
            line.text = text;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn line(text: &str) -> LyricLine {
        LyricLine {
            start_ms: 0,
            end_ms: 1000,
            text: text.into(),
            words: None,
            agent: None,
            background: None,
        }
    }

    #[test]
    fn cache_key_changes_with_language() {
        let lines = vec![line("hola")];
        assert_ne!(cache_key(&lines, "en"), cache_key(&lines, "es"));
    }

    #[test]
    fn cache_key_changes_with_lyrics() {
        assert_ne!(
            cache_key(&[line("hola")], "en"),
            cache_key(&[line("adios")], "en")
        );
    }

    #[test]
    fn cache_key_is_stable() {
        let lines = vec![line("hola"), line("mundo")];
        assert_eq!(cache_key(&lines, "en"), cache_key(&lines, "en"));
    }

    #[test]
    fn blank_target_is_rejected() {
        assert!(!valid_target(""));
        assert!(!valid_target("with space"));
        assert!(valid_target("pt-BR"));
    }

    fn test_client(timeout: Duration) -> reqwest::Client {
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("client")
    }

    #[test]
    fn empty_lines_translate_to_nothing() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let client = test_client(Duration::from_millis(400));
        let provider = LibreTranslateProvider::new(String::new());
        let result = runtime
            .block_on(translate_lines(&client, &provider, &[], "en"))
            .expect("empty input");
        assert!(result.is_empty());
    }

    #[test]
    fn offline_provider_returns_typed_error() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let client = test_client(Duration::from_millis(400));
        let provider = LibreTranslateProvider::new("http://127.0.0.1:1/translate".into());
        let result = runtime.block_on(translate_lines(&client, &provider, &[line("hola")], "en"));
        assert!(result.is_err());
    }
}
