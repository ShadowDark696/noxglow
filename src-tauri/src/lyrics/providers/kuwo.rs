use crate::contract::{Lyrics, Track};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SearchPayload {
    #[serde(default)]
    abslist: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    #[serde(default, rename = "MUSICRID")]
    music_id: String,
    #[serde(default, rename = "SONGNAME")]
    name: String,
    #[serde(default, rename = "DURATION")]
    duration: String,
}

#[derive(Debug, Deserialize)]
struct LyricPayload {
    #[serde(default)]
    data: Option<LyricData>,
}

#[derive(Debug, Deserialize)]
struct LyricData {
    #[serde(default)]
    lrclist: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    #[serde(default)]
    time: String,
    #[serde(default)]
    line_lyric: String,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let query = crate::lyrics::providers::query(track);
    let search: SearchPayload = client
        .get("https://search.kuwo.cn/r.s")
        .query(&[
            ("all", query.as_str()),
            ("ft", "music"),
            ("itemset", "web_2013"),
            ("client", "kt"),
            ("pn", "0"),
            ("rn", "5"),
            ("rformat", "json"),
            ("encoding", "utf8"),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let id = search
        .abslist
        .iter()
        .find(|entry| {
            let found_ms = entry.duration.trim().parse::<u64>().unwrap_or(0) * 1000;
            crate::lyrics::providers::same_song(&track.title, &entry.name)
                && crate::lyrics::providers::close_duration(track, found_ms)
        })?
        .music_id
        .trim_start_matches("MUSIC_")
        .to_string();
    if id.is_empty() {
        return None;
    }
    let payload: LyricPayload = client
        .get("https://m.kuwo.cn/newh5/singles/songinfoandlrc")
        .query(&[("musicId", id)])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let rows = payload.data?.lrclist;
    let mut text = String::new();
    for row in rows {
        let seconds: f64 = row.time.parse().ok()?;
        let minutes = (seconds / 60.0).floor() as u64;
        let remaining = seconds - minutes as f64 * 60.0;
        text.push_str(&format!(
            "[{minutes:02}:{remaining:05.2}]{}\n",
            row.line_lyric
        ));
    }
    crate::lyrics::providers::from_lrc(&text, "kuwo")
}
