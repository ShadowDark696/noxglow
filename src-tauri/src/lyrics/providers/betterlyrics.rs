use crate::contract::{Lyrics, Track};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Payload {
    #[serde(default)]
    ttml: Option<String>,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let title = crate::lyrics::providers::clean_title(&track.title);
    let artist = crate::lyrics::providers::main_artist(&track.artist);
    let mut full = vec![("s", title.clone()), ("a", artist.clone())];
    if !track.album.is_empty() {
        full.push(("al", track.album.clone()));
    }
    if track.duration_ms > 0 {
        full.push(("d", crate::lyrics::providers::seconds(track).to_string()));
    }
    let attempts = [
        full,
        vec![("s", track.title.trim().to_string()), ("a", artist.clone())],
        vec![("s", title), ("a", artist)],
    ];
    for (index, params) in attempts.iter().enumerate() {
        if attempts[..index].contains(params) {
            continue;
        }
        if let Some(ttml) = request(client, params).await {
            return crate::lyrics::providers::timed::parse_ttml(&ttml, "betterlyrics");
        }
    }
    None
}

async fn request(client: &reqwest::Client, params: &[(&str, String)]) -> Option<String> {
    let payload: Payload = client
        .get("https://api.betterlyrics.org/getLyrics")
        .query(params)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    payload.ttml.filter(|value| !value.is_empty())
}
