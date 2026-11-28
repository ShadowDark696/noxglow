use crate::contract::{Sticker, StickerSpot};
use crate::error::{AppError, Result};
use image::imageops::FilterType;
use image::{Rgba, RgbaImage};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const MAX_SIDE: u32 = 768;
const TOLERANCE: i16 = 42;
const ALPHA_FLOOR: u8 = 12;
const EDGE_ALPHA: u8 = 20;
const INDEX: &str = "stickers.json";

pub fn folder(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_local_data_dir()?.join("stickers");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn list(app: &AppHandle) -> Result<Vec<Sticker>> {
    let dir = folder(app)?;
    let Ok(raw) = std::fs::read_to_string(dir.join(INDEX)) else {
        return Ok(Vec::new());
    };
    let Ok(items) = serde_json::from_str::<Vec<Sticker>>(raw.trim_start_matches('\u{feff}')) else {
        return Ok(Vec::new());
    };
    Ok(items
        .into_iter()
        .filter(|sticker| dir.join(&sticker.file).is_file())
        .collect())
}

fn save(app: &AppHandle, items: &[Sticker]) -> Result<()> {
    let dir = folder(app)?;
    let temporary = dir.join("stickers.json.tmp");
    std::fs::write(&temporary, serde_json::to_string(items)?)?;
    std::fs::rename(temporary, dir.join(INDEX))?;
    Ok(())
}

pub fn add(app: &AppHandle, source: &Path, spot: StickerSpot) -> Result<Sticker> {
    let bytes = std::fs::read(source)?;
    let cut = cutout(&bytes)?;
    let id = uuid::Uuid::new_v4().to_string();
    let file = format!("{}.png", &id[..13]);
    let dir = folder(app)?;
    cut.save_with_format(dir.join(&file), image::ImageFormat::Png)?;
    let aspect = cut.width() as f32 / cut.height().max(1) as f32;
    let sticker = Sticker::placed(spot, id, file, aspect);
    let mut items = list(app)?;
    items.push(sticker.clone());
    save(app, &items)?;
    tracing::info!(id = %sticker.id, spot = ?sticker.spot, "sticker added");
    Ok(sticker)
}

pub fn update(app: &AppHandle, sticker: Sticker) -> Result<Vec<Sticker>> {
    let mut items = list(app)?;
    let Some(slot) = items.iter_mut().find(|item| item.id == sticker.id) else {
        return Err(AppError::Message("sticker not found".into()));
    };
    if slot.file != sticker.file {
        return Err(AppError::Message("sticker file cannot change".into()));
    }
    *slot = sticker;
    save(app, &items)?;
    Ok(items)
}

pub fn remove(app: &AppHandle, id: &str) -> Result<Vec<Sticker>> {
    let mut items = list(app)?;
    let Some(slot) = items.iter().position(|item| item.id == id) else {
        return Err(AppError::Message("sticker not found".into()));
    };
    let removed = items.remove(slot);
    let dir = folder(app)?;
    let _ = std::fs::remove_file(dir.join(&removed.file));
    save(app, &items)?;
    Ok(items)
}

pub fn clear(app: &AppHandle) -> Result<Vec<Sticker>> {
    let dir = folder(app)?;
    for sticker in list(app)? {
        let _ = std::fs::remove_file(dir.join(&sticker.file));
    }
    save(app, &[])?;
    Ok(Vec::new())
}

pub fn asset_url(app: &AppHandle, id: &str) -> Option<String> {
    let sticker = list(app)
        .ok()?
        .into_iter()
        .find(|sticker| sticker.id == id)?;
    let path = folder(app).ok()?.join(sticker.file);
    crate::art::cache::asset_url(&path)
}

pub fn cut_file(app: &AppHandle, source: &Path) -> Result<PathBuf> {
    if !source.is_file() {
        return Err(AppError::InvalidInput("sticker image not found".into()));
    }
    let metadata = std::fs::metadata(source)?;
    let stamp = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|value| value.as_millis())
        .unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(source.to_string_lossy().as_bytes());
    hasher.update(b"|");
    hasher.update(metadata.len().to_le_bytes());
    hasher.update(stamp.to_le_bytes());
    let digest = hex::encode(hasher.finalize());
    let dir = app.path().app_cache_dir()?.join("sticker-cuts");
    std::fs::create_dir_all(&dir)?;
    let target = dir.join(format!("{}.png", &digest[..32]));
    if target.is_file() {
        return Ok(target);
    }
    let bytes = std::fs::read(source)?;
    let cut = cutout(&bytes)
        .map_err(|error| AppError::Message(format!("could not cut the sticker: {error}")))?;
    cut.save_with_format(&target, image::ImageFormat::Png)?;
    Ok(target)
}

fn cutout(bytes: &[u8]) -> Result<RgbaImage> {
    let decoded = image::load_from_memory(bytes)?.to_rgba8();
    let longest = decoded.width().max(decoded.height()).max(1);
    let mut canvas = if longest > MAX_SIDE {
        let scale = MAX_SIDE as f32 / longest as f32;
        let width = ((decoded.width() as f32 * scale).round() as u32).max(1);
        let height = ((decoded.height() as f32 * scale).round() as u32).max(1);
        image::imageops::resize(&decoded, width, height, FilterType::Lanczos3)
    } else {
        decoded
    };
    clear_background(&mut canvas);
    Ok(trim(canvas))
}

fn clear_background(image: &mut RgbaImage) {
    let background = corner_color(image);
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return;
    }
    let mut seen = vec![false; width as usize * height as usize];
    let mut queue = VecDeque::new();
    for x in 0..width {
        push_edge(image, &mut seen, &mut queue, x, 0, background);
        push_edge(image, &mut seen, &mut queue, x, height - 1, background);
    }
    for y in 0..height {
        push_edge(image, &mut seen, &mut queue, 0, y, background);
        push_edge(image, &mut seen, &mut queue, width - 1, y, background);
    }
    while let Some(index) = queue.pop_front() {
        let x = index % width;
        let y = index / width;
        image.get_pixel_mut(x, y)[3] = 0;
        let neighbours = [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ];
        for (nx, ny) in neighbours {
            if nx < width && ny < height {
                push_edge(image, &mut seen, &mut queue, nx, ny, background);
            }
        }
    }
}

fn push_edge(
    image: &RgbaImage,
    seen: &mut [bool],
    queue: &mut VecDeque<u32>,
    x: u32,
    y: u32,
    background: [i16; 3],
) {
    let index = (y * image.width() + x) as usize;
    if seen[index] {
        return;
    }
    seen[index] = true;
    if matches_background(image.get_pixel(x, y), background) {
        queue.push_back(index as u32);
    }
}

fn matches_background(pixel: &Rgba<u8>, background: [i16; 3]) -> bool {
    if pixel[3] <= ALPHA_FLOOR {
        return true;
    }
    (0..3).all(|channel| (pixel[channel] as i16 - background[channel]).abs() <= TOLERANCE)
}

fn corner_color(image: &RgbaImage) -> [i16; 3] {
    let width = image.width().saturating_sub(1);
    let height = image.height().saturating_sub(1);
    let corners = [(0, 0), (width, 0), (0, height), (width, height)];
    let mut sum = [0i32; 3];
    for (x, y) in corners {
        let pixel = image.get_pixel(x, y);
        for channel in 0..3 {
            sum[channel] += pixel[channel] as i32;
        }
    }
    [
        (sum[0] / 4) as i16,
        (sum[1] / 4) as i16,
        (sum[2] / 4) as i16,
    ]
}

fn trim(image: RgbaImage) -> RgbaImage {
    let (width, height) = image.dimensions();
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0;
    let mut max_y = 0;
    let mut found = false;
    for y in 0..height {
        for x in 0..width {
            if image.get_pixel(x, y)[3] > EDGE_ALPHA {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if !found {
        return image;
    }
    image::imageops::crop_imm(&image, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1).to_image()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn cover() -> Vec<u8> {
        let mut image = RgbaImage::from_pixel(40, 40, Rgba([250, 250, 250, 255]));
        for y in 10..30 {
            for x in 10..30 {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
        let mut bytes = Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("png encode");
        bytes.into_inner()
    }

    #[test]
    fn background_becomes_transparent() {
        let mut image = RgbaImage::from_pixel(40, 40, Rgba([250, 250, 250, 255]));
        for y in 10..30 {
            for x in 10..30 {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
        clear_background(&mut image);
        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(image.get_pixel(20, 20)[3], 255);
    }

    #[test]
    fn subject_keeps_its_alpha() {
        let cut = cutout(&cover()).expect("cutout");
        let center = cut.get_pixel(cut.width() / 2, cut.height() / 2);
        assert_eq!(center[3], 255);
    }

    #[test]
    fn result_is_trimmed_to_the_subject() {
        let cut = cutout(&cover()).expect("cutout");
        assert!(cut.width() <= 24);
        assert!(cut.height() <= 24);
    }

    #[test]
    fn corrupt_image_is_a_typed_error() {
        let error = cutout(b"definitely not a png").expect_err("corrupt image");
        assert_eq!(error.code(), "image");
    }
}
