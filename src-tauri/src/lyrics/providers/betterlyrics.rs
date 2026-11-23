use crate::contract::{Lyrics, Track};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Payload {
    #[serde(default)]
    ttml: Option<String>,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let mut params = vec![
        ("s", crate::lyrics::providers::clean_title(&track.title)),
        ("a", crate::lyrics::providers::main_artist(&track.artist)),
    ];
    if !track.album.is_empty() {
        params.push(("al", track.album.clone()));
    }
    if track.duration_ms > 0 {
        params.push(("d", crate::lyrics::providers::seconds(track).to_string()));
    }
    let payload: Payload = client
        .get("https://api.betterlyrics.org/getLyrics")
        .query(&params)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    crate::lyrics::providers::timed::parse_ttml(&payload.ttml?, "betterlyrics")
}
