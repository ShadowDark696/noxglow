use crate::contract::Track;
use discord_rich_presence::activity::{Activity, Assets};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use std::sync::mpsc::{Receiver, Sender};

pub struct Discord {
    sender: Sender<Option<Track>>,
}

pub fn app_id() -> Option<String> {
    super::keys::pick(&super::keys::get().discord_app_id, "NOXGLOW_DISCORD_APP_ID")
        .filter(|value| value.chars().all(|letter| letter.is_ascii_digit()))
}

impl Discord {
    pub fn start() -> Option<Self> {
        let client_id = app_id()?;
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("noxglow-discord".into())
            .spawn(move || run(client_id, receiver))
            .ok()?;
        Some(Self { sender })
    }

    pub fn update(&self, track: Option<Track>) {
        let _ = self.sender.send(track);
    }
}

fn run(client_id: String, receiver: Receiver<Option<Track>>) {
    let mut client = DiscordIpcClient::new(&client_id);
    let mut connected = client.connect().is_ok();
    for track in receiver {
        if !connected {
            connected = client.connect().is_ok();
            if !connected {
                continue;
            }
        }
        let result = match track {
            Some(track) => client.set_activity(build(&track)),
            None => client.clear_activity(),
        };
        if let Err(error) = result {
            tracing::debug!(%error, "discord presence update failed");
            connected = false;
        }
    }
    let _ = client.close();
}

fn build(track: &Track) -> Activity<'static> {
    let mut activity = Activity::new()
        .details(track.title.clone())
        .state(track.artist.clone())
        .activity_type(discord_rich_presence::activity::ActivityType::Listening);
    if let Some(url) = track.artwork_url.clone() {
        activity = activity.assets(Assets::new().large_image(url));
    }
    activity
}
