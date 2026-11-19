use crate::contract::Lyrics;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Translation {
    #[serde(rename = "translatedText")]
    translated_text: String,
}

pub fn configured() -> bool {
    std::env::var("NOXGLOW_TRANSLATE_ENDPOINT")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
}

pub async fn translate(client: &reqwest::Client, lyrics: &Lyrics, target: &str) -> Option<Lyrics> {
    let endpoint = std::env::var("NOXGLOW_TRANSLATE_ENDPOINT").ok()?;
    let api_key = std::env::var("NOXGLOW_TRANSLATE_KEY").unwrap_or_default();
    let mut translated = lyrics.clone();
    for line in &mut translated.lines {
        let body = serde_json::json!({
            "q": line.text,
            "source": "auto",
            "target": target,
            "format": "text",
            "api_key": api_key,
        });
        let response = client.post(&endpoint).json(&body).send().await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let payload: Translation = response.json().await.ok()?;
        if !payload.translated_text.trim().is_empty() {
            line.text = payload.translated_text;
        }
    }
    Some(translated)
}
