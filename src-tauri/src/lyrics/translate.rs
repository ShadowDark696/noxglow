use crate::contract::{LyricLine, Settings};
use crate::error::{AppError, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const ENV_ENDPOINT: &str = "NOXGLOW_TRANSLATE_ENDPOINT";
const ENV_KEY: &str = "NOXGLOW_TRANSLATE_KEY";
const CACHE_FOLDER: &str = "translations";
const CACHE_VERSION: &str = "v2";
const ATTEMPTS: usize = 3;
const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub url: String,
    pub key: String,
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

fn trimmed(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

pub fn endpoint(settings: &Settings) -> Option<Endpoint> {
    let url = trimmed(&settings.translation.endpoint).or_else(|| {
        std::env::var(ENV_ENDPOINT)
            .ok()
            .and_then(|value| trimmed(&value))
    })?;
    let key = trimmed(&settings.translation.api_key)
        .or_else(|| trimmed(&crate::integrations::keys::get().translation_key))
        .or_else(|| {
            std::env::var(ENV_KEY)
                .ok()
                .and_then(|value| trimmed(&value))
        })
        .unwrap_or_default();
    Some(Endpoint { url, key })
}

pub fn configured(settings: &Settings) -> bool {
    endpoint(settings).is_some()
}

pub fn valid_target(target: &str) -> bool {
    !target.is_empty()
        && target.len() <= 16
        && target
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

pub fn line_key(text: &str, target: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher.update(b"|");
    hasher.update(target.as_bytes());
    hex::encode(hasher.finalize())
}

fn cache_path(app: &AppHandle, key: &str) -> Option<PathBuf> {
    let short = key.get(..32).unwrap_or(key);
    app.path()
        .app_cache_dir()
        .ok()
        .map(|dir| dir.join(CACHE_FOLDER).join(CACHE_VERSION).join(short))
}

pub fn cached_line(app: &AppHandle, key: &str) -> Option<String> {
    let raw = std::fs::read_to_string(cache_path(app, key)?).ok()?;
    let text = raw.trim_end_matches('\n').to_string();
    (!text.is_empty()).then_some(text)
}

pub fn store_line(app: &AppHandle, key: &str, text: &str) -> Result<()> {
    let path = cache_path(app, key)
        .ok_or_else(|| AppError::Message("translation cache is unavailable".into()))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, format!("{text}\n"))?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

async fn request(
    client: &reqwest::Client,
    endpoint: &Endpoint,
    texts: &[String],
    target: &str,
) -> Result<Vec<String>> {
    let body = serde_json::json!({
        "q": texts,
        "source": "auto",
        "target": target,
        "format": "text",
        "api_key": endpoint.key,
    });
    let response = client
        .post(&endpoint.url)
        .timeout(TIMEOUT)
        .json(&body)
        .send()
        .await?;
    if !response.status().is_success() {
        return Err(AppError::Message(format!(
            "translation service answered {}",
            response.status()
        )));
    }
    let payload: LibreResponse = response.json().await?;
    let lines = match payload.translated {
        TranslatedText::Many(lines) => lines,
        TranslatedText::Single(line) => vec![line],
    };
    if lines.len() != texts.len() {
        return Err(AppError::Message(format!(
            "translation service returned {} lines for {}",
            lines.len(),
            texts.len()
        )));
    }
    Ok(lines)
}

pub async fn translate_text(
    client: &reqwest::Client,
    endpoint: &Endpoint,
    texts: &[String],
    target: &str,
) -> Result<Vec<String>> {
    let mut attempt = 0;
    loop {
        attempt += 1;
        match request(client, endpoint, texts, target).await {
            Ok(lines) => return Ok(lines),
            Err(error) if attempt < ATTEMPTS => {
                tracing::debug!(%error, attempt, "translation attempt failed");
                tokio::time::sleep(Duration::from_millis(250 * attempt as u64)).await;
            }
            Err(error) => return Err(error),
        }
    }
}

pub async fn translate_cached(
    app: &AppHandle,
    client: &reqwest::Client,
    settings: &Settings,
    lines: &[LyricLine],
    target: &str,
) -> Vec<LyricLine> {
    if lines.is_empty() {
        return Vec::new();
    }
    let Some(endpoint) = endpoint(settings) else {
        return lines.to_vec();
    };
    let mut texts: Vec<Option<String>> = Vec::with_capacity(lines.len());
    let mut missing: Vec<String> = Vec::new();
    for line in lines {
        let text = line.text.trim();
        if text.is_empty() {
            texts.push(None);
            continue;
        }
        match cached_line(app, &line_key(text, target)) {
            Some(hit) => texts.push(Some(hit)),
            None => {
                if !missing.iter().any(|seen| seen == text) {
                    missing.push(text.to_string());
                }
                texts.push(None);
            }
        }
    }
    let mut translated: Vec<String> = Vec::new();
    if !missing.is_empty() {
        match translate_text(client, &endpoint, &missing, target).await {
            Ok(values) => {
                for (source, value) in missing.iter().zip(values.iter()) {
                    if let Err(error) = store_line(app, &line_key(source, target), value) {
                        tracing::debug!(%error, "translation cache write failed");
                    }
                }
                translated = values;
            }
            Err(error) => {
                tracing::warn!(%error, "lyrics translation failed, keeping the original");
                return lines.to_vec();
            }
        }
    }
    let mut result = lines.to_vec();
    for (line, slot) in result.iter_mut().zip(texts.iter()) {
        let text = match slot {
            Some(hit) => Some(hit.clone()),
            None => {
                let trimmed = line.text.trim().to_string();
                missing
                    .iter()
                    .position(|value| value == &trimmed)
                    .and_then(|index| translated.get(index).cloned())
            }
        };
        if let Some(text) = text {
            let text = text.trim();
            if !text.is_empty() {
                line.text = text.to_string();
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn test_client() -> reqwest::Client {
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .expect("client")
    }

    fn fake_server(first_status: &'static str) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer);
                let hit = counter.fetch_add(1, Ordering::SeqCst);
                let body = r#"{"translatedText":["hola mundo"]}"#;
                let status = if hit == 0 { first_status } else { "200 OK" };
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{address}/translate"), hits)
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime")
    }

    #[test]
    fn endpoint_falls_back_to_env_only_when_settings_are_empty() {
        let mut settings = Settings::default();
        settings.translation.endpoint = "  ".into();
        assert!(endpoint(&settings).is_none());
        settings.translation.endpoint = " http://127.0.0.1:8080/translate ".into();
        let found = endpoint(&settings).expect("endpoint");
        assert_eq!(found.url, "http://127.0.0.1:8080/translate");
    }

    #[test]
    fn line_key_changes_with_language_and_text() {
        assert_ne!(line_key("hola", "en"), line_key("hola", "es"));
        assert_ne!(line_key("hola", "en"), line_key("adios", "en"));
        assert_eq!(line_key("hola", "en"), line_key("hola", "en"));
    }

    #[test]
    fn blank_target_is_rejected() {
        assert!(!valid_target(""));
        assert!(!valid_target("with space"));
        assert!(valid_target("pt-BR"));
        assert!(valid_target("es"));
        assert!(valid_target("zh_Hans"));
        assert!(!valid_target("es.ES"));
        assert!(!valid_target("a\u{f1}o"));
        assert!(valid_target(&"a".repeat(16)));
        assert!(!valid_target(&"a".repeat(17)));
    }

    fn always(status: &'static str, body: &'static str) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer);
                counter.fetch_add(1, Ordering::SeqCst);
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{address}/translate"), hits)
    }

    #[test]
    fn an_answer_with_the_wrong_number_of_lines_is_refused() {
        let (url, hits) = always("200 OK", r#"{"translatedText":["solo una"]}"#);
        let endpoint = Endpoint {
            url,
            key: String::new(),
        };
        let client = test_client();
        let error = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["one".to_string(), "two".to_string()],
                "es",
            ))
            .expect_err("mismatch");
        assert!(error.to_string().contains("1 lines for 2"), "{error}");
        assert_eq!(hits.load(Ordering::SeqCst), ATTEMPTS);
    }

    #[test]
    fn a_single_string_answer_is_accepted() {
        let (url, _) = always("200 OK", r#"{"translatedText":"hola"}"#);
        let endpoint = Endpoint {
            url,
            key: String::new(),
        };
        let client = test_client();
        let lines = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["hello".to_string()],
                "es",
            ))
            .expect("single");
        assert_eq!(lines, vec!["hola".to_string()]);
    }

    #[test]
    fn a_service_that_never_answers_gives_up_after_three_tries() {
        let (url, hits) = always("503 Service Unavailable", "{}");
        let endpoint = Endpoint {
            url,
            key: String::new(),
        };
        let client = test_client();
        let error = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["hello".to_string()],
                "es",
            ))
            .expect_err("down");
        assert!(error.to_string().contains("503"), "{error}");
        assert_eq!(hits.load(Ordering::SeqCst), ATTEMPTS);
    }

    #[test]
    fn line_keys_are_sha256_hex() {
        let key = line_key("hola", "en");
        assert_eq!(key.len(), 64);
        assert!(key.chars().all(|ch| ch.is_ascii_hexdigit()));
    }

    #[test]
    fn a_fake_server_answers_the_batch() {
        let (url, hits) = fake_server("200 OK");
        let endpoint = Endpoint {
            url,
            key: String::new(),
        };
        let client = test_client();
        let result = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["hello world".to_string()],
                "es",
            ))
            .expect("translation");
        assert_eq!(result, vec!["hola mundo".to_string()]);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_failing_server_is_retried() {
        let (url, hits) = fake_server("500 Internal Server Error");
        let endpoint = Endpoint {
            url,
            key: String::new(),
        };
        let client = test_client();
        let result = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["hello world".to_string()],
                "es",
            ))
            .expect("retry should succeed");
        assert_eq!(result.len(), 1);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_dead_server_gives_a_typed_error() {
        let endpoint = Endpoint {
            url: "http://127.0.0.1:1/translate".into(),
            key: String::new(),
        };
        let client = test_client();
        let error = runtime()
            .block_on(translate_text(
                &client,
                &endpoint,
                &["hello".to_string()],
                "es",
            ))
            .expect_err("dead server");
        assert!(!error.to_string().is_empty());
    }
}
