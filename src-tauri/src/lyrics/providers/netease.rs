use crate::contract::{Lyrics, Track};
use serde::Deserialize;

const HEADERS_REFERER: &str = "https://music.163.com/";

#[derive(Debug, Deserialize)]
struct SearchPayload {
    #[serde(default)]
    result: Option<SearchResult>,
}

#[derive(Debug, Deserialize)]
struct SearchResult {
    #[serde(default)]
    songs: Vec<Song>,
}

#[derive(Debug, Deserialize)]
struct Song {
    #[serde(default)]
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    duration: u64,
}

#[derive(Debug, Deserialize)]
struct LyricPayload {
    #[serde(default)]
    lrc: Option<Lrc>,
    #[serde(default)]
    yrc: Option<Lrc>,
}

#[derive(Debug, Deserialize)]
struct Lrc {
    #[serde(default)]
    lyric: Option<String>,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let query = crate::lyrics::providers::query(track);
    let search: SearchPayload = client
        .get("https://music.163.com/api/search/get")
        .header("Referer", HEADERS_REFERER)
        .query(&[
            ("s", query.as_str()),
            ("type", "1"),
            ("limit", "5"),
            ("offset", "0"),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let song = search.result?.songs.into_iter().find(|song| {
        crate::lyrics::providers::same_song(&track.title, &song.name)
            && crate::lyrics::providers::close_duration(track, song.duration)
    })?;
    let payload: LyricPayload = client
        .get("https://music.163.com/api/song/lyric/v1")
        .header("Referer", HEADERS_REFERER)
        .query(&[
            ("id", song.id.to_string()),
            ("os", "pc".into()),
            ("lv", "-1".into()),
            ("kv", "-1".into()),
            ("tv", "-1".into()),
            ("yv", "-1".into()),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    if let Some(words) = payload
        .yrc
        .and_then(|yrc| yrc.lyric)
        .and_then(|text| crate::lyrics::providers::timed::parse_line_word(&text, "netease", false))
    {
        return Some(words);
    }
    let lyric = payload.lrc?.lyric?;
    crate::lyrics::providers::from_lrc(&lyric, "netease")
}
