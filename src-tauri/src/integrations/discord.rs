use crate::contract::Track;
use discord_rich_presence::activity::{Activity, Assets};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use std::sync::mpsc::{Receiver, Sender};

pub struct Discord {
    sender: Sender<Option<Track>>,
}

pub fn app_id() -> Option<String> {
    numeric_id(super::keys::pick(
        &super::keys::get().discord_app_id,
        "NOXGLOW_DISCORD_APP_ID",
    ))
}

fn numeric_id(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.is_empty() && value.chars().all(|letter| letter.is_ascii_digit()))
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
    if let Some(url) = track.artwork_url.clone().filter(|url| !url.is_empty()) {
        activity = activity.assets(Assets::new().large_image(url));
    }
    activity
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn track(title: &str, artist: &str, artwork: Option<&str>) -> Track {
        Track {
            id: "ytmusic:abc".into(),
            source: SourceId::Ytmusic,
            title: title.into(),
            artist: artist.into(),
            album: "Album".into(),
            artwork_url: artwork.map(str::to_string),
            duration_ms: 200_000,
            explicit: false,
        }
    }

    fn payload(track: Track) -> serde_json::Value {
        serde_json::to_value(build(&track)).expect("activity")
    }

    #[test]
    fn an_app_id_must_be_all_digits() {
        assert_eq!(
            numeric_id(Some("1234567890".into())).as_deref(),
            Some("1234567890")
        );
    }

    #[test]
    fn anything_else_is_not_an_app_id() {
        assert!(numeric_id(Some("123abc".into())).is_none());
        assert!(numeric_id(Some(" 123".into())).is_none());
        assert!(numeric_id(Some("123 456".into())).is_none());
        assert!(numeric_id(Some("+123".into())).is_none());
        assert!(numeric_id(Some("١٢٣".into())).is_none());
        assert!(numeric_id(Some(String::new())).is_none());
        assert!(numeric_id(None).is_none());
    }

    #[test]
    fn presence_says_what_is_playing_and_that_it_is_listening() {
        let value = payload(track("One More Time", "Daft Punk", None));
        assert_eq!(value["details"], "One More Time");
        assert_eq!(value["state"], "Daft Punk");
        assert_eq!(value["type"], serde_json::json!(2));
        assert!(value.get("assets").is_none());
    }

    #[test]
    fn artwork_becomes_the_large_image() {
        let value = payload(track("Song", "Artist", Some("https://img/x.jpg")));
        assert_eq!(value["assets"]["large_image"], "https://img/x.jpg");
    }

    #[test]
    fn an_empty_artwork_is_not_sent() {
        let value = payload(track("Song", "Artist", Some("")));
        assert!(value.get("assets").is_none());
    }
}
