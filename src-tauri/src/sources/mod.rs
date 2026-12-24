pub mod apple_video;
pub mod folders;
pub mod itunes_search;
pub mod library;
pub mod local;
mod local_output;
pub mod local_player;
pub mod play;
pub mod soundcloud;
pub mod spotify;
pub mod spotify_auth;
pub mod youtube_video;
pub mod ytmusic;

use crate::contract::{Album, SearchResult, SourceId, Track};
use crate::error::Result;
use crate::state::AppState;

pub(crate) fn effective_source(state: &AppState, source: SourceId) -> SourceId {
    if source != SourceId::Auto {
        return source;
    }
    match state.now_playing().track.map(|track| track.source) {
        Some(SourceId::SpotifyWeb | SourceId::Amazon) => SourceId::Auto,
        Some(SourceId::Auto) | None => SourceId::Ytmusic,
        Some(playing) => playing,
    }
}

pub async fn search(state: &AppState, query: &str, source: SourceId) -> Result<SearchResult> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(SearchResult::default());
    }
    let mut found = match effective_source(state, source) {
        SourceId::Apple | SourceId::Auto => itunes_search::search(&state.http, trimmed).await,
        SourceId::Spotify => spotify::search(state, trimmed).await,
        SourceId::Ytmusic => ytmusic::search(&state.http, trimmed).await,
        SourceId::Soundcloud => soundcloud::search(&state.http, trimmed).await,
        SourceId::Local => Ok(local::search(state, trimmed)),
        SourceId::SpotifyWeb | SourceId::Amazon => Err(crate::error::AppError::NotConfigured(
            "this source is driven by the browser extension".into(),
        )),
    }?;
    studio_first(&mut found.top, trimmed);
    Ok(found)
}

const LIVE_WORDS: [&str; 7] = [
    "en vivo",
    "live",
    "directo",
    "ao vivo",
    "en concierto",
    "concert",
    "unplugged",
];

fn is_live(text: &str) -> bool {
    let lower = text.to_lowercase();
    LIVE_WORDS.iter().any(|word| {
        lower.match_indices(word).any(|(at, _)| {
            let before = lower[..at].chars().next_back();
            let after = lower[at + word.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    })
}

fn studio_first(tracks: &mut [Track], query: &str) {
    if is_live(query) {
        return;
    }
    tracks.sort_by_key(|track| is_live(&track.title) || is_live(&track.album));
}

pub async fn artist_albums(state: &AppState, track: &Track) -> Vec<Album> {
    let result = match track.source {
        SourceId::Apple | SourceId::Auto => {
            itunes_search::artist_albums(&state.http, &track.artist).await
        }
        SourceId::Spotify => spotify::artist_albums(state, &track.artist).await,
        SourceId::Local => Ok(local::artist_albums(state, track)),
        _ => Ok(Vec::new()),
    };
    let albums = result.unwrap_or_else(|error| {
        tracing::debug!(%error, "artist albums unavailable");
        Vec::new()
    });
    if !albums.is_empty() || track.source == SourceId::Local {
        return albums;
    }
    itunes_search::artist_albums(&state.http, apple_video::primary_artist(&track.artist))
        .await
        .unwrap_or_default()
}

pub async fn up_next(state: &AppState, track: &Track) -> Vec<Track> {
    let result = match track.source {
        SourceId::Apple | SourceId::Auto => itunes_search::up_next(&state.http, track).await,
        SourceId::Spotify => spotify::up_next(state, track).await,
        SourceId::Local => Ok(local::up_next(state, track)),
        SourceId::Ytmusic => ytmusic_related(state, track).await,
        _ => Ok(Vec::new()),
    };
    let queue = result.unwrap_or_else(|error| {
        tracing::debug!(%error, "queue unavailable");
        Vec::new()
    });
    if !queue.is_empty() || track.source == SourceId::Local {
        return queue;
    }
    let lead = Track {
        artist: apple_video::primary_artist(&track.artist).to_string(),
        ..track.clone()
    };
    itunes_search::up_next(&state.http, &lead)
        .await
        .unwrap_or_default()
}

pub fn open_external(url: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]).arg(url);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| crate::error::AppError::Message(format!("cannot open {url}: {error}")))
}

fn bracket_text(title: &str) -> Option<&str> {
    let start = title.find(['(', '['])? + 1;
    let end = title[start..].find([')', ']'])? + start;
    let inner = title[start..end].trim();
    let inner = inner
        .strip_prefix("from ")
        .or_else(|| inner.strip_prefix("From "))
        .unwrap_or(inner);
    (inner.len() > 3).then_some(inner)
}

async fn ytmusic_related(state: &AppState, track: &Track) -> Result<Vec<Track>> {
    if let Some(video_id) = video_id_of(&track.id) {
        match ytmusic::radio(&state.http, video_id).await {
            Ok(radio) if !radio.is_empty() => return Ok(radio.into_iter().take(25).collect()),
            Ok(_) => {}
            Err(error) => tracing::debug!(%error, "youtube music radio unavailable"),
        }
    }
    let artist = apple_video::primary_artist(&track.artist);
    let bracket = bracket_text(&track.title);
    let found = ytmusic::search(&state.http, bracket.unwrap_or(artist)).await?;
    Ok(found
        .top
        .into_iter()
        .filter(|song| song.title != track.title)
        .filter(|song| bracket.is_some() || same_artist(artist, &song.artist))
        .take(12)
        .collect())
}

fn video_id_of(id: &str) -> Option<&str> {
    let bare = id
        .trim_start_matches("ytmusic:")
        .trim_start_matches("youtube:");
    let valid = bare.len() == 11
        && bare
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'));
    valid.then_some(bare)
}

pub(crate) fn same_artist(wanted: &str, found: &str) -> bool {
    let wanted = apple_video::primary_artist(wanted).to_lowercase();
    !wanted.is_empty() && found.to_lowercase().contains(&wanted)
}

#[cfg(test)]
mod studio_tests {
    use super::*;

    fn track(title: &str, album: &str) -> Track {
        Track {
            id: title.into(),
            source: SourceId::Ytmusic,
            title: title.into(),
            artist: "Silvestre Dangond".into(),
            album: album.into(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    #[test]
    fn live_versions_go_after_studio_ones() {
        let mut tracks = vec![
            track("Niegame Tres Veces (En Vivo)", "Mucho"),
            track("Niegame Tres Veces", "Mucho"),
            track("Otra", "Gira (Live)"),
        ];
        studio_first(&mut tracks, "niegame tres veces");
        assert_eq!(tracks[0].title, "Niegame Tres Veces");
    }

    #[test]
    fn asking_for_live_keeps_the_order() {
        let mut tracks = vec![
            track("Niegame Tres Veces (En Vivo)", ""),
            track("Niegame Tres Veces", ""),
        ];
        studio_first(&mut tracks, "niegame tres veces en vivo");
        assert_eq!(tracks[0].title, "Niegame Tres Veces (En Vivo)");
    }

    #[test]
    fn only_songs_by_the_same_artist_count_as_related() {
        assert!(same_artist("Stardust", "Stardust"));
        assert!(same_artist("Steve Lacy", "Steve Lacy & Fousheé"));
        assert!(!same_artist("Stardust", "ZAYN"));
        assert!(!same_artist("", "ZAYN"));
    }

    #[test]
    fn a_video_id_comes_out_of_the_track_id() {
        assert_eq!(video_id_of("ytmusic:Rgrt_8mXrK8"), Some("Rgrt_8mXrK8"));
        assert_eq!(video_id_of("youtube:Rgrt_8mXrK8"), Some("Rgrt_8mXrK8"));
        assert_eq!(video_id_of("itunes:12345"), None);
    }

    #[test]
    fn words_inside_other_words_do_not_count() {
        assert!(!is_live("Oliver"));
        assert!(!is_live("Delivery"));
        assert!(is_live("Song - Live at Wembley"));
    }
}
