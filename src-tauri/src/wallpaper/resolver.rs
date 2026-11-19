use crate::art::cache;
use crate::contract::{SourceId, Track, WallpaperKind, WallpaperMedia};
use std::path::Path;
use tauri::AppHandle;

pub fn video(track: &Track) -> Option<WallpaperMedia> {
    let video_id = match track.source {
        SourceId::Ytmusic => track
            .id
            .trim_start_matches("ytmusic:")
            .trim_start_matches("youtube:"),
        SourceId::Auto => track.id.strip_prefix("youtube:").unwrap_or_default(),
        _ => "",
    };
    if video_id.is_empty() || video_id.len() > 20 {
        return None;
    }
    Some(WallpaperMedia {
        kind: WallpaperKind::Video,
        url: format!(
            "https://www.youtube.com/embed/{video_id}?autoplay=1&mute=1&loop=1&playlist={video_id}&controls=0&modestbranding=1&playsinline=1"
        ),
    })
}

pub fn image(app: &AppHandle, track: &Track, artwork: Option<&Path>) -> Option<WallpaperMedia> {
    if let Some(path) = artwork {
        if let Some(url) = cache::asset_url(app, path) {
            return Some(WallpaperMedia {
                kind: WallpaperKind::Image,
                url,
            });
        }
    }
    track.artwork_url.as_ref().map(|url| WallpaperMedia {
        kind: WallpaperKind::Image,
        url: url.clone(),
    })
}
