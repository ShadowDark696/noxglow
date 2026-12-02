use crate::contract::{Lyrics, Track};
use base64::Engine;
use serde_json::Value;

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let keyword = crate::lyrics::providers::query(track);
    let search: Value = client
        .get("https://krcs.kugou.com/search")
        .query(&[
            ("ver", "1".to_string()),
            ("man", "yes".to_string()),
            ("client", "mobi".to_string()),
            ("keyword", keyword),
            ("duration", track.duration_ms.to_string()),
            ("hash", String::new()),
            ("album_audio_id", String::new()),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let candidate = search.get("candidates")?.as_array()?.iter().find(|item| {
        let name = item
            .get("song")
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        let found_ms = item
            .get("duration")
            .and_then(|value| value.as_u64())
            .unwrap_or(0);
        crate::lyrics::providers::same_song(&track.title, name)
            && crate::lyrics::providers::close_duration(track, found_ms)
    })?;
    let id = value_text(candidate.get("id")?)?;
    let access_key = value_text(candidate.get("accesskey")?)?;
    let download: Value = client
        .get("https://krcs.kugou.com/download")
        .query(&[
            ("ver", "1".to_string()),
            ("client", "mobi".to_string()),
            ("id", id),
            ("accesskey", access_key),
            ("fmt", "lrc".to_string()),
            ("charset", "utf8".to_string()),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let content = download.get("content")?.as_str()?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(content)
        .ok()?;
    let text = String::from_utf8_lossy(&decoded);
    crate::lyrics::providers::from_lrc(&text, "kugou")
}

fn value_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kugou_text_can_be_a_string_or_a_number() {
        assert_eq!(value_text(&json!("Candidate")), Some("Candidate".into()));
        assert_eq!(value_text(&json!(175)), Some("175".into()));
        assert_eq!(value_text(&json!(null)), None);
        assert_eq!(value_text(&json!([1])), None);
    }
}
