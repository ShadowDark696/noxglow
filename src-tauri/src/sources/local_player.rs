use crate::audio::crossfade::{self, Fade};
use crate::audio::effects::{self, EffectsShared};
use crate::audio::retry::Backoff;
use crate::contract::EffectsSettings;
use crate::error::{AppError, Result};
use crate::sources::local_output::{load, output_step, Current, Output, OutputStep, Progress};
use rodio::Player;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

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

enum Wait {
    Command(Command),
    Tick,
    Idle,
    Exit,
}

struct Runtime {
    receiver: Receiver<Command>,
    effects: Arc<EffectsShared>,
    ended: Arc<tokio::sync::Notify>,
    media_ms: Arc<AtomicU64>,
    output: Option<Output>,
    current: Option<Current>,
    backoff: Backoff,
    next_open: Instant,
    active: usize,
    volume: f32,
    gain: f32,
    fade: Option<Fade>,
    watch: Watch,
    progress: Progress,
}

fn run(
    receiver: Receiver<Command>,
    effects: Arc<EffectsShared>,
    ended: Arc<tokio::sync::Notify>,
    media_ms: Arc<AtomicU64>,
) {
    let mut runtime = Runtime {
        receiver,
        effects,
        ended,
        media_ms,
        output: None,
        current: None,
        backoff: Backoff::default(),
        next_open: Instant::now(),
        active: 0,
        volume: 0.7,
        gain: 1.0,
        fade: None,
        watch: Watch::default(),
        progress: Progress::new(0, Instant::now()),
    };
    runtime.run();
}

impl Runtime {
    fn run(&mut self) {
        loop {
            if self.check_output() {
                continue;
            }
            match self.wait() {
                Wait::Command(command) => self.handle_safely(command),
                Wait::Tick => self.tick(),
                Wait::Idle => {}
                Wait::Exit => break,
            }
        }
    }

    fn check_output(&mut self) -> bool {
        let now = Instant::now();
        let broken = match (self.output.as_ref(), self.current.as_ref()) {
            (Some(output), Some(current)) => {
                let stalled = self.watch.polling
                    && current.is_playing
                    && self
                        .progress
                        .observe(output.decks[self.active].get_pos().as_millis() as u64, now);
                output.is_lost() || stalled
            }
            (Some(output), None) => output.is_lost(),
            _ => false,
        };
        match output_step(self.output.is_some(), broken, now >= self.next_open) {
            OutputStep::Keep | OutputStep::Wait => false,
            OutputStep::Drop => {
                self.drop_output();
                true
            }
            OutputStep::Open => {
                self.open_output();
                true
            }
        }
    }

    fn drop_output(&mut self) {
        let Some(output) = self.output.take() else {
            return;
        };
        if let Some(current) = self.current.as_mut() {
            current.position_ms = output.decks[self.active].get_pos().as_millis() as u64;
        }
        let delay_ms = self.backoff.delay_ms(output.uptime_ms());
        self.next_open = Instant::now() + Duration::from_millis(delay_ms);
        self.fade = None;
        self.effects.set_headroom(1.0);
        self.watch.halt();
        tracing::warn!(delay_ms, "local audio output lost, reopening later");
    }

    fn open_output(&mut self) {
        let Some(output) = Output::open() else {
            let delay_ms = self.backoff.delay_ms(0);
            self.next_open = Instant::now() + Duration::from_millis(delay_ms);
            tracing::warn!(delay_ms, "local audio output still unavailable");
            return;
        };
        let restored = self
            .current
            .as_ref()
            .is_some_and(|current| output.restore(current, &self.effects, self.volume, self.gain));
        if self.current.is_some() && !restored {
            tracing::warn!("local track could not resume after the output came back");
            self.current = None;
        }
        let playing = restored
            && self
                .current
                .as_ref()
                .is_some_and(|current| current.is_playing);
        if playing {
            self.watch.start();
        } else {
            self.watch.halt();
        }
        if restored {
            let position = self
                .current
                .as_ref()
                .map_or(0, |current| current.position_ms);
            self.progress.reset(position, Instant::now());
        }
        self.active = 0;
        self.fade = None;
        self.effects.set_headroom(1.0);
        self.output = Some(output);
        tracing::info!("local audio output ready again");
    }

    fn wait(&mut self) -> Wait {
        let timeout = if self.output.is_none() {
            Some(self.next_open.saturating_duration_since(Instant::now()))
        } else if self.fade.is_some() || self.watch.polling {
            Some(Duration::from_millis(crossfade::STEP_MS as u64))
        } else {
            None
        };
        match timeout {
            Some(limit) => match self.receiver.recv_timeout(limit) {
                Ok(command) => Wait::Command(command),
                Err(RecvTimeoutError::Timeout) => {
                    if self.output.is_none() {
                        Wait::Idle
                    } else {
                        Wait::Tick
                    }
                }
                Err(RecvTimeoutError::Disconnected) => Wait::Exit,
            },
            None => match self.receiver.recv() {
                Ok(command) => Wait::Command(command),
                Err(_) => Wait::Exit,
            },
        }
    }

    fn tick(&mut self) {
        let Some(output) = self.output.as_ref() else {
            return;
        };
        if self.fade.is_some() {
            let headroom = advance(&mut self.fade, &output.decks, self.volume, self.gain);
            self.effects.set_headroom(headroom);
            return;
        }
        if self.watch.tick(output.decks[self.active].empty()) {
            self.ended.notify_one();
        }
    }

    fn handle_safely(&mut self, command: Command) {
        if catch_unwind(AssertUnwindSafe(|| self.handle(command))).is_ok() {
            return;
        }
        tracing::error!("local player recovered from a crash");
        self.current = None;
        self.fade = None;
        self.watch.halt();
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Play(path, length, reply) => {
                let started = self.play(path, length);
                let _ = reply.send(started);
            }
            Command::Crossfade(path, length, ms, reply) => {
                let started = self.crossfade(path, length, ms);
                let _ = reply.send(started);
            }
            Command::Pause => self.pause(),
            Command::Resume => self.resume(),
            Command::Seek(position_ms) => self.seek(position_ms),
            Command::Stop => self.stop(),
            Command::Volume(value) => {
                self.volume = value;
                self.apply_levels();
            }
            Command::Gain(value) => {
                self.gain = value.clamp(0.0, 8.0);
                self.apply_levels();
            }
            Command::Status(reply) => {
                let _ = reply.send(self.status());
            }
        }
    }

    fn play(&mut self, path: PathBuf, length: u64) -> bool {
        self.fade = None;
        self.effects.set_headroom(1.0);
        self.gain = 1.0;
        let Some(output) = self.output.as_ref() else {
            self.media_ms.store(length, Ordering::SeqCst);
            self.watch.halt();
            self.current = Some(Current::new(path));
            return true;
        };
        for deck in &output.decks {
            deck.stop();
        }
        let deck = &output.decks[self.active];
        let started = load(deck, &path, &self.effects, self.volume);
        if started {
            self.media_ms.store(length, Ordering::SeqCst);
            deck.play();
            self.watch.start();
            self.progress.reset(0, Instant::now());
            self.current = Some(Current::new(path));
        } else {
            self.watch.halt();
            self.current = None;
        }
        started
    }

    fn crossfade(&mut self, path: PathBuf, length: u64, ms: u32) -> bool {
        self.effects.set_headroom(1.0);
        let Some(output) = self.output.as_ref() else {
            self.media_ms.store(length, Ordering::SeqCst);
            self.fade = None;
            self.current = Some(Current::new(path));
            self.watch.halt();
            return true;
        };
        let incoming = 1 - self.active;
        output.decks[incoming].stop();
        let started = load(&output.decks[incoming], &path, &self.effects, 0.0);
        if started {
            self.media_ms.store(length, Ordering::SeqCst);
            output.decks[incoming].play();
            output.decks[self.active].set_volume(self.volume * self.gain);
            self.fade = Some(Fade::new(ms, self.active, incoming));
            self.active = incoming;
            self.watch.start();
            self.progress.reset(0, Instant::now());
            self.current = Some(Current::new(path));
        }
        started
    }

    fn pause(&mut self) {
        if let Some(output) = self.output.as_ref() {
            if let Some(current) = self.current.as_mut() {
                current.position_ms = output.decks[self.active].get_pos().as_millis() as u64;
                current.is_playing = false;
            }
            settle(&mut self.fade, &output.decks, self.volume, self.gain);
            self.effects.set_headroom(1.0);
            output.decks[self.active].pause();
        } else if let Some(current) = self.current.as_mut() {
            current.is_playing = false;
        }
        self.watch.halt();
    }

    fn resume(&mut self) {
        if let Some(current) = self.current.as_mut() {
            current.is_playing = true;
        }
        let Some(output) = self.output.as_ref() else {
            return;
        };
        let deck = &output.decks[self.active];
        if !deck.empty() {
            deck.play();
            self.watch.start();
            self.progress
                .reset(deck.get_pos().as_millis() as u64, Instant::now());
        }
    }

    fn seek(&mut self, position_ms: u64) {
        if let Some(current) = self.current.as_mut() {
            current.position_ms = position_ms;
        }
        let Some(output) = self.output.as_ref() else {
            return;
        };
        settle(&mut self.fade, &output.decks, self.volume, self.gain);
        self.effects.set_headroom(1.0);
        let deck = &output.decks[self.active];
        let _ = deck.try_seek(Duration::from_millis(position_ms));
        if !deck.empty() {
            self.watch.start();
            self.progress.reset(position_ms, Instant::now());
        }
    }

    fn stop(&mut self) {
        if let Some(output) = self.output.as_ref() {
            settle(&mut self.fade, &output.decks, self.volume, self.gain);
            output.decks[self.active].stop();
        }
        self.fade = None;
        self.effects.set_headroom(1.0);
        self.current = None;
        self.watch.halt();
    }

    fn apply_levels(&self) {
        if let Some(output) = self.output.as_ref() {
            let headroom = set_levels(
                &output.decks,
                self.active,
                self.fade,
                self.volume,
                self.gain,
            );
            self.effects.set_headroom(headroom);
        }
    }

    fn status(&mut self) -> Status {
        let Some(output) = self.output.as_ref() else {
            return match self.current.as_ref() {
                Some(current) => Status {
                    position_ms: current.position_ms,
                    is_playing: current.is_playing,
                    finished: false,
                },
                None => Status::default(),
            };
        };
        let deck = &output.decks[self.active];
        let position_ms = deck.get_pos().as_millis() as u64;
        if let Some(current) = self.current.as_mut() {
            current.position_ms = position_ms;
        }
        Status {
            position_ms,
            is_playing: !deck.is_paused() && !deck.empty(),
            finished: deck.empty(),
        }
    }
}

fn fade_headroom(out: f32, into: f32) -> f32 {
    let total = out + into;
    if total > 1.0 {
        1.0 / total
    } else {
        1.0
    }
}

fn set_levels(
    decks: &[Player; 2],
    active: usize,
    fade: Option<Fade>,
    volume: f32,
    gain: f32,
) -> f32 {
    match fade {
        Some(current) => {
            let (out, into) = effects::equal_power(current.progress());
            decks[current.from].set_volume(volume * gain * out);
            decks[current.to].set_volume(volume * gain * into);
            fade_headroom(out, into)
        }
        None => {
            decks[active].set_volume(volume * gain);
            1.0
        }
    }
}

fn advance(fade: &mut Option<Fade>, decks: &[Player; 2], volume: f32, gain: f32) -> f32 {
    let Some(current) = fade.as_mut() else {
        return 1.0;
    };
    match current.track() {
        Some((out, into)) => {
            decks[current.from].set_volume(volume * gain * out);
            decks[current.to].set_volume(volume * gain * into);
            fade_headroom(out, into)
        }
        None => {
            decks[current.from].stop();
            decks[current.to].set_volume(volume * gain);
            *fade = None;
            1.0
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

    #[test]
    fn the_fade_headroom_keeps_the_mixed_peak_within_the_ceiling() {
        assert_eq!(fade_headroom(1.0, 0.0), 1.0);
        assert_eq!(fade_headroom(0.0, 1.0), 1.0);
        for step in 0..=100 {
            let (out, into) = effects::equal_power(step as f32 / 100.0);
            let headroom = fade_headroom(out, into);
            assert!(headroom <= 1.0);
            assert!(headroom >= 0.70);
            assert!((out + into) * headroom <= 1.0 + 1e-5);
        }
    }
}
