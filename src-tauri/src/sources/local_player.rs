use crate::audio::crossfade::{self, Fade};
use crate::audio::effects::{self, EffectsShared};
use crate::contract::EffectsSettings;
use crate::error::{AppError, Result};
use rodio::Player;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub struct Status {
    pub position_ms: u64,
    pub is_playing: bool,
    pub finished: bool,
}

enum Command {
    Play(PathBuf, u64, Sender<bool>),
    Crossfade(PathBuf, u64, u32, Sender<bool>),
    Pause,
    Resume,
    Seek(u64),
    Stop,
    Volume(f32),
    Gain(f32),
    Status(Sender<Status>),
}

pub struct LocalPlayer {
    sender: Sender<Command>,
    effects: Arc<EffectsShared>,
    ended: Arc<tokio::sync::Notify>,
    media_ms: Arc<AtomicU64>,
}

#[derive(Default)]
struct Watch {
    polling: bool,
}

impl Watch {
    fn start(&mut self) {
        self.polling = true;
    }

    fn halt(&mut self) {
        self.polling = false;
    }

    fn tick(&mut self, empty: bool) -> bool {
        if !self.polling || !empty {
            return false;
        }
        self.polling = false;
        true
    }
}

impl LocalPlayer {
    pub fn start() -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        let effects = Arc::new(EffectsShared::new());
        let ended = Arc::new(tokio::sync::Notify::new());
        let media_ms = Arc::new(AtomicU64::new(0));
        let shared = effects.clone();
        let signal = ended.clone();
        let length = media_ms.clone();
        std::thread::Builder::new()
            .name("noxglow-local-player".into())
            .spawn(move || run(receiver, shared, signal, length))
            .ok();
        Self {
            sender,
            effects,
            ended,
            media_ms,
        }
    }

    pub fn ended(&self) -> Arc<tokio::sync::Notify> {
        self.ended.clone()
    }

    pub fn set_effects(&self, effects: &EffectsSettings) {
        self.effects.set(effects::config_for(effects));
    }

    pub fn speed(&self) -> f32 {
        self.effects.speed()
    }

    pub fn duration_ms(&self) -> u64 {
        effects::scaled_duration_ms(self.media_ms.load(Ordering::SeqCst), self.speed())
    }

    pub fn play(&self, path: PathBuf, media_ms: u64) -> Result<()> {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.send(Command::Play(path, media_ms, sender))?;
        if receiver
            .recv_timeout(Duration::from_millis(2_000))
            .unwrap_or(false)
        {
            return Ok(());
        }
        Err(AppError::Audio("the local track did not start".into()))
    }

    pub fn crossfade(&self, path: PathBuf, media_ms: u64, ms: u32) -> Result<bool> {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.send(Command::Crossfade(
            path,
            media_ms,
            crossfade::clamp_ms(ms),
            sender,
        ))?;
        Ok(receiver
            .recv_timeout(Duration::from_millis(2_000))
            .unwrap_or(false))
    }

    pub fn pause(&self) -> Result<()> {
        self.send(Command::Pause)
    }

    pub fn resume(&self) -> Result<()> {
        self.send(Command::Resume)
    }

    pub fn seek(&self, position_ms: u64) -> Result<()> {
        self.send(Command::Seek(position_ms))
    }

    pub fn stop(&self) -> Result<()> {
        self.send(Command::Stop)
    }

    pub fn set_volume(&self, volume: f64) -> Result<()> {
        self.send(Command::Volume(volume.clamp(0.0, 1.0) as f32))
    }

    pub fn set_track_gain(&self, gain_db: f32) -> Result<()> {
        self.send(Command::Gain(crate::audio::loudness::linear(gain_db)))
    }

    pub fn status(&self) -> Status {
        let (sender, receiver) = std::sync::mpsc::channel();
        if self.sender.send(Command::Status(sender)).is_err() {
            return Status::default();
        }
        receiver
            .recv_timeout(Duration::from_millis(150))
            .unwrap_or_default()
    }

    fn send(&self, command: Command) -> Result<()> {
        self.sender
            .send(command)
            .map_err(|_| AppError::Audio("local player is not running".into()))
    }
}

fn run(
    receiver: Receiver<Command>,
    effects: Arc<EffectsShared>,
    ended: Arc<tokio::sync::Notify>,
    media_ms: Arc<AtomicU64>,
) {
    let Ok(output) = rodio::DeviceSinkBuilder::open_default_sink() else {
        tracing::warn!("no default audio output available for local playback");
        return;
    };
    let decks = [
        Player::connect_new(output.mixer()),
        Player::connect_new(output.mixer()),
    ];
    let mut active = 0usize;
    let mut volume = 0.7f32;
    let mut gain = 1.0f32;
    let mut fade: Option<Fade> = None;
    let mut watch = Watch::default();
    loop {
        let command = match fade {
            Some(_) => {
                match receiver.recv_timeout(Duration::from_millis(crossfade::STEP_MS as u64)) {
                    Ok(command) => command,
                    Err(RecvTimeoutError::Timeout) => {
                        advance(&mut fade, &decks, volume, gain);
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            None if watch.polling => {
                match receiver.recv_timeout(Duration::from_millis(crossfade::STEP_MS as u64)) {
                    Ok(command) => command,
                    Err(RecvTimeoutError::Timeout) => {
                        if watch.tick(decks[active].empty()) {
                            ended.notify_one();
                        }
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            None => match receiver.recv() {
                Ok(command) => command,
                Err(_) => break,
            },
        };
        match command {
            Command::Play(path, length, reply) => {
                fade = None;
                for deck in &decks {
                    deck.stop();
                }
                gain = 1.0;
                media_ms.store(length, Ordering::SeqCst);
                let started = append(&decks[active], &path, &effects, volume);
                if started {
                    watch.start();
                } else {
                    watch.halt();
                }
                let _ = reply.send(started);
            }
            Command::Crossfade(path, length, ms, reply) => {
                let incoming = 1 - active;
                decks[incoming].stop();
                media_ms.store(length, Ordering::SeqCst);
                let started = append(&decks[incoming], &path, &effects, 0.0);
                if started {
                    decks[active].set_volume(volume * gain);
                    fade = Some(Fade::new(ms, active, incoming));
                    active = incoming;
                    watch.start();
                }
                let _ = reply.send(started);
            }
            Command::Pause => {
                settle(&mut fade, &decks, volume, gain);
                decks[active].pause();
                watch.halt();
            }
            Command::Resume => {
                decks[active].play();
                if !decks[active].empty() {
                    watch.start();
                }
            }
            Command::Seek(position_ms) => {
                settle(&mut fade, &decks, volume, gain);
                let _ = decks[active].try_seek(Duration::from_millis(position_ms));
                if !decks[active].empty() {
                    watch.start();
                }
            }
            Command::Stop => {
                settle(&mut fade, &decks, volume, gain);
                decks[active].stop();
                watch.halt();
            }
            Command::Volume(value) => {
                volume = value;
                set_levels(&decks, active, fade, volume, gain);
            }
            Command::Gain(value) => {
                gain = value.clamp(0.0, 8.0);
                set_levels(&decks, active, fade, volume, gain);
            }
            Command::Status(reply) => {
                let deck = &decks[active];
                let status = Status {
                    position_ms: deck.get_pos().as_millis() as u64,
                    is_playing: !deck.is_paused() && !deck.empty(),
                    finished: deck.empty(),
                };
                let _ = reply.send(status);
            }
        }
    }
}

fn append(deck: &Player, path: &Path, effects: &Arc<EffectsShared>, level: f32) -> bool {
    match std::fs::File::open(path) {
        Ok(file) => match rodio::Decoder::try_from(file) {
            Ok(source) => {
                deck.set_volume(level);
                deck.append(effects::apply(source, effects.clone()));
                deck.play();
                tracing::info!(path = %path.display(), "local playback started");
                true
            }
            Err(error) => {
                tracing::warn!(%error, "cannot decode local track");
                false
            }
        },
        Err(error) => {
            tracing::warn!(%error, "cannot open local track");
            false
        }
    }
}

fn set_levels(decks: &[Player; 2], active: usize, fade: Option<Fade>, volume: f32, gain: f32) {
    match fade {
        Some(current) => {
            let (out, into) = effects::equal_power(current.progress());
            decks[current.from].set_volume(volume * gain * out);
            decks[current.to].set_volume(volume * gain * into);
        }
        None => decks[active].set_volume(volume * gain),
    }
}

fn advance(fade: &mut Option<Fade>, decks: &[Player; 2], volume: f32, gain: f32) {
    let Some(current) = fade.as_mut() else {
        return;
    };
    match current.track() {
        Some((out, into)) => {
            decks[current.from].set_volume(volume * gain * out);
            decks[current.to].set_volume(volume * gain * into);
        }
        None => {
            decks[current.from].stop();
            decks[current.to].set_volume(volume * gain);
            *fade = None;
        }
    }
}

fn settle(fade: &mut Option<Fade>, decks: &[Player; 2], volume: f32, gain: f32) {
    if let Some(current) = fade.take() {
        decks[current.from].stop();
        decks[current.to].set_volume(volume * gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_is_reported_once_when_the_deck_empties() {
        let mut watch = Watch::default();
        watch.start();
        assert!(!watch.tick(false));
        assert!(!watch.tick(false));
        assert!(watch.tick(true));
        assert!(!watch.tick(true));
    }

    #[test]
    fn a_paused_player_never_reports_the_end() {
        let mut watch = Watch::default();
        watch.start();
        watch.halt();
        assert!(!watch.tick(true));
        assert!(!watch.polling);
    }

    #[test]
    fn playing_again_after_an_end_polls_again() {
        let mut watch = Watch::default();
        watch.start();
        assert!(watch.tick(true));
        watch.start();
        assert!(watch.polling);
        assert!(!watch.tick(false));
    }
}
