use crate::audio::effects::{self, EffectsShared};
use crate::contract::EffectsSettings;
use crate::error::{AppError, Result};
use rodio::Player;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub struct Status {
    pub position_ms: u64,
    pub is_playing: bool,
    pub finished: bool,
}

enum Command {
    Play(PathBuf),
    Pause,
    Resume,
    Seek(u64),
    Stop,
    Volume(f32),
    Status(Sender<Status>),
}

pub struct LocalPlayer {
    sender: Sender<Command>,
    effects: Arc<EffectsShared>,
}

impl LocalPlayer {
    pub fn start() -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        let effects = Arc::new(EffectsShared::new());
        let shared = effects.clone();
        std::thread::Builder::new()
            .name("noxglow-local-player".into())
            .spawn(move || run(receiver, shared))
            .ok();
        Self { sender, effects }
    }

    pub fn set_effects(&self, effects: &EffectsSettings) {
        self.effects.set(effects::config_for(effects));
    }

    pub fn speed(&self) -> f32 {
        self.effects.speed()
    }

    pub fn play(&self, path: PathBuf) -> Result<()> {
        self.send(Command::Play(path))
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

fn run(receiver: Receiver<Command>, effects: Arc<EffectsShared>) {
    let Ok(output) = rodio::DeviceSinkBuilder::open_default_sink() else {
        tracing::warn!("no default audio output available for local playback");
        return;
    };
    let player = Player::connect_new(output.mixer());
    let mut volume = 0.7f32;
    for command in receiver {
        match command {
            Command::Play(path) => {
                player.stop();
                match std::fs::File::open(&path) {
                    Ok(file) => match rodio::Decoder::try_from(file) {
                        Ok(source) => {
                            player.set_volume(volume);
                            player.append(effects::apply(source, effects.clone()));
                            player.play();
                            tracing::info!(path = %path.display(), "local playback started");
                        }
                        Err(error) => tracing::warn!(%error, "cannot decode local track"),
                    },
                    Err(error) => tracing::warn!(%error, "cannot open local track"),
                }
            }
            Command::Pause => player.pause(),
            Command::Resume => player.play(),
            Command::Seek(position_ms) => {
                let _ = player.try_seek(Duration::from_millis(position_ms));
            }
            Command::Stop => player.stop(),
            Command::Volume(value) => {
                volume = value;
                player.set_volume(volume);
            }
            Command::Status(reply) => {
                let status = Status {
                    position_ms: player.get_pos().as_millis() as u64,
                    is_playing: !player.is_paused() && !player.empty(),
                    finished: player.empty(),
                };
                let _ = reply.send(status);
            }
        }
    }
}
