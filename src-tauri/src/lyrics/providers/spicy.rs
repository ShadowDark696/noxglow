use crate::contract::{LyricLine, LyricWord, Lyrics, SourceId, Track};
use serde_json::Value;

const API: &str = "https://api.spicylyrics.org";

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    if track.source != SourceId::Spotify {
        return None;
    }
    let key = std::env::var("NOXGLOW_SPICY_KEY").ok()?;
    if key.trim().is_empty() {
        return None;
    }
    let id = track.id.trim_start_matches("spotify:");
    let response = client
        .get(format!("{API}/v1/lyrics/{id}"))
        .header("Authorization", format!("Bearer {}", key.trim()))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let payload: Value = response.json().await.ok()?;
    let body = payload.get("Body").unwrap_or(&payload);
    let content = body.get("Content")?.as_array()?;
    let mut lines = Vec::new();
    for entry in content {
        let start_ms = entry.get("StartTime").and_then(as_millis)?;
        let end_ms = entry
            .get("EndTime")
            .and_then(as_millis)
            .unwrap_or(start_ms + 4_000);
        let text = entry
            .get("Text")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .trim()
            .to_string();
        let words = entry
            .get("Syllables")
            .and_then(|value| value.as_array())
            .map(|syllables| {
                syllables
                    .iter()
                    .filter_map(|syllable| {
                        Some(LyricWord {
                            start_ms: syllable.get("StartTime").and_then(as_millis)?,
                            end_ms: syllable
                                .get("EndTime")
                                .and_then(as_millis)
                                .unwrap_or(start_ms + 1_000),
                            text: syllable.get("Text")?.as_str()?.to_string(),
                            syllables: None,
                        })
                    })
                    .collect::<Vec<_>>()
            });
        if text.is_empty() {
            continue;
        }
        lines.push(LyricLine {
            start_ms,
            end_ms,
            text,
            words: words.filter(|value| !value.is_empty()),
            agent: entry
                .get("OppositeAligned")
                .and_then(|value| value.as_bool())
                .filter(|value| *value)
                .map(|_| "v2".to_string()),
            background: None,
        });
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort_by_key(|line| line.start_ms);
    Some(Lyrics {
        synced: true,
        lines,
        source: "spicy".into(),

        timing_doubtful: None,
    })
}

fn as_millis(value: &Value) -> Option<u64> {
    let number = value.as_f64()?;
    Some(if number > 1_000_000.0 {
        number as u64
    } else {
        (number * 1000.0) as u64
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn timestamps_are_millis_in_both_scales() {
        assert_eq!(as_millis(&json!(12.345)), Some(12_345));
        assert_eq!(as_millis(&json!(1_500_000.0)), Some(1_500_000));
        assert_eq!(as_millis(&json!("12")), None);
    }
}
