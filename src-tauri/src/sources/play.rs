use crate::audio::crossfade;
use crate::contract::{NowPlaying, PlayFailure, RepeatMode, SourceId, Track};
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::sources::local;
use crate::state::{now_ms, AppState};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub fn play(app: &AppHandle, state: &AppState, track: &Track) -> Result<()> {
    if track.source == SourceId::Ytmusic && spotify_is_playing_here(state) {
        let url = spotify_search_url(track)?;
        return open_in_browser(app, state, &url, track);
    }
    match track.source {
        SourceId::Local => play_local(app, state, track, None),
        SourceId::Spotify => {
            let id = track.id.trim_start_matches("spotify:");
            open_source(&format!("spotify:track:{id}"), track)
        }
        SourceId::Apple => {
            let id = track.id.trim_start_matches("itunes:");
            open_source(&format!("https://music.apple.com/song/{id}"), track)
        }
        SourceId::Ytmusic if track.id.starts_with("itunes:") => {
            let term = format!("{} {}", track.title, track.artist);
            let url = reqwest::Url::parse_with_params(
                "https://music.youtube.com/search",
                &[("q", term.trim())],
            )
            .map_err(|error| AppError::Message(error.to_string()))?;
            open_in_browser(app, state, url.as_str(), track)
        }
        SourceId::Ytmusic => {
            let id = track
                .id
                .trim_start_matches("ytmusic:")
                .trim_start_matches("youtube:");
            open_in_browser(
                app,
                state,
                &format!("https://music.youtube.com/watch?v={id}"),
                track,
            )
        }
        SourceId::Soundcloud => {
            let url = track.id.trim_start_matches("soundcloud:");
            if url.starts_with("http") {
                open_in_browser(app, state, url, track)
            } else {
                open_source("https://soundcloud.com", track)
            }
        }
        SourceId::SpotifyWeb | SourceId::Amazon | SourceId::Auto => {
            crate::media::browser_bridge::send_command(state, "play")?;
            Ok(())
        }
    }
}

fn play_local(
    app: &AppHandle,
    state: &AppState,
    track: &Track,
    fade_ms: Option<u32>,
) -> Result<()> {
    let (cached_gain, path) = match start_local(state, track, fade_ms) {
        Ok(started) => started,
        Err(error) => {
            report_local_failure(app, state, track, &error);
            return Err(error);
        }
    };
    let next_items = if let Ok(mut queue) = state.queue.lock() {
        queue.mark_playing(track);
        queue.remove_id(&track.id).then(|| queue.snapshot())
    } else {
        None
    };
    if let Some(items) = next_items {
        events::emit(app, Event::UpNext(items));
    }
    state
        .local_active
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let (generation, token) = state.begin_song();
    if let Ok(mut slot) = state.now_playing.write() {
        *slot = NowPlaying {
            track: Some(track.clone()),
            is_playing: true,
            position_ms: 0,
            updated_at: now_ms(),
            shuffle: slot.shuffle,
            repeat: slot.repeat,
            volume: slot.volume,
            liked: crate::playlists::is_liked(state, &track.id),
            track_gain: cached_gain.unwrap_or(0.0),
        };
    }
    let mut playing = state.now_playing();
    if let Some(entry) = playing.track.as_mut() {
        entry.duration_ms = state.local_player.duration_ms();
    }
    events::emit(app, Event::NowPlaying(playing));
    crate::media::pipeline::spawn(app.clone(), track.clone(), None, generation, token);
    if cached_gain.is_none() {
        measure_gain(app.clone(), track.id.clone(), path, generation);
    }
    Ok(())
}

fn start_local(
    state: &AppState,
    track: &Track,
    fade_ms: Option<u32>,
) -> Result<(Option<f32>, std::path::PathBuf)> {
    let path = local::path_for(state, &track.id)
        .ok_or_else(|| AppError::Message("local track is no longer indexed".into()))?;
    let cached_gain = state
        .db()
        .ok()
        .and_then(|connection| crate::audio::loudness::cached_gain(&connection, &track.id));
    match fade_ms {
        Some(ms) => {
            if !state
                .local_player
                .crossfade(path.clone(), track.duration_ms, ms)?
            {
                return Err(AppError::Audio(
                    "the next local track could not start".into(),
                ));
            }
        }
        None => state.local_player.play(path.clone(), track.duration_ms)?,
    }
    if let Some(gain) = cached_gain {
        state.local_player.set_track_gain(gain)?;
    }
    Ok((cached_gain, path))
}

fn report_local_failure(app: &AppHandle, state: &AppState, track: &Track, error: &AppError) {
    tracing::warn!(%error, title = %track.title, "local playback failed");
    let _ = state.local_player.stop();
    state
        .local_active
        .store(false, std::sync::atomic::Ordering::SeqCst);
    state
        .queue_hold_until
        .store(0, std::sync::atomic::Ordering::SeqCst);
    let mut current = state.now_playing();
    current.track = None;
    current.is_playing = false;
    current.position_ms = 0;
    current.updated_at = now_ms();
    current.liked = false;
    current.track_gain = 0.0;
    if let Ok(mut slot) = state.now_playing.write() {
        *slot = current.clone();
    }
    events::emit(app, Event::NowPlaying(current));
    events::emit(
        app,
        Event::PlayFailed(PlayFailure {
            title: track.title.clone(),
            message: error.to_string(),
        }),
    );
}

pub fn play_album(
    app: &AppHandle,
    state: &AppState,
    album_id: &str,
    source: SourceId,
) -> Result<()> {
    let url = match source {
        SourceId::Spotify => format!("spotify:album:{}", album_id.trim_start_matches("spotify:")),
        SourceId::Apple => format!(
            "https://music.apple.com/album/{}",
            album_id.trim_start_matches("itunes:")
        ),
        SourceId::Ytmusic => format!(
            "https://music.youtube.com/playlist?list={}",
            album_id.trim_start_matches("ytmusic:")
        ),
        SourceId::Local => {
            if let Some(track) = local::all_tracks(state)
                .into_iter()
                .find(|track| album_id.contains(&crate::art::cache::cache_key(&track.album)))
            {
                return play(app, state, &track);
            }
            return Err(AppError::Message("local album not found".into()));
        }
        _ => {
            return Err(AppError::NotConfigured(
                "album playback for this source".into(),
            ))
        }
    };
    crate::sources::open_external(&url)
}

fn spotify_is_playing_here(state: &AppState) -> bool {
    state.browser_is_active()
        && state
            .now_playing()
            .track
            .is_some_and(|track| track.source == SourceId::SpotifyWeb)
}

fn spotify_search_url(track: &Track) -> Result<String> {
    let term = format!("{} {}", track.title, track.artist);
    let mut url = reqwest::Url::parse("https://open.spotify.com/search/")
        .map_err(|error| AppError::Message(error.to_string()))?;
    url.path_segments_mut()
        .map_err(|_| AppError::Message("spotify search url has no path".into()))?
        .pop_if_empty()
        .push(term.trim())
        .push("tracks");
    Ok(url.to_string())
}

fn open_in_browser(app: &AppHandle, state: &AppState, url: &str, track: &Track) -> Result<()> {
    if crate::media::browser_bridge::send_open(state, url).is_ok() {
        tracing::info!(title = %track.title, url, "sent to the browser player tab");
        keep_focus(app);
        return Ok(());
    }
    open_source(url, track)
}

fn keep_focus(app: &AppHandle) {
    let Some(window) = app
        .webview_windows()
        .into_values()
        .find(|window| window.is_focused().unwrap_or(false))
    else {
        return;
    };
    tokio::spawn(async move {
        for wait in [700, 1500, 3000] {
            tokio::time::sleep(Duration::from_millis(wait)).await;
            if !window.is_focused().unwrap_or(true) {
                let _ = window.set_focus();
            }
        }
    });
}

fn open_source(url: &str, track: &Track) -> Result<()> {
    crate::sources::open_external(url)?;
    tracing::info!(title = %track.title, url, "handed playback to source app");
    Ok(())
}

fn measure_gain(app: AppHandle, track_id: String, path: std::path::PathBuf, generation: u64) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let probe = state.clone();
        let lufs = tokio::task::spawn_blocking(move || measure_file(&path, &probe, generation))
            .await
            .ok()
            .flatten();
        let Some(lufs) = lufs else {
            return;
        };
        let gain = crate::audio::loudness::gain_to(lufs, crate::audio::loudness::TARGET_LUFS);
        if let Ok(connection) = state.db() {
            crate::audio::loudness::store_gain(&connection, &track_id, gain);
        }
        let current = state.now_playing();
        if current
            .track
            .as_ref()
            .is_none_or(|track| track.id != track_id)
        {
            return;
        }
        if state.local_player.set_track_gain(gain).is_err() {
            return;
        }
        if let Ok(mut slot) = state.now_playing.write() {
            slot.track_gain = gain;
        }
        events::emit(&app, Event::NowPlaying(state.now_playing()));
    });
}

fn measure_file(path: &std::path::Path, state: &AppState, generation: u64) -> Option<f32> {
    use rodio::Source;
    let file = std::fs::File::open(path).ok()?;
    let decoder = rodio::Decoder::try_from(file).ok()?;
    let rate = decoder.sample_rate().get();
    let channels = (decoder.channels().get() as usize).max(1);
    let mut meter = crate::audio::loudness::Meter::new(rate, channels);
    let mut frame = vec![0.0f32; channels];
    let mut slot = 0;
    let mut frames = 0u64;
    for sample in decoder {
        frame[slot] = sample;
        slot += 1;
        if slot == channels {
            meter.push(&frame);
            slot = 0;
            frames += 1;
            if frames.is_multiple_of(120_000) && !state.is_current(generation) {
                return None;
            }
        }
    }
    meter.finish()
}

fn local_peek(state: &AppState) -> Option<Track> {
    state
        .queue
        .lock()
        .ok()
        .and_then(|queue| queue.peek_next())
        .filter(|track| track.source == SourceId::Local)
}

fn should_restart_at_end(repeat: RepeatMode, has_track: bool) -> bool {
    repeat == RepeatMode::One && has_track
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndOfSong {
    Keep,
    Restart,
    Stop,
}

fn end_of_song(ended: bool, deck_empty: bool, repeat: RepeatMode, has_track: bool) -> EndOfSong {
    if ended && should_restart_at_end(repeat, has_track) {
        return EndOfSong::Restart;
    }
    if deck_empty {
        return EndOfSong::Stop;
    }
    EndOfSong::Keep
}

struct SongProgress {
    remaining_ms: u64,
    ended: bool,
    finished: bool,
}

fn song_progress(duration_ms: u64, position_ms: u64, deck_empty: bool) -> SongProgress {
    let ended = deck_empty || position_ms >= duration_ms.max(1);
    let finished = ended || position_ms + 1500 >= duration_ms.max(1);
    SongProgress {
        remaining_ms: duration_ms.saturating_sub(position_ms),
        ended,
        finished,
    }
}

pub fn spawn_monitor(app: AppHandle) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(1000));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            let state = app.state::<Arc<AppState>>().inner().clone();
            let ended = state.local_player.ended();
            tokio::select! {
                _ = interval.tick() => {}
                _ = ended.notified() => {}
            }
            let current = state.now_playing();
            let Some(track) = current.track.as_ref() else {
                continue;
            };
            if track.source != SourceId::Local
                || !state.local_active.load(std::sync::atomic::Ordering::SeqCst)
            {
                continue;
            }
            let status = state.local_player.status();
            let duration_ms = state.local_player.duration_ms();
            let progress = song_progress(duration_ms, status.position_ms, status.finished);
            let finished = progress.finished;
            let end = end_of_song(
                progress.ended,
                status.finished,
                current.repeat,
                current.track.is_some(),
            );
            if status.is_playing && !finished {
                if let Some(fade_ms) = crossfade::fade_for(
                    progress.remaining_ms,
                    state.settings().playback.crossfade_ms,
                ) {
                    let peeked = local_peek(&state);
                    let decision = crossfade::follow(current.repeat, peeked.is_some());
                    let peeked = match decision {
                        crossfade::Follow::Wrap => state
                            .queue
                            .lock()
                            .ok()
                            .and_then(|mut queue| {
                                queue.cycle();
                                queue.peek_next()
                            })
                            .filter(|track| track.source == SourceId::Local),
                        _ => peeked,
                    };
                    if let Some((next, consume)) =
                        crossfade::target(decision, current.track.as_ref(), peeked)
                    {
                        if consume {
                            state
                                .queue_hold_until
                                .store(now_ms() + 10_000, std::sync::atomic::Ordering::SeqCst);
                        }
                        if play_local(&app, &state, &next, Some(fade_ms)).is_ok() {
                            if consume {
                                let items = state
                                    .queue
                                    .lock()
                                    .map(|mut queue| {
                                        queue.take_if_next(&next.id);
                                        queue.snapshot()
                                    })
                                    .unwrap_or_default();
                                events::emit(&app, Event::UpNext(items));
                            }
                            continue;
                        }
                        state
                            .queue_hold_until
                            .store(0, std::sync::atomic::Ordering::SeqCst);
                        tracing::warn!(title = %next.title, "the crossfade could not start");
                    }
                }
            }
            if finished
                && end == EndOfSong::Restart
                && play_local(&app, &state, track, None).is_ok()
            {
                continue;
            }
            if state.now_playing().track.is_none() {
                continue;
            }
            let mut updated = current.clone();
            updated.position_ms = status.position_ms;
            updated.is_playing = status.is_playing;
            updated.updated_at = now_ms();
            if let Ok(mut slot) = state.now_playing.write() {
                *slot = updated.clone();
            }
            if let Some(entry) = updated.track.as_mut() {
                entry.duration_ms = duration_ms;
            }
            events::emit(&app, Event::NowPlaying(updated));
            if finished && end != EndOfSong::Keep {
                state
                    .local_active
                    .store(false, std::sync::atomic::Ordering::SeqCst);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_restarts_the_song_when_the_crossfade_is_off() {
        assert!(should_restart_at_end(RepeatMode::One, true));
        assert!(!should_restart_at_end(RepeatMode::One, false));
        assert!(!should_restart_at_end(RepeatMode::Off, true));
        assert!(!should_restart_at_end(RepeatMode::All, true));
    }

    #[test]
    fn repeat_one_without_crossfade_restarts_when_the_deck_empties() {
        assert_eq!(crossfade::fade_for(0, 0), None);
        assert_eq!(
            end_of_song(true, true, RepeatMode::One, true),
            EndOfSong::Restart
        );
    }

    #[test]
    fn the_last_seconds_do_not_end_the_song_before_the_deck_empties() {
        assert_eq!(
            end_of_song(false, false, RepeatMode::One, true),
            EndOfSong::Keep
        );
        assert_eq!(
            end_of_song(false, false, RepeatMode::Off, true),
            EndOfSong::Keep
        );
    }

    #[test]
    fn a_finished_song_stops_the_local_player_without_repeat() {
        assert_eq!(
            end_of_song(true, true, RepeatMode::Off, true),
            EndOfSong::Stop
        );
        assert_eq!(
            end_of_song(true, true, RepeatMode::One, false),
            EndOfSong::Stop
        );
    }

    #[test]
    fn repeat_one_restarts_when_the_position_reaches_the_end_before_the_deck_empties() {
        assert_eq!(
            end_of_song(true, false, RepeatMode::One, true),
            EndOfSong::Restart
        );
        assert_eq!(
            end_of_song(true, false, RepeatMode::Off, true),
            EndOfSong::Keep
        );
    }

    #[test]
    fn a_speed_change_scales_the_duration_once() {
        let media_ms = 180_000;
        let duration_ms = crate::audio::effects::scaled_duration_ms(media_ms, 1.25);
        assert_eq!(duration_ms, 144_000);
        assert_ne!(
            crate::audio::effects::scaled_duration_ms(duration_ms, 1.25),
            duration_ms
        );
        let near = song_progress(duration_ms, 143_000, false);
        assert!(near.finished);
        assert!(!near.ended);
        assert_eq!(near.remaining_ms, 1_000);
        let at_end = song_progress(duration_ms, 144_000, false);
        assert!(at_end.finished);
        assert!(at_end.ended);
        assert_eq!(at_end.remaining_ms, 0);
    }

    #[test]
    fn a_slow_rate_stretches_the_duration_once() {
        let duration_ms = crate::audio::effects::scaled_duration_ms(180_000, 0.85);
        assert_eq!(duration_ms, 211_765);
        let at_end = song_progress(duration_ms, 211_765, false);
        assert!(at_end.ended);
        assert!(!song_progress(duration_ms, 210_000, false).ended);
    }

    #[test]
    fn spotify_search_keeps_the_song_in_one_path_segment() {
        let track = Track {
            id: "ytmusic:abc".into(),
            source: SourceId::Ytmusic,
            title: "California Dreamin'".into(),
            artist: "The Mamas & The Papas".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        };
        let url = spotify_search_url(&track).unwrap();
        assert_eq!(
            url,
            "https://open.spotify.com/search/California%20Dreamin'%20The%20Mamas%20&%20The%20Papas/tracks"
        );
    }
}
