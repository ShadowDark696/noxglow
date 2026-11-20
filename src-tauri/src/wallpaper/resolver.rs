use crate::contract::{SourceId, Track, WallpaperKind, WallpaperMedia};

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
