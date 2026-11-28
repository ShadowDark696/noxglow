use crate::contract::Track;

const SEARCH_URL: &str = "https://www.youtube.com/results";
const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const MAX_HEIGHT: u64 = 1080;
const DURATION_TOLERANCE: u64 = 6;
const PLAYER_AGENT: &str = "com.google.android.youtube/20.10.38 (Linux; U; Android 11) gzip";

struct Candidate {
    id: String,
    seconds: u64,
    is_official: bool,
    text: String,
}

fn is_art_track(text: &str) -> bool {
    text.contains("provided to youtube by") || text.contains(" - topic")
}

fn is_still_audio(text: &str) -> bool {
    const MARKERS: [&str; 6] = [
        "official audio",
        "audio oficial",
        "(audio)",
        "[audio]",
        "visualizer",
        "visualiser",
    ];
    MARKERS.iter().any(|marker| text.contains(marker))
}

fn looks_like_music_video(text: &str) -> bool {
    const MARKERS: [&str; 8] = [
        "official video",
        "official music video",
        "music video",
        "video oficial",
        "videoclip",
        "(video)",
        "[video]",
        " mv",
    ];
    MARKERS.iter().any(|marker| text.contains(marker))
}

fn is_official(block: &str) -> bool {
    let lower = block.to_lowercase();
    ["records", "vevo", "official", "music group"]
        .iter()
        .any(|word| lower.contains(word))
}

fn parse_clock(text: &str) -> Option<u64> {
    text.split(':').try_fold(0u64, |total, part| {
        Some(total * 60 + part.parse::<u64>().ok()?)
    })
}

fn is_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn text_after<'a>(haystack: &'a str, marker: &str) -> Option<&'a str> {
    let at = haystack.find(marker)? + marker.len();
    haystack.get(at..)?.split('"').next()
}

fn window(page: &str, start: usize, size: usize) -> &str {
    let mut end = (start + size).min(page.len());
    while !page.is_char_boundary(end) {
        end -= 1;
    }
    &page[start..end]
}

fn is_lyric_video(block: &str) -> bool {
    let lower = block.to_lowercase();
    [
        "lyric",
        "letra",
        "subtitulad",
        "traduc",
        "tradu\\u00e7",
        "tradução",
        "legendad",
        "sub espa",
        "español",
        "espa\\u00f1ol",
        "karaoke",
        "和訳",
        "번역",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn renderer_candidates(page: &str) -> Vec<Candidate> {
    let marker = "\"videoRenderer\":{\"videoId\":\"";
    let starts: Vec<usize> = page
        .match_indices(marker)
        .map(|(index, _)| index + marker.len())
        .collect();
    starts
        .iter()
        .enumerate()
        .filter_map(|(position, &start)| {
            let id = page.get(start..start + 11)?;
            if !is_video_id(id) {
                return None;
            }
            let limit = starts.get(position + 1).map_or(30_000, |next| next - start);
            let tail = window(page, start, limit.min(30_000));
            if is_lyric_video(window(tail, 0, 1500)) {
                return None;
            }
            let after = &tail[tail.find("\"lengthText\":")?..];
            Some(Candidate {
                id: id.to_string(),
                seconds: parse_clock(text_after(after, "\"simpleText\":\"")?)?,
                is_official: is_official(window(tail, 0, 1500)),
                text: window(tail, 0, 1500).to_lowercase(),
            })
        })
        .collect()
}

fn lockup_candidates(page: &str) -> Vec<Candidate> {
    let starts: Vec<usize> = page
        .match_indices("\"lockupViewModel\":{")
        .map(|(index, _)| index)
        .collect();
    starts
        .iter()
        .enumerate()
        .filter_map(|(position, &start)| {
            let limit = starts.get(position + 1).map_or(30_000, |next| next - start);
            let block = window(page, start, limit.min(30_000));
            let id = text_after(block, "\"contentId\":\"")?;
            if !is_video_id(id) {
                return None;
            }
            if is_lyric_video(block) {
                return None;
            }
            let badge = &block[block.find("\"thumbnailBadgeViewModel\":")?..];
            Some(Candidate {
                id: id.to_string(),
                seconds: parse_clock(text_after(badge, "\"text\":\"")?)?,
                is_official: is_official(block),
                text: block.to_lowercase(),
            })
        })
        .collect()
}

fn candidates(page: &str) -> Vec<Candidate> {
    let found = renderer_candidates(page);
    if found.is_empty() {
        lockup_candidates(page)
    } else {
        found
    }
}

fn is_artist_channel(author: &str, artist: &str) -> bool {
    let squash = |text: &str| text.to_lowercase().replace(' ', "");
    let artist = squash(artist);
    let owner = squash(author);
    !artist.is_empty() && owner.strip_suffix("vevo").unwrap_or(&owner) == artist
}

async fn is_official_channel(client: &reqwest::Client, id: &str, artist: &str) -> bool {
    let Ok(response) = client
        .get("https://www.youtube.com/oembed")
        .query(&[
            ("url", format!("https://www.youtube.com/watch?v={id}")),
            ("format", "json".to_string()),
        ])
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await
    else {
        return false;
    };
    let Ok(body) = response.json::<serde_json::Value>().await else {
        return false;
    };
    let author = body
        .get("author_name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if is_lyric_video(author) {
        return false;
    }
    is_artist_channel(author, artist) || is_official(author) || author.ends_with(" - Topic")
}

fn credit(text: &str) -> String {
    let title = text_after(text, "\"title\":{\"runs\":[{\"text\":\"").unwrap_or_default();
    let owner = text_after(text, "\"ownertext\":{\"runs\":[{\"text\":\"").unwrap_or_default();
    if title.is_empty() && owner.is_empty() {
        return text.to_string();
    }
    format!("{title} {owner}")
}

async fn search_page(client: &reqwest::Client, term: &str) -> Option<String> {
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
    if !status.is_success() {
        tracing::warn!(%status, "youtube search status");
    }
    Some(page)
}

pub async fn search_id(client: &reqwest::Client, track: &Track) -> Option<String> {
    let term = format!("{} {}", track.artist, track.title);
    let page = search_page(client, &term).await?;
    let artist = crate::sources::apple_video::primary_artist(&track.artist)
        .trim()
        .to_lowercase();
    let mut found = candidates(&page);
    if !artist.is_empty() {
        found.retain(|candidate| credit(&candidate.text).contains(&artist));
    }
    let song = track
        .title
        .split(['(', '['])
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    found.sort_by_key(|candidate| (!candidate.text.contains(&song), !candidate.is_official));
    if found.is_empty() {
        tracing::warn!(length = page.len(), "youtube search had no video id");
        return None;
    }
    let wanted = track.duration_ms / 1000;
    let fits: Vec<&Candidate> = found
        .iter()
        .filter(|candidate| {
            let slack = if candidate.text.contains(&song) {
                u64::MAX
            } else {
                DURATION_TOLERANCE
            };
            if wanted > 0 {
                candidate.seconds.abs_diff(wanted) <= slack
            } else {
                candidate.seconds >= 90
            }
        })
        .collect();
    let named: Vec<&Candidate> = fits
        .iter()
        .copied()
        .filter(|candidate| candidate.text.contains(&song))
        .collect();
    let fits = if named.is_empty() { fits } else { named };
    let fits: Vec<&Candidate> = fits
        .into_iter()
        .filter(|candidate| !is_art_track(&candidate.text))
        .collect();
    let moving: Vec<&Candidate> = fits
        .iter()
        .copied()
        .filter(|candidate| !is_still_audio(&candidate.text))
        .collect();
    let mut fits = if moving.is_empty() { fits } else { moving };
    fits.sort_by_key(|candidate| !looks_like_music_video(&candidate.text));
    let mut matched = fits
        .iter()
        .copied()
        .find(|candidate| candidate.is_official || looks_like_music_video(&candidate.text));
    for candidate in fits.iter().take(5) {
        if is_official_channel(client, &candidate.id, &artist).await {
            matched = Some(candidate);
            break;
        }
    }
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
    let formats = streaming
        .get("formats")
        .and_then(|list| list.as_array())
        .into_iter()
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

pub async fn artist_clips(client: &reqwest::Client, track: &Track) -> Vec<String> {
    let name = crate::sources::apple_video::primary_artist(&track.artist);
    let artist = name.trim().to_lowercase();
    if artist.is_empty() {
        return Vec::new();
    }
    let Some(page) = search_page(client, &format!("{name} official music video")).await else {
        return Vec::new();
    };
    let mut ids: Vec<String> = Vec::new();
    for candidate in candidates(&page) {
        let fits = credit(&candidate.text).contains(&artist)
            && candidate.seconds >= 90
            && !is_art_track(&candidate.text)
            && !is_still_audio(&candidate.text);
        if fits && !ids.contains(&candidate.id) {
            ids.push(candidate.id);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn still_audio_uploads_are_spotted() {
        assert!(is_still_audio(
            "sabrina carpenter - espresso (official audio)"
        ));
        assert!(is_still_audio("espresso (official visualizer)"));
        assert!(!is_still_audio(
            "sabrina carpenter - espresso (official video)"
        ));
    }

    #[test]
    fn translator_channels_are_not_official() {
        assert!(is_lyric_video("BrunoTraductor Official"));
        assert!(is_lyric_video("Thinking Out Loud (Traducida al español)"));
        assert!(!is_lyric_video(
            "Ed Sheeran - Thinking Out Loud (Official Music Video)"
        ));
    }

    #[test]
    fn artist_channel_counts_as_official() {
        assert!(is_artist_channel("Ed Sheeran", "ed sheeran"));
        assert!(is_artist_channel("EdSheeranVEVO", "ed sheeran"));
        assert!(!is_artist_channel("Ed Sheeran Fans", "ed sheeran"));
        assert!(!is_artist_channel("Anyone", ""));
    }
}
