use crate::audio::effects::{self, EffectsShared};
use rodio::{MixerDeviceSink, Player};
use std::fs::File;
use std::io::BufReader;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(super) const OUTPUT_STALL_MS: u64 = 5_000;

pub(super) struct Output {
    _sink: MixerDeviceSink,
    pub(super) decks: [Player; 2],
    lost: Arc<AtomicBool>,
    opened_at: Instant,
}

impl Output {
    pub(super) fn open() -> Option<Self> {
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        let builder = match rodio::DeviceSinkBuilder::from_default_device() {
            Ok(builder) => builder,
            Err(error) => {
                tracing::warn!(%error, "no default audio output available for local playback");
                return None;
            }
        };
        let sink = match builder
            .with_error_callback(move |error| {
                tracing::warn!(%error, "local audio output stream failed");
                flag.store(true, Ordering::SeqCst);
            })
            .open_sink_or_fallback()
        {
            Ok(sink) => sink,
            Err(error) => {
                tracing::warn!(%error, "local audio output could not open");
                return None;
            }
        };
        let decks = [
            Player::connect_new(sink.mixer()),
            Player::connect_new(sink.mixer()),
        ];
        Some(Self {
            _sink: sink,
            decks,
            lost,
            opened_at: Instant::now(),
        })
    }

    pub(super) fn uptime_ms(&self) -> u64 {
        self.opened_at.elapsed().as_millis() as u64
    }

    pub(super) fn is_lost(&self) -> bool {
        self.lost.load(Ordering::SeqCst)
    }

    pub(super) fn restore(
        &self,
        current: &Current,
        effects: &Arc<EffectsShared>,
        volume: f32,
        gain: f32,
    ) -> bool {
        let deck = &self.decks[0];
        if !current.is_playing {
            deck.pause();
        }
        if !load(deck, &current.path, effects, volume * gain) {
            return false;
        }
        if current.position_ms > 0 {
            let _ = deck.try_seek(Duration::from_millis(current.position_ms));
        }
        if current.is_playing {
            deck.play();
        }
        true
    }
}

pub(super) struct Current {
    pub(super) path: PathBuf,
    pub(super) position_ms: u64,
    pub(super) is_playing: bool,
}

impl Current {
    pub(super) fn new(path: PathBuf) -> Self {
        Self {
            path,
            position_ms: 0,
            is_playing: true,
        }
    }
}

fn decode(file: File) -> Option<rodio::Decoder<BufReader<File>>> {
    match catch_unwind(AssertUnwindSafe(|| rodio::Decoder::try_from(file))) {
        Ok(Ok(source)) => Some(source),
        Ok(Err(error)) => {
            tracing::warn!(%error, "cannot decode local track");
            None
        }
        Err(_) => {
            tracing::warn!("the decoder crashed on a damaged track");
            None
        }
    }
}

pub(super) fn load(deck: &Player, path: &Path, effects: &Arc<EffectsShared>, level: f32) -> bool {
    match std::fs::File::open(path) {
        Ok(file) => match decode(file) {
            Some(source) => {
                deck.set_volume(level);
                deck.append(effects::apply(source, effects.clone()));
                tracing::info!(path = %path.display(), "local playback started");
                true
            }
            None => false,
        },
        Err(error) => {
            tracing::warn!(%error, "cannot open local track");
            false
        }
    }
}

pub(super) struct Progress {
    position_ms: u64,
    changed_at: Instant,
}

impl Progress {
    pub(super) fn new(position_ms: u64, now: Instant) -> Self {
        Self {
            position_ms,
            changed_at: now,
        }
    }

    pub(super) fn observe(&mut self, position_ms: u64, now: Instant) -> bool {
        if position_ms != self.position_ms {
            self.position_ms = position_ms;
            self.changed_at = now;
            return false;
        }
        now.saturating_duration_since(self.changed_at) >= Duration::from_millis(OUTPUT_STALL_MS)
    }

    pub(super) fn reset(&mut self, position_ms: u64, now: Instant) {
        self.position_ms = position_ms;
        self.changed_at = now;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OutputStep {
    Keep,
    Drop,
    Wait,
    Open,
}

pub(super) fn output_step(has_output: bool, broken: bool, due: bool) -> OutputStep {
    if has_output {
        if broken {
            OutputStep::Drop
        } else {
            OutputStep::Keep
        }
    } else if due {
        OutputStep::Open
    } else {
        OutputStep::Wait
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_output_is_dropped_and_a_healthy_one_stays() {
        assert_eq!(output_step(true, true, false), OutputStep::Drop);
        assert_eq!(output_step(true, true, true), OutputStep::Drop);
        assert_eq!(output_step(true, false, true), OutputStep::Keep);
    }

    #[test]
    fn a_missing_output_waits_for_its_retry_then_opens() {
        assert_eq!(output_step(false, false, false), OutputStep::Wait);
        assert_eq!(output_step(false, true, false), OutputStep::Wait);
        assert_eq!(output_step(false, false, true), OutputStep::Open);
    }

    #[test]
    fn a_frozen_position_becomes_a_stall_after_the_limit() {
        let start = Instant::now();
        let mut progress = Progress::new(0, start);
        assert!(!progress.observe(400, start + Duration::from_millis(100)));
        assert!(!progress.observe(400, start + Duration::from_millis(5_099)));
        assert!(progress.observe(400, start + Duration::from_millis(5_100)));
    }

    #[test]
    fn a_moving_position_is_never_a_stall() {
        let start = Instant::now();
        let mut progress = Progress::new(0, start);
        for step in 1..=20u64 {
            let at = start + Duration::from_millis(step * 400);
            assert!(!progress.observe(step * 400, at));
        }
    }

    #[test]
    fn every_supported_format_decodes_for_playback() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures");
        for name in [
            "tone-cbr.mp3",
            "tone-vbr.mp3",
            "tone-aac.m4a",
            "tone-aac.aac",
            "tone-alac.m4a",
            "tone.wav",
            "tone.flac",
            "tone.ogg",
        ] {
            let file = std::fs::File::open(dir.join(name)).expect("fixture");
            assert!(
                rodio::Decoder::try_from(file).is_ok(),
                "{name} does not decode"
            );
        }
    }

    #[test]
    fn a_wav_without_a_sample_rate_is_refused_instead_of_crashing() {
        let path = std::env::temp_dir().join(format!("noxglow-rate-{}.wav", std::process::id()));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&100u32.to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        for half in [1u16, 2] {
            bytes.extend_from_slice(&half.to_le_bytes());
        }
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        for half in [4u16, 16] {
            bytes.extend_from_slice(&half.to_le_bytes());
        }
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&64u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 64]);
        std::fs::write(&path, bytes).expect("wav");
        assert!(decode(File::open(&path).expect("open")).is_none());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn resetting_the_progress_forgets_an_old_stall() {
        let start = Instant::now();
        let mut progress = Progress::new(100, start);
        assert!(progress.observe(100, start + Duration::from_millis(6_000)));
        progress.reset(200, start + Duration::from_millis(6_000));
        assert!(!progress.observe(200, start + Duration::from_millis(6_400)));
    }
}
