use crate::contract::Track;

const SEARCH_URL: &str = "https://www.youtube.com/results";
const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const MAX_HEIGHT: u64 = 1080;
const DURATION_TOLERANCE: u64 = 6;
const PLAYER_AGENT: &str = "com.google.android.youtube/20.10.38 (Linux; U; Android 11) gzip";

struct Candidate {
    id: String,
    seconds: u64,
}

fn parse_clock(text: &str) -> Option<u64> {
    text.split(':').try_fold(0u64, |total, part| {
        Some(total * 60 + part.parse::<u64>().ok()?)
    })
}

fn candidates(page: &str) -> Vec<Candidate> {
    let marker = "\"videoRenderer\":{\"videoId\":\"";
    let length_marker = "\"lengthText\":";
    let simple = "\"simpleText\":\"";
    let bytes = page.as_bytes();
    page.match_indices(marker)
        .filter_map(|(index, _)| {
            let start = index + marker.len();
            let id = page.get(start..start + 11)?;
            if !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                return None;
            }
            let tail = String::from_utf8_lossy(&bytes[start..(start + 4000).min(bytes.len())]);
            let length_at = tail.find(length_marker)?;
            let after = &tail[length_at..];
            let text_at = after.find(simple)? + simple.len();
            let clock = after[text_at..].split('"').next()?;
            Some(Candidate {
                id: id.to_string(),
                seconds: parse_clock(clock)?,
            })
        })
        .collect()
}

pub async fn search_id(client: &reqwest::Client, track: &Track) -> Option<String> {
    let term = format!("{} {}", track.artist, track.title);
    let response = client
        .get(SEARCH_URL)
        .query(&[("search_query", term.trim()), ("sp", "EgIQAQ==")])
        .header("User-Agent", "Mozilla/5.0")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Cookie", "CONSENT=YES+1")
        .send()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube search failed"))
        .ok()?;
    let status = response.status();
    let page = response
        .text()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube body failed"))
        .ok()?;
    let found = candidates(&page);
    if found.is_empty() {
        tracing::warn!(%status, length = page.len(), "youtube search had no video id");
        return None;
    }
    let wanted = track.duration_ms / 1000;
    let matched = if wanted > 0 {
        found
            .iter()
            .find(|candidate| candidate.seconds.abs_diff(wanted) <= DURATION_TOLERANCE)
    } else {
        found.iter().find(|candidate| candidate.seconds >= 90)
    };
    if matched.is_none() {
        tracing::warn!(wanted, "no youtube result matched the track length");
    }
    matched.map(|candidate| candidate.id.clone())
}

pub async fn stream_url(client: &reqwest::Client, id: &str) -> Option<String> {
    let body = serde_json::json!({
        "videoId": id,
        "context": {
            "client": {
                "clientName": "ANDROID",
                "clientVersion": "20.10.38",
                "androidSdkVersion": 30,
                "osName": "Android",
                "osVersion": "11",
                "hl": "en"
            }
        },
        "contentCheckOk": true,
        "racyCheckOk": true
    });
    let value: serde_json::Value = client
        .post(PLAYER_URL)
        .header("User-Agent", PLAYER_AGENT)
        .json(&body)
        .send()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube player request failed"))
        .ok()?
        .json()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube player body failed"))
        .ok()?;
    let streaming = value.pointer("/streamingData")?;
    let formats = ["formats", "adaptiveFormats"]
        .iter()
        .filter_map(|key| streaming.get(*key)?.as_array())
        .flatten();
    let best = formats
        .filter(|format| {
            format["mimeType"]
                .as_str()
                .is_some_and(|mime| mime.starts_with("video/mp4") && mime.contains("avc1"))
                && format["height"].as_u64().unwrap_or(0) <= MAX_HEIGHT
        })
        .filter_map(|format| {
            Some((
                format["height"].as_u64().unwrap_or(0),
                format["url"].as_str()?,
            ))
        })
        .max_by_key(|(height, _)| *height)
        .map(|(_, url)| url.to_string());
    if best.is_none() {
        let status = value.pointer("/playabilityStatus/status");
        tracing::warn!(?status, "youtube player returned no playable format");
    }
    best
}
