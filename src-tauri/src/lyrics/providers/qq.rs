use crate::contract::{Lyrics, Track};
use serde_json::Value;

const REFERER: &str = "https://y.qq.com/";

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let query = crate::lyrics::providers::query(track);
    let search: Value = client
        .get("https://c.y.qq.com/soso/fcgi-bin/client_search_cp")
        .header("Referer", REFERER)
        .query(&[
            ("w", query.as_str()),
            ("format", "json"),
            ("n", "5"),
            ("p", "1"),
            ("cr", "1"),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let song_mid = search
        .get("data")?
        .get("song")?
        .get("list")?
        .as_array()?
        .first()?
        .get("songmid")?
        .as_str()?;
    let payload: Value = client
        .get("https://c.y.qq.com/lyric/fcgi-bin/fcg_query_lyric_new.fcg")
        .header("Referer", REFERER)
        .query(&[
            ("songmid", song_mid),
            ("format", "json"),
            ("nobase64", "1"),
            ("g_tk", "5381"),
        ])
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let lyric = payload.get("lyric")?.as_str()?;
    crate::lyrics::providers::from_lrc(lyric, "qq")
}
