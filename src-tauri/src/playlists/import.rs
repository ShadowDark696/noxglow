use crate::art::cache;
use crate::contract::{Playlist, SourceId, Track};
use crate::error::{AppError, Result};
use crate::sources::spotify;
use crate::state::AppState;
use lofty::prelude::*;
use std::path::{Path, PathBuf};

pub async fn import(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("empty import url".into()));
    }
    if trimmed.starts_with("http") && trimmed.contains("spotify.com") {
        return import_spotify(state, trimmed).await;
    }
    if trimmed.starts_with("http")
        && (trimmed.contains("youtube.com") || trimmed.contains("youtu.be"))
    {
        return import_youtube(state, trimmed).await;
    }
    let path = PathBuf::from(trimmed);
    if path.is_file() {
        return import_file(state, &path);
    }
    Err(AppError::InvalidInput("unsupported playlist source".into()))
}

async fn import_spotify(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let id = url
        .split("/playlist/")
        .nth(1)
        .and_then(|rest| rest.split('?').next())
        .ok_or_else(|| AppError::InvalidInput("missing spotify playlist id".into()))?;
    let tracks = spotify::playlist_tracks(state, id).await?;
    if tracks.is_empty() {
        return Err(AppError::Message(
            "spotify playlist is empty or private".into(),
        ));
    }
    let playlist = Playlist {
        id: format!("import:spotify:{id}"),
        name: format!("Spotify playlist {id}"),
        cover_url: tracks.first().and_then(|track| track.artwork_url.clone()),
        tracks,
        read_only: false,
    };
    crate::playlists::save(state, &playlist)
}

async fn import_youtube(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let list = url
        .split("list=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
        .ok_or_else(|| AppError::InvalidInput("missing youtube playlist id".into()))?;
    let items = crate::sources::ytmusic::playlist(&state.http, list).await?;
    if items.is_empty() {
        return Err(AppError::Message(
            "youtube playlist could not be read".into(),
        ));
    }
    let playlist = Playlist {
        id: format!("import:youtube:{list}"),
        name: format!("YouTube playlist {list}"),
        cover_url: items.first().and_then(|track| track.artwork_url.clone()),
        tracks: items,
        read_only: false,
    };
    crate::playlists::save(state, &playlist)
}

fn import_file(state: &AppState, path: &Path) -> Result<Vec<Playlist>> {
    let playlist = file_playlist(path)?;
    crate::playlists::save(state, &playlist)
}

pub fn file_playlist(path: &Path) -> Result<Playlist> {
    let raw = std::fs::read_to_string(path)?;
    if path.extension().and_then(|value| value.to_str()) == Some("json") {
        return Ok(serde_json::from_str(&raw)?);
    }
    let tracks = parse_m3u(&raw, path.parent().unwrap_or_else(|| Path::new(".")));
    if tracks.is_empty() {
        return Err(AppError::Message("playlist has no readable entries".into()));
    }
    Ok(Playlist {
        id: format!("import:m3u:{}", cache::cache_key(&path.to_string_lossy())),
        name: path
            .file_stem()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|| "Imported playlist".into()),
        cover_url: None,
        tracks,
        read_only: false,
    })
}

fn parse_m3u(raw: &str, base: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    for line in raw.lines() {
        let value = line.trim();
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        if let Some(track) = entry_track(value, base) {
            tracks.push(track);
        }
    }
    tracks
}

fn remote_id(value: &str, source: SourceId) -> Option<String> {
    let path = value
        .split(['?', '#'])
        .next()
        .unwrap_or(value)
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(value);
    let path = path
        .split_once('/')
        .map(|(_, rest)| rest)
        .unwrap_or_default()
        .trim_end_matches('/');
    if path.is_empty() {
        return None;
    }
    match source {
        SourceId::Ytmusic => {
            let from_query = value
                .split_once("v=")
                .and_then(|(_, rest)| rest.split(['&', '#']).next())
                .filter(|id| !id.is_empty());
            Some(from_query.unwrap_or(path).to_string())
        }
        SourceId::Soundcloud => Some(path.to_string()),
        _ => Some(path.rsplit('/').next().unwrap_or(path).to_string()),
    }
}

fn host_of(value: &str) -> String {
    value
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or_default()
        .split('/')
        .next()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn source_of(value: &str) -> Option<SourceId> {
    let host = host_of(value);
    let host = host.strip_prefix("www.").unwrap_or(&host);
    match host {
        "open.spotify.com" | "play.spotify.com" => Some(SourceId::Spotify),
        "soundcloud.com" | "m.soundcloud.com" => Some(SourceId::Soundcloud),
        "youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtu.be" => {
            Some(SourceId::Ytmusic)
        }
        _ => None,
    }
}

fn entry_track(value: &str, base: &Path) -> Option<Track> {
    if value.starts_with("http") {
        let source = source_of(value)?;
        let id = remote_id(value, source).unwrap_or_else(|| value.to_string());
        return Some(Track {
            id: format!("{}:{}", source.as_str(), id),
            source,
            title: value.to_string(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        });
    }
    let path = if Path::new(value).is_absolute() {
        PathBuf::from(value)
    } else {
        base.join(value)
    };
    let tagged = lofty::read_from_path(&path).ok();
    let tag = tagged.as_ref().and_then(|file| file.primary_tag());
    let title = tag
        .and_then(|value| value.title())
        .map(|value| value.to_string())
        .unwrap_or_else(|| {
            path.file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default()
        });
    let artist = tag
        .and_then(|value| value.artist())
        .map(|value| value.to_string())
        .unwrap_or_default();
    Some(Track {
        id: format!("local:{}", cache::cache_key(&path.to_string_lossy())),
        source: SourceId::Local,
        title,
        artist,
        album: String::new(),
        artwork_url: None,
        duration_ms: 0,
        explicit: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str, content: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("noxglow-{}-{name}", uuid::Uuid::new_v4().simple()));
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn parses_m3u_urls_and_local_files() {
        let raw = "#EXTM3U\nhttps://open.spotify.com/track/abc123\nsong.mp3\n";
        let tracks = parse_m3u(raw, Path::new("music"));
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].source, SourceId::Spotify);
        assert_eq!(tracks[0].id, "spotify:abc123");
        assert_eq!(tracks[1].source, SourceId::Local);
        assert_eq!(tracks[1].title, "song");
    }

    #[test]
    fn builds_playlist_from_m3u_file() {
        let path = temp_file("list.m3u", "#EXTM3U\nhttps://soundcloud.com/artist/track\n");
        let playlist = file_playlist(&path).unwrap();
        assert!(playlist.id.starts_with("import:m3u:"));
        assert!(!playlist.name.is_empty());
        assert_eq!(playlist.tracks.len(), 1);
        assert_eq!(playlist.tracks[0].source, SourceId::Soundcloud);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn builds_playlist_from_json_file() {
        let playlist = Playlist {
            id: "import:json".into(),
            name: "From json".into(),
            cover_url: None,
            tracks: Vec::new(),
            read_only: false,
        };
        let path = temp_file("list.json", &serde_json::to_string(&playlist).unwrap());
        let imported = file_playlist(&path).unwrap();
        assert_eq!(imported.id, "import:json");
        assert_eq!(imported.name, "From json");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_youtube_watch_url_keeps_its_video_id() {
        let value = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
        let track = entry_track(value, Path::new("music")).expect("track");
        assert_eq!(track.source, SourceId::Ytmusic);
        assert_eq!(track.id, "ytmusic:dQw4w9WgXcQ");
    }

    #[test]
    fn a_youtube_url_with_a_playlist_keeps_the_video_id() {
        let value = "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PL123&index=2";
        let track = entry_track(value, Path::new("music")).expect("track");
        assert_eq!(track.id, "ytmusic:dQw4w9WgXcQ");
    }

    #[test]
    fn a_short_youtube_link_keeps_its_id() {
        let track = entry_track("https://youtu.be/dQw4w9WgXcQ", Path::new("music")).expect("track");
        assert_eq!(track.id, "ytmusic:dQw4w9WgXcQ");
    }

    #[test]
    fn a_soundcloud_url_keeps_the_artist_in_the_id() {
        let track = entry_track(
            "https://soundcloud.com/night-driver/afterglow",
            Path::new("music"),
        )
        .expect("track");
        assert_eq!(track.source, SourceId::Soundcloud);
        assert_eq!(track.id, "soundcloud:night-driver/afterglow");
    }

    #[test]
    fn a_spotify_url_keeps_only_the_track_id() {
        let track = entry_track(
            "https://open.spotify.com/track/abc123?si=xyz",
            Path::new("music"),
        )
        .expect("track");
        assert_eq!(track.id, "spotify:abc123");
    }

    #[test]
    fn an_exported_soundcloud_url_survives_a_round_trip() {
        let id = "night-driver/afterglow";
        let url = format!("https://soundcloud.com/{id}");
        let track = entry_track(&url, Path::new("music")).expect("track");
        assert_eq!(track.id, format!("soundcloud:{id}"));
    }

    #[test]
    fn links_from_other_hosts_are_skipped() {
        assert!(entry_track("https://example.com/track/1", Path::new("music")).is_none());
        assert!(entry_track("http://evil.test/soundcloud.com/x", Path::new("music")).is_none());
        assert!(entry_track(
            "https://youtube.com.evil.test/watch?v=abc",
            Path::new("music")
        )
        .is_none());
    }

    #[test]
    fn known_hosts_are_recognised_with_their_subdomains() {
        assert_eq!(
            source_of("https://music.youtube.com/watch?v=a"),
            Some(SourceId::Ytmusic)
        );
        assert_eq!(
            source_of("https://youtube.com/watch?v=a"),
            Some(SourceId::Ytmusic)
        );
        assert_eq!(
            source_of("https://m.soundcloud.com/a/b"),
            Some(SourceId::Soundcloud)
        );
        assert_eq!(
            source_of("https://open.spotify.com/track/a"),
            Some(SourceId::Spotify)
        );
        assert_eq!(source_of("https://soundcloud.example.com/a"), None);
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let raw = "#EXTM3U\n\n#EXTINF:10,Artist - Title\nhttps://youtu.be/abc\n   \n";
        let tracks = parse_m3u(raw, Path::new("music"));
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, "ytmusic:abc");
    }

    #[test]
    fn an_entry_without_a_host_path_has_no_id() {
        assert_eq!(remote_id("https://youtu.be/", SourceId::Ytmusic), None);
        assert_eq!(
            remote_id("https://soundcloud.com/", SourceId::Soundcloud),
            None
        );
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let path = std::env::temp_dir().join(format!(
            "noxglow-missing-{}.m3u",
            uuid::Uuid::new_v4().simple()
        ));
        assert!(file_playlist(&path).is_err());
    }

    #[test]
    fn rejects_empty_m3u_file() {
        let path = temp_file("empty.m3u", "#EXTM3U\n");
        assert!(file_playlist(&path).is_err());
        let _ = std::fs::remove_file(path);
    }
}
