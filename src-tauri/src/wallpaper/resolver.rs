use crate::contract::{SourceId, Track, WallpaperKind, WallpaperMedia};
use crate::sources::{apple_video, youtube_video};
use crate::state::AppState;

pub fn video_id(track: &Track) -> Option<String> {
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
    Some(video_id.to_string())
}

fn video_media(url: String) -> WallpaperMedia {
    WallpaperMedia {
        kind: WallpaperKind::Video,
        url,
    }
}

async fn motion_media(
    state: &AppState,
    master: Option<String>,
    kind: &str,
) -> Option<WallpaperMedia> {
    let path = super::motion::download(&state.http, &master?, super::proxy::file_dir()?).await?;
    tracing::info!(kind, "apple motion artwork");
    Some(video_media(super::proxy::file_url(&path)?))
}

pub async fn video(state: &AppState, track: &Track) -> Option<WallpaperMedia> {
    let Some(found) = apple_video::find(&state.http, track).await else {
        return youtube(state, track).await;
    };
    if let Some(url) = found.own_video {
        tracing::info!(url, "apple music video");
        return Some(video_media(url));
    }
    if let Some(id) = found.album_id.as_deref() {
        let master = super::motion::album(&state.http, id).await;
        if let Some(media) = motion_media(state, master, "album").await {
            return Some(media);
        }
    }
    if let Some(media) = youtube(state, track).await {
        return Some(media);
    }
    if let Some(id) = found.artist_id.as_deref() {
        let master = super::motion::artist(&state.http, id).await;
        if let Some(media) = motion_media(state, master, "artist").await {
            return Some(media);
        }
    }
    if let Some(url) = found.artist_video {
        tracing::info!(url, "apple artist video");
        return Some(video_media(url));
    }
    None
}

async fn youtube(state: &AppState, track: &Track) -> Option<WallpaperMedia> {
    let id = match video_id(track) {
        Some(id) => id,
        None => match crate::sources::ytmusic_video_id(state, track).await {
            Some(id) => {
                let url = super::proxy::embed(&id)?;
                tracing::info!(id, "song art track embedded");
                return Some(WallpaperMedia {
                    kind: WallpaperKind::Video,
                    url: format!("{url}&fill=1"),
                });
            }
            None => youtube_video::search_id(&state.http, track).await?,
        },
    };
    if let Some(url) = super::proxy::embed(&id) {
        tracing::info!(id, "music video embedded");
        return Some(WallpaperMedia {
            kind: WallpaperKind::Video,
            url,
        });
    }
    let upstream = youtube_video::stream_url(&state.http, &id).await?;
    let url = super::proxy::wrap(&upstream)?;
    tracing::info!(id, "music video resolved");
    Some(WallpaperMedia {
        kind: WallpaperKind::Video,
        url,
    })
}
