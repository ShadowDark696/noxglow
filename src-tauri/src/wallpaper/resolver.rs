use crate::contract::{SourceId, Track, WallpaperKind, WallpaperMedia};
use crate::sources::{apple_video, youtube_video};

const EMBED_OVERSCAN: f64 = 1.25;
use crate::state::AppState;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

static CHOSEN: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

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
    if let Some(media) = youtube(state, track).await {
        return Some(media);
    }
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
    let own = video_id(track).filter(|_| track.source != SourceId::Ytmusic);
    let id = match own {
        Some(id) => id,
        None => {
            let key = format!("{}|{}", track.title, track.artist).to_lowercase();
            let known = CHOSEN
                .lock()
                .ok()
                .and_then(|chosen| chosen.get(&key).cloned());
            match known {
                Some(id) => id,
                None => {
                    let id = youtube_video::search_id(&state.http, track).await?;
                    if let Ok(mut chosen) = CHOSEN.lock() {
                        chosen.insert(key, id.clone());
                    }
                    id
                }
            }
        }
    };
    if is_pillarboxed(&state.http, &id).await {
        tracing::info!(id, "music video is a still cover, using artwork");
        return None;
    }
    let zoom = letterbox_zoom(&state.http, &id).await;
    if let Some(url) = super::proxy::embed(&id, zoom) {
        tracing::info!(id, zoom, "music video embedded");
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

async fn is_pillarboxed(client: &reqwest::Client, id: &str) -> bool {
    let url = format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg");
    let Ok(response) = client.get(url).send().await else {
        return false;
    };
    let Ok(bytes) = response.bytes().await else {
        return false;
    };
    let Ok(picture) = image::load_from_memory(&bytes) else {
        return false;
    };
    has_side_bars(&picture.to_luma8())
}

async fn letterbox_zoom(client: &reqwest::Client, id: &str) -> f64 {
    let mut bar: Option<u32> = None;
    for frame in 1..=3 {
        let url = format!("https://i.ytimg.com/vi/{id}/hq{frame}.jpg");
        let Ok(response) = client.get(url).send().await else {
            continue;
        };
        let Ok(bytes) = response.bytes().await else {
            continue;
        };
        let Ok(picture) = image::load_from_memory(&bytes) else {
            continue;
        };
        let rows = dark_rows(&picture.to_luma8());
        bar = Some(bar.map_or(rows, |known| known.min(rows)));
    }
    bar.map_or(1.0, |rows| zoom_for_rows(rows, 480, 360))
}

fn dark_rows(gray: &image::GrayImage) -> u32 {
    let (width, height) = gray.dimensions();
    let dark = |y: u32| -> bool {
        let total: u64 = (0..width).map(|x| gray.get_pixel(x, y)[0] as u64).sum();
        total / width.max(1) as u64 <= 12
    };
    let top = (0..height / 2).take_while(|&y| dark(y)).count() as u32;
    let bottom = (0..height / 2)
        .take_while(|&y| dark(height - 1 - y))
        .count() as u32;
    top.min(bottom)
}

fn zoom_for_rows(bar: u32, width: u32, height: u32) -> f64 {
    let video = width as f64 * 9.0 / 16.0;
    let content = ((height as f64 - 2.0 * bar as f64) / video).clamp(0.1, 1.0);
    (1.03 / (EMBED_OVERSCAN * content)).clamp(1.0, 1.6)
}

fn has_side_bars(gray: &image::GrayImage) -> bool {
    let (width, height) = gray.dimensions();
    if width < 100 || height < 100 {
        return false;
    }
    let band_top = height / 8;
    let band_bottom = height - height / 8;
    let side = width * 12 / 100;
    let mean = |from: u32, to: u32| -> f64 {
        let mut total = 0u64;
        let mut count = 0u64;
        for y in band_top..band_bottom {
            for x in from..to {
                total += gray.get_pixel(x, y)[0] as u64;
                count += 1;
            }
        }
        total as f64 / count.max(1) as f64
    };
    let left = mean(0, side);
    let right = mean(width - side, width);
    let center = mean(width * 35 / 100, width * 65 / 100);
    left < 14.0 && right < 14.0 && center > 30.0
}

#[cfg(test)]
mod tests {
    use super::{has_side_bars, zoom_for_rows};

    #[test]
    fn zooms_past_cinema_bars() {
        let zoom = zoom_for_rows(79, 480, 360);
        assert!(zoom > 1.05 && zoom < 1.15, "{zoom}");
        assert_eq!(zoom_for_rows(45, 480, 360), 1.0);
    }

    #[test]
    fn spots_black_side_bars() {
        let mut picture = image::GrayImage::new(480, 360);
        for (x, _, pixel) in picture.enumerate_pixels_mut() {
            pixel[0] = if (120..360).contains(&x) { 160 } else { 4 };
        }
        assert!(has_side_bars(&picture));
        let full = image::GrayImage::from_pixel(480, 360, image::Luma([120]));
        assert!(!has_side_bars(&full));
    }
}
