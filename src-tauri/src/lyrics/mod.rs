pub mod cache;
mod limits;
mod lrc;
pub mod lrclib;
pub mod providers;
pub mod sync;
mod text;
pub mod translate;
pub mod words;

use crate::contract::{Lyrics, SourceId, Track};
use crate::events::{self, Event};
use crate::sources::local;
use crate::state::AppState;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::AppHandle;

const SIDECAR_FOLDER: &str = "lyrics";

pub(crate) fn sidecar_candidates(audio: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let Some(stem) = audio.file_stem() else {
        return candidates;
    };
    candidates.push(audio.with_extension("lrc"));
    if let Some(parent) = audio.parent() {
        candidates.push(parent.join(SIDECAR_FOLDER).join(stem).with_extension("lrc"));
    }
    candidates
}

fn modified_ms(path: &Path) -> i64 {
    std::fs::metadata(path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

fn sidecar(state: &AppState, track: &Track) -> Option<(String, i64)> {
    if track.source != SourceId::Local {
        return None;
    }
    let audio = local::path_for(state, &track.id)?;
    for candidate in sidecar_candidates(&audio) {
        if std::fs::metadata(&candidate).is_ok_and(|file| file.len() > limits::MAX_FILE_BYTES) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&candidate) else {
            continue;
        };
        let text = text::decode(&bytes);
        if text.trim().is_empty() {
            continue;
        }
        return Some((text, modified_ms(&candidate)));
    }
    None
}

fn sidecar_lyrics(state: &AppState, track: &Track, key: &str) -> Option<Lyrics> {
    let (text, stamp) = sidecar(state, track)?;
    if let Some(cached) = cache::get(state, key) {
        if cache::file_stamp(state, key) == Some(stamp) {
            return Some(cached);
        }
    }
    let mut parsed = lrc::parse_named(&text, "file");
    limits::keep_sane(&mut parsed);
    if let Err(error) = cache::put(state, key, &parsed) {
        tracing::warn!(%error, "lyrics cache write failed");
    }
    if let Err(error) = cache::set_file_stamp(state, key, stamp) {
        tracing::warn!(%error, "lyrics file stamp write failed");
    }
    Some(parsed)
}

pub async fn publish(app: &AppHandle, state: &AppState, track: &Track, generation: u64) {
    let settings = state.settings();
    if !settings.lyrics.enabled {
        if state.is_current(generation) {
            events::emit(app, Event::Lyrics(None));
        }
        return;
    }
    let key = cache::key_for(&track.artist, &track.title, track.duration_ms);
    let mut lyrics = sidecar_lyrics(state, track, &key);
    if lyrics.is_none() {
        lyrics = cache::get(state, &key);
        if lyrics.as_ref().is_some_and(|value| value.source == "file") {
            lyrics = None;
        }
    }
    if lyrics.is_none() {
        lyrics = providers::fetch(state, &providers::as_song(track)).await;
        if let Some(value) = lyrics.as_ref() {
            if let Err(error) = cache::put(state, &key, value) {
                tracing::warn!(%error, "lyrics cache write failed");
            }
        }
    }
    let Some(mut value) = lyrics else {
        if state.is_current(generation) {
            events::emit(app, Event::Lyrics(None));
        }
        return;
    };
    limits::keep_sane(&mut value);
    if let Some(target) = settings.lyrics.translate.as_deref() {
        if translate::configured(&settings) && translate::valid_target(target) {
            value.lines =
                translate::translate_cached(app, &state.http, &settings, &value.lines, target)
                    .await;
        }
    }
    if state.is_current(generation) {
        deliver(app, state, track, value);
    }
}

pub fn prepared(state: &AppState, track: &Track, mut lyrics: Lyrics) -> Lyrics {
    limits::keep_sane(&mut lyrics);
    let offset = cache::get_offset(
        state,
        &cache::key_for(&track.artist, &track.title, track.duration_ms),
    );
    if offset != 0 {
        cache::apply_offset(&mut lyrics, offset);
    }
    lyrics
}

pub fn deliver(app: &AppHandle, state: &AppState, track: &Track, lyrics: Lyrics) -> Lyrics {
    let lyrics = prepared(state, track, lyrics);
    events::emit(app, Event::Lyrics(Some(lyrics.clone())));
    lyrics
}

pub async fn search(state: &AppState, query: &str) -> Vec<Lyrics> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let track = state.now_playing().track;
    let (mut found, others) = tokio::join!(lrclib::search(&state.http, trimmed), async {
        match &track {
            Some(track) => providers::every(&state.http, &providers::as_song(track)).await,
            None => Vec::new(),
        }
    });
    found.splice(0..0, others);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidecar_candidates_sit_next_to_the_song() {
        let candidates = sidecar_candidates(Path::new("C:/music/Album/Song.flac"));
        assert_eq!(candidates[0], PathBuf::from("C:/music/Album/Song.lrc"));
        assert_eq!(
            candidates[1],
            PathBuf::from("C:/music/Album/lyrics/Song.lrc")
        );
    }

    #[test]
    fn a_path_without_a_stem_has_no_candidates() {
        assert!(sidecar_candidates(Path::new("/")).is_empty());
        assert!(sidecar_candidates(Path::new("")).is_empty());
    }

    #[test]
    fn a_sidecar_file_is_read_and_timed() {
        let dir = std::env::temp_dir().join(format!(
            "noxglow-lrc-{}-{}",
            std::process::id(),
            crate::state::now_ms()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let audio = dir.join("Song.flac");
        let sidecar = dir.join("Song.lrc");
        std::fs::write(&audio, b"x").expect("audio");
        std::fs::write(&sidecar, "[00:01.00]Line").expect("lrc");
        let found = sidecar_candidates(&audio)
            .into_iter()
            .find(|candidate| candidate.is_file())
            .expect("sidecar");
        assert_eq!(found, sidecar);
        assert!(modified_ms(&found) > 0);
        let text = std::fs::read_to_string(&found).expect("read");
        assert_eq!(lrc::parse_named(&text, "file").lines.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
