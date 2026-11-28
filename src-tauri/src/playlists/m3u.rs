use crate::contract::{Playlist, SourceId, Track};
use crate::error::{AppError, Result};
use crate::state::AppState;
use std::path::{Component, Path, PathBuf};

pub fn import(state: &AppState, path: &str) -> Result<Vec<Playlist>> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("empty playlist path".into()));
    }
    let file = PathBuf::from(trimmed);
    if !file.is_file() {
        return Err(AppError::InvalidInput(format!("not a file: {trimmed}")));
    }
    let playlist = crate::playlists::import::file_playlist(&file)?;
    crate::playlists::save(state, &playlist)
}

fn remote_url(track: &Track) -> Option<String> {
    let id = track
        .id
        .split_once(':')
        .map(|(_, rest)| rest)
        .unwrap_or(&track.id);
    match track.source {
        SourceId::Spotify => Some(format!("https://open.spotify.com/track/{id}")),
        SourceId::Soundcloud => Some(format!("https://soundcloud.com/{id}")),
        SourceId::Ytmusic => Some(format!("https://music.youtube.com/watch?v={id}")),
        _ => None,
    }
}

fn relative_path(base: &Path, target: &Path) -> Option<PathBuf> {
    let base = base.canonicalize().ok()?;
    let target = target.canonicalize().ok()?;
    let mut base_parts = base.components().peekable();
    let mut target_parts = target.components().peekable();
    while let (Some(left), Some(right)) = (base_parts.peek(), target_parts.peek()) {
        if left != right {
            break;
        }
        base_parts.next();
        target_parts.next();
    }
    if matches!(base_parts.peek(), Some(Component::Prefix(_))) {
        return None;
    }
    let mut relative = PathBuf::new();
    for component in base_parts {
        if matches!(component, Component::Normal(_)) {
            relative.push("..");
        }
    }
    for component in target_parts {
        relative.push(component.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        return None;
    }
    Some(relative)
}

fn entry<F: Fn(&str) -> Option<PathBuf>>(
    track: &Track,
    base: &Path,
    relative: bool,
    resolve: &F,
) -> String {
    if let Some(url) = remote_url(track) {
        return url;
    }
    let Some(path) = resolve(&track.id) else {
        return track.id.clone();
    };
    if relative {
        if let Some(short) = relative_path(base, &path) {
            return short.to_string_lossy().replace('\\', "/");
        }
    }
    path.to_string_lossy().replace('\\', "/")
}

pub fn export<F: Fn(&str) -> Option<PathBuf>>(
    playlist: &Playlist,
    destination: &Path,
    relative: bool,
    resolve: F,
) -> Result<usize> {
    if let Some(parent) = destination.parent() {
        if !parent.exists() {
            return Err(AppError::InvalidInput(format!(
                "destination folder does not exist: {}",
                parent.display()
            )));
        }
    }
    let base = destination.parent().unwrap_or_else(|| Path::new("."));
    let mut output = String::from("#EXTM3U\n");
    let mut written = 0;
    for track in &playlist.tracks {
        let seconds = track.duration_ms / 1_000;
        let label = if track.artist.is_empty() {
            track.title.clone()
        } else {
            format!("{} - {}", track.artist, track.title)
        };
        output.push_str(&format!("#EXTINF:{seconds},{label}\n"));
        output.push_str(&entry(track, base, relative, &resolve));
        output.push('\n');
        written += 1;
    }
    std::fs::write(destination, output)?;
    tracing::info!(written, path = %destination.display(), "playlist exported");
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn track(id: &str, source: SourceId, title: &str) -> Track {
        Track {
            id: id.into(),
            source,
            title: title.into(),
            artist: "Artista".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 185_000,
            explicit: false,
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "noxglow-m3u-{name}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(path.join("Música con espacios")).expect("dir");
        path
    }

    #[test]
    fn relative_path_walks_up_when_needed() {
        let root = temp_dir("relative");
        let music = root.join("Música con espacios");
        let file = music.join("canción ñandú.mp3");
        std::fs::write(&file, b"x").expect("file");
        let base = root.join("listas");
        std::fs::create_dir_all(&base).expect("base");
        let relative = relative_path(&base, &file).expect("relative");
        assert_eq!(
            relative.to_string_lossy().replace('\\', "/"),
            "../Música con espacios/canción ñandú.mp3"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn remote_tracks_become_urls() {
        let spotify = track("spotify:abc", SourceId::Spotify, "Tema");
        assert_eq!(
            remote_url(&spotify).as_deref(),
            Some("https://open.spotify.com/track/abc")
        );
        let local = track("local:hash", SourceId::Local, "Tema");
        assert_eq!(remote_url(&local), None);
    }

    #[test]
    fn export_writes_extinf_lines() {
        let root = temp_dir("export");
        let destination = root.join("lista.m3u8");
        let playlist = Playlist {
            id: "p1".into(),
            name: "Lista".into(),
            cover_url: None,
            tracks: vec![track("spotify:abc", SourceId::Spotify, "Tema ñ")],
            read_only: false,
        };
        let written = export(&playlist, &destination, true, |_| None).expect("export");
        assert_eq!(written, 1);
        let raw = std::fs::read_to_string(&destination).expect("read");
        assert!(raw.starts_with("#EXTM3U\n"));
        assert!(raw.contains("#EXTINF:185,Artista - Tema ñ"));
        assert!(raw.contains("https://open.spotify.com/track/abc"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn local_track_gets_relative_path() {
        let root = temp_dir("local");
        let file = root.join("Música con espacios/canción ñandú.mp3");
        std::fs::write(&file, b"x").expect("file");
        let destination = root.join("lista.m3u");
        let playlist = Playlist {
            id: "p1".into(),
            name: "Lista".into(),
            cover_url: None,
            tracks: vec![track("local:hash", SourceId::Local, "Tema")],
            read_only: false,
        };
        let path = file.clone();
        export(&playlist, &destination, true, move |_| Some(path.clone())).expect("export");
        let raw = std::fs::read_to_string(&destination).expect("read");
        assert!(raw.contains("Música con espacios/canción ñandú.mp3"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_destination_folder_is_rejected() {
        let playlist = Playlist {
            id: "p1".into(),
            name: "Lista".into(),
            cover_url: None,
            tracks: Vec::new(),
            read_only: false,
        };
        let destination = PathBuf::from("C:/noxglow-missing-folder/lista.m3u");
        assert!(export(&playlist, &destination, true, |_| None).is_err());
    }
}
