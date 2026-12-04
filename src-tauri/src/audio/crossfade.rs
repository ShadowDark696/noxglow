use crate::audio::effects::equal_power;
use crate::contract::{RepeatMode, Track};

pub const MAX_MS: u32 = 12_000;
pub const STEP_MS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Follow {
    Stop,
    Restart,
    Next,
    Wrap,
}

pub fn follow(repeat: RepeatMode, has_next: bool) -> Follow {
    match repeat {
        RepeatMode::One => Follow::Restart,
        RepeatMode::All if !has_next => Follow::Wrap,
        _ if has_next => Follow::Next,
        _ => Follow::Stop,
    }
}

pub fn target(
    follow: Follow,
    current: Option<&Track>,
    next: Option<Track>,
) -> Option<(Track, bool)> {
    match follow {
        Follow::Stop => None,
        Follow::Restart => current.cloned().map(|track| (track, false)),
        Follow::Next | Follow::Wrap => next.map(|track| (track, true)),
    }
}

pub fn clamp_ms(ms: u32) -> u32 {
    ms.min(MAX_MS)
}

pub fn fade_for(remaining_ms: u64, enabled_ms: u32) -> Option<u32> {
    let enabled = clamp_ms(enabled_ms);
    if enabled == 0 || remaining_ms == 0 || remaining_ms > enabled as u64 {
        return None;
    }
    Some((remaining_ms as u32).max(STEP_MS))
}

#[derive(Debug, Clone, Copy)]
pub struct Fade {
    pub from: usize,
    pub to: usize,
    total_ms: u32,
    elapsed_ms: u32,
}

impl Fade {
    pub fn new(total_ms: u32, from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            total_ms: clamp_ms(total_ms).max(STEP_MS),
            elapsed_ms: 0,
        }
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed_ms as f32 / self.total_ms as f32).clamp(0.0, 1.0)
    }

    pub fn track(&mut self) -> Option<(f32, f32)> {
        if self.elapsed_ms >= self.total_ms {
            return None;
        }
        self.elapsed_ms = (self.elapsed_ms + STEP_MS).min(self.total_ms);
        Some(equal_power(self.progress()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            source: crate::contract::SourceId::Local,
            title: id.into(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    #[test]
    fn repeat_decides_whether_the_queue_moves_on() {
        assert_eq!(follow(RepeatMode::Off, false), Follow::Stop);
        assert_eq!(follow(RepeatMode::Off, true), Follow::Next);
        assert_eq!(follow(RepeatMode::All, true), Follow::Next);
        assert_eq!(follow(RepeatMode::All, false), Follow::Wrap);
        assert_eq!(follow(RepeatMode::One, true), Follow::Restart);
        assert_eq!(follow(RepeatMode::One, false), Follow::Restart);
    }

    #[test]
    fn one_song_is_never_sacrificed_for_another() {
        for has_next in [true, false] {
            assert_ne!(follow(RepeatMode::One, has_next), Follow::Next);
            assert_ne!(follow(RepeatMode::One, has_next), Follow::Wrap);
        }
    }

    #[test]
    fn repeat_one_restarts_the_same_song_without_touching_the_queue() {
        let playing = track("same");
        let queued = track("next");
        let (chosen, consume) =
            target(follow(RepeatMode::One, true), Some(&playing), Some(queued)).expect("restart");
        assert_eq!(chosen.id, "same");
        assert!(!consume);
    }

    #[test]
    fn moving_on_takes_the_queued_song() {
        let playing = track("same");
        let (chosen, consume) = target(
            follow(RepeatMode::Off, true),
            Some(&playing),
            Some(track("next")),
        )
        .expect("next");
        assert_eq!(chosen.id, "next");
        assert!(consume);
    }

    #[test]
    fn nothing_to_play_leaves_everything_alone() {
        assert!(target(Follow::Stop, Some(&track("same")), Some(track("next"))).is_none());
        assert!(target(Follow::Restart, None, None).is_none());
        assert!(target(Follow::Next, None, None).is_none());
    }

    #[test]
    fn the_fade_starts_only_inside_the_window() {
        assert_eq!(fade_for(12_000, 3_000), None);
        assert_eq!(fade_for(3_000, 3_000), Some(3_000));
        assert_eq!(fade_for(800, 3_000), Some(800));
        assert_eq!(fade_for(500, 0), None);
        assert_eq!(fade_for(0, 3_000), None);
    }

    #[test]
    fn too_long_fades_are_shortened() {
        assert_eq!(clamp_ms(60_000), MAX_MS);
        assert_eq!(fade_for(MAX_MS as u64, 60_000), Some(MAX_MS));
        assert_eq!(fade_for(60_000, 60_000), None);
        assert_eq!(Fade::new(60_000, 0, 1).progress(), 0.0);
    }

    #[test]
    fn the_fade_walks_from_one_deck_to_the_other() {
        let mut fade = Fade::new(1_000, 0, 1);
        let mut steps = 0;
        let mut last = (1.0, 0.0);
        while let Some((out, into)) = fade.track() {
            assert!((out * out + into * into - 1.0).abs() < 1e-4);
            assert!(out <= last.0 + 1e-6);
            assert!(into >= last.1 - 1e-6);
            last = (out, into);
            steps += 1;
        }
        assert_eq!(steps, 20);
        assert!(last.1 > 0.999);
        assert!(last.0 < 1e-3);
        assert_eq!(fade.progress(), 1.0);
    }

    #[test]
    fn a_fade_shorter_than_a_step_still_runs_once() {
        let mut fade = Fade::new(1, 0, 1);
        let (out, into) = fade.track().expect("one step");
        assert!(into > 0.999);
        assert!(out < 1e-3);
        assert!(fade.track().is_none());
    }

    #[test]
    fn the_decks_are_the_ones_the_caller_asked_for() {
        let fade = Fade::new(2_000, 1, 0);
        assert_eq!(fade.from, 1);
        assert_eq!(fade.to, 0);
    }
}
