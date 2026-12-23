use crate::contract::{SourceId, Track, WallpaperKind, WallpaperMedia};
use crate::sources::{apple_video, youtube_video};

use crate::state::AppState;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const EMBED_OVERSCAN: f64 = 1.25;
pub const MIN_ZOOM: f64 = 0.864;
pub const MAX_ZOOM: f64 = 1.6;
const STILL_DIFFERENCE: f64 = 3.0;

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

pub async fn other_clip(state: &AppState, track: &Track) -> Option<WallpaperMedia> {
    let key = chosen_key(track);
    let current = CHOSEN
        .lock()
        .ok()
        .and_then(|chosen| chosen.get(&key).cloned());
    let clips: Vec<String> = crate::sources::youtube_video::artist_clips(&state.http, track)
        .await
        .into_iter()
        .filter(|id| Some(id) != current.as_ref())
        .collect();
    if clips.is_empty() {
        return None;
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos() as usize)
        .unwrap_or_default();
    let start = seed % clips.len();
    for offset in 0..clips.len() {
        let id = &clips[(start + offset) % clips.len()];
        if let Some(media) = media_for(state, id).await {
            if let Ok(mut chosen) = CHOSEN.lock() {
                chosen.insert(key, id.clone());
            }
            return Some(media);
        }
    }
    None
}

async fn youtube(state: &AppState, track: &Track) -> Option<WallpaperMedia> {
    if let Some(id) = video_id(track) {
        if let Some(media) = media_for(state, &id).await {
            return Some(media);
        }
        if track.source != SourceId::Ytmusic {
            return None;
        }
        tracing::info!(id, "own video is a still cover, searching for the clip");
    }
    let key = chosen_key(track);
    let known = CHOSEN
        .lock()
        .ok()
        .and_then(|chosen| chosen.get(&key).cloned());
    let id = match known {
        Some(id) => id,
        None => {
            let song = crate::lyrics::providers::as_song(track);
            let id = youtube_video::search_id(&state.http, &song).await?;
            if let Ok(mut chosen) = CHOSEN.lock() {
                chosen.insert(key, id.clone());
            }
            id
        }
    };
    media_for(state, &id).await
}

fn chosen_key(track: &Track) -> String {
    format!("{}|{}", track.title, track.artist).to_lowercase()
}

async fn media_for(state: &AppState, id: &str) -> Option<WallpaperMedia> {
    let id = id.to_string();
    let found = frames(&state.http, &id).await;
    if is_still_cover(&found) {
        tracing::info!(id, "music video is a still cover, using artwork");
        return None;
    }
    let zoom = embed_zoom(&found);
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

async fn frames(client: &reqwest::Client, id: &str) -> Vec<image::GrayImage> {
    let mut found = Vec::new();
    for frame in 1..=3 {
        let url = format!("https://i.ytimg.com/vi/{id}/hq{frame}.jpg");
        let Ok(response) = client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
        else {
            continue;
        };
        let Ok(bytes) = response.bytes().await else {
            continue;
        };
        if let Ok(picture) = image::load_from_memory(&bytes) {
            if picture.width() >= 100 && picture.height() >= 100 {
                found.push(picture.to_luma8());
            }
        }
    }
    found
}

fn is_still_cover(found: &[image::GrayImage]) -> bool {
    match found {
        [] => false,
        [only] => has_side_bars(only),
        [first, rest @ ..] => rest
            .iter()
            .all(|frame| frame_difference(first, frame) < STILL_DIFFERENCE),
    }
}

fn frame_difference(first: &image::GrayImage, second: &image::GrayImage) -> f64 {
    if first.dimensions() != second.dimensions() {
        return f64::MAX;
    }
    let (width, height) = first.dimensions();
    let mut total = 0u64;
    let mut count = 0u64;
    for y in height / 8..height - height / 8 {
        for x in width / 4..width * 3 / 4 {
            total += first.get_pixel(x, y)[0].abs_diff(second.get_pixel(x, y)[0]) as u64;
            count += 1;
        }
    }
    total as f64 / count.max(1) as f64
}

fn embed_zoom(found: &[image::GrayImage]) -> f64 {
    let Some((width, height)) = found.first().map(image::GrayImage::dimensions) else {
        return 1.0;
    };
    let rows = found.iter().map(dark_rows).min().unwrap_or(0);
    let columns = found.iter().map(dark_columns).min().unwrap_or(0);
    zoom_for_rows(rows, width, height).max(zoom_for_columns(columns, width))
}

fn dark_columns(gray: &image::GrayImage) -> u32 {
    let (width, height) = gray.dimensions();
    let top = height / 8;
    let bottom = height - height / 8;
    let dark = |x: u32| -> bool {
        let total: u64 = (top..bottom).map(|y| gray.get_pixel(x, y)[0] as u64).sum();
        total / (bottom - top).max(1) as u64 <= 12
    };
    let left = (0..width / 2).take_while(|&x| dark(x)).count() as u32;
    let right = (0..width / 2).take_while(|&x| dark(width - 1 - x)).count() as u32;
    left.min(right)
}

fn zoom_for_columns(bar: u32, width: u32) -> f64 {
    let content = ((width as f64 - 2.0 * bar as f64) / width as f64).clamp(0.1, 1.0);
    (1.03 / (EMBED_OVERSCAN * content)).clamp(MIN_ZOOM, MAX_ZOOM)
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
    let shape = ((height as f64 - 2.0 * bar as f64) / video).max(0.1);
    let content = shape.min(1.0 / shape);
    (1.03 / (EMBED_OVERSCAN * content)).clamp(MIN_ZOOM, MAX_ZOOM)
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
    use super::{embed_zoom, has_side_bars, is_still_cover, zoom_for_rows, MIN_ZOOM};

    fn pillarboxed(shade: u8) -> image::GrayImage {
        let mut picture = image::GrayImage::new(480, 360);
        for (x, y, pixel) in picture.enumerate_pixels_mut() {
            pixel[0] = if (60..420).contains(&x) {
                shade.wrapping_add(((x * 7 + y * 13) % 90) as u8)
            } else {
                4
            };
        }
        picture
    }

    #[test]
    fn a_moving_four_by_three_clip_is_not_a_still_cover() {
        let clip = [pillarboxed(10), pillarboxed(80), pillarboxed(150)];
        assert!(!is_still_cover(&clip));
        let zoom = embed_zoom(&clip);
        assert!(zoom > 1.05 && zoom < 1.15, "{zoom}");
    }

    #[test]
    fn identical_frames_are_a_still_cover() {
        let cover = [pillarboxed(40), pillarboxed(40), pillarboxed(40)];
        assert!(is_still_cover(&cover));
        assert!(is_still_cover(&[pillarboxed(40)]));
        assert!(!is_still_cover(&[]));
    }

    #[test]
    fn zooms_past_cinema_bars() {
        let zoom = zoom_for_rows(79, 480, 360);
        assert!(zoom > 1.05 && zoom < 1.15, "{zoom}");
        assert_eq!(zoom_for_rows(45, 480, 360), MIN_ZOOM);
    }

    #[test]
    fn zooms_past_the_sides_of_an_old_clip() {
        let square = zoom_for_rows(0, 480, 360);
        assert!(square > 1.05 && square < 1.15, "{square}");
        let wider = zoom_for_rows(20, 480, 360);
        assert!(wider > MIN_ZOOM && wider < square, "{wider}");
    }

    #[test]
    fn one_dark_frame_does_not_hide_the_shape() {
        let bright = image::GrayImage::from_pixel(480, 360, image::Luma([120]));
        let dark = image::GrayImage::from_pixel(480, 360, image::Luma([0]));
        let alone = embed_zoom(std::slice::from_ref(&bright));
        assert_eq!(embed_zoom(&[dark, bright]), alone);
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

    #[test]
    fn a_watch_page_keeps_its_own_video() {
        let track = crate::contract::Track {
            id: "ytmusic:aAkMkVFwAoo".to_string(),
            source: crate::contract::SourceId::Ytmusic,
            title:
                "Mariah Carey - All I Want for Christmas Is You (Make My Wish Come True Edition)"
                    .to_string(),
            artist: "MariahCareyVEVO".to_string(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 241_000,
            explicit: false,
        };
        assert_eq!(super::video_id(&track).as_deref(), Some("aAkMkVFwAoo"));
        let song = crate::lyrics::providers::as_song(&track);
        assert_eq!(song.artist, "Mariah Carey");
        assert!(song.title.starts_with("All I Want for Christmas Is You"));
    }
}
