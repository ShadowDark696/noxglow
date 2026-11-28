use crate::contract::{Sticker, StickerSpot};
use crate::error::{AppError, Result};
use image::imageops::FilterType;
use image::{Rgba, RgbaImage};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const MAX_SIDE: u32 = 768;
const ALPHA_FLOOR: u8 = 12;
const EDGE_ALPHA: u8 = 20;
const EDGE_FEATHER: u8 = 150;
const ISLAND_SHARE: usize = 2_000;
const MIN_ISLAND: usize = 24;
const HOLE_SHARE: usize = 4_000;
const MIN_HOLE: usize = 12;
const INDEX: &str = "stickers.json";

#[derive(Debug, Clone, Copy)]
struct Background {
    color: [i16; 3],
    tolerance: [i16; 3],
}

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
    let background = background_of(&canvas);
    clear_background(&mut canvas, background);
    clean_islands(&mut canvas);
    fill_holes(&mut canvas);
    feather_edge(&mut canvas);
    Ok(trim(canvas))
}

fn background_of(image: &RgbaImage) -> Background {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Background {
            color: [0; 3],
            tolerance: [24; 3],
        };
    }
    let step = if width.max(height) > 512 { 2 } else { 1 };
    let mut samples: [Vec<i16>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut take = |x: u32, y: u32| {
        let pixel = image.get_pixel(x.min(width - 1), y.min(height - 1));
        if pixel[3] > ALPHA_FLOOR {
            for channel in 0..3 {
                samples[channel].push(pixel[channel] as i16);
            }
        }
    };
    for x in (0..width).step_by(step as usize) {
        take(x, 0);
        take(x, height - 1);
    }
    for y in (0..height).step_by(step as usize) {
        take(0, y);
        take(width - 1, y);
    }
    let mut color = [0i16; 3];
    let mut tolerance = [24i16; 3];
    for channel in 0..3 {
        let values = &mut samples[channel];
        if values.is_empty() {
            continue;
        }
        values.sort_unstable();
        let median = values[values.len() / 2];
        let deviation = values
            .iter()
            .map(|value| (value - median).abs() as f32)
            .sum::<f32>()
            / values.len() as f32;
        color[channel] = median;
        tolerance[channel] = (deviation * 3.0 + 14.0).clamp(20.0, 80.0) as i16;
    }
    Background { color, tolerance }
}

fn clear_background(image: &mut RgbaImage, background: Background) {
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
        for (nx, ny) in neighbours(x, y) {
            if nx < width && ny < height {
                push_edge(image, &mut seen, &mut queue, nx, ny, background);
            }
        }
    }
}

fn neighbours(x: u32, y: u32) -> [(u32, u32); 4] {
    [
        (x.wrapping_sub(1), y),
        (x + 1, y),
        (x, y.wrapping_sub(1)),
        (x, y + 1),
    ]
}

fn push_edge(
    image: &RgbaImage,
    seen: &mut [bool],
    queue: &mut VecDeque<u32>,
    x: u32,
    y: u32,
    background: Background,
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

fn matches_background(pixel: &Rgba<u8>, background: Background) -> bool {
    if pixel[3] <= ALPHA_FLOOR {
        return true;
    }
    (0..3).all(|channel| {
        (pixel[channel] as i16 - background.color[channel]).abs() <= background.tolerance[channel]
    })
}

fn components(image: &RgbaImage, solid: bool) -> Vec<(Vec<u32>, bool)> {
    let (width, height) = image.dimensions();
    let total = width as usize * height as usize;
    let mut seen = vec![false; total];
    let mut found = Vec::new();
    for start in 0..total {
        if seen[start] {
            continue;
        }
        let pixel = image.get_pixel(start as u32 % width, start as u32 / width);
        let matches = if solid {
            pixel[3] > EDGE_ALPHA
        } else {
            pixel[3] <= EDGE_ALPHA
        };
        if !matches {
            seen[start] = true;
            continue;
        }
        let mut queue = VecDeque::from([start as u32]);
        let mut region = Vec::new();
        let mut touches_border = false;
        seen[start] = true;
        while let Some(index) = queue.pop_front() {
            let x = index % width;
            let y = index / width;
            region.push(index);
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                touches_border = true;
            }
            for (nx, ny) in neighbours(x, y) {
                if nx >= width || ny >= height {
                    continue;
                }
                let neighbour = (ny * width + nx) as usize;
                if seen[neighbour] {
                    continue;
                }
                let pixel = image.get_pixel(nx, ny);
                let matches = if solid {
                    pixel[3] > EDGE_ALPHA
                } else {
                    pixel[3] <= EDGE_ALPHA
                };
                seen[neighbour] = true;
                if matches {
                    queue.push_back(neighbour as u32);
                }
            }
        }
        found.push((region, touches_border));
    }
    found
}

fn clean_islands(image: &mut RgbaImage) {
    let regions = components(image, true);
    if regions.len() < 2 {
        return;
    }
    let total: usize = regions.iter().map(|(region, _)| region.len()).sum();
    let min_area = (total / ISLAND_SHARE).max(MIN_ISLAND);
    let largest = regions
        .iter()
        .enumerate()
        .max_by_key(|(_, (region, _))| region.len())
        .map(|(index, _)| index);
    for (index, (region, _)) in regions.iter().enumerate() {
        if Some(index) == largest || region.len() >= min_area {
            continue;
        }
        for pixel in region {
            image.get_pixel_mut(pixel % image.width(), pixel / image.width())[3] = 0;
        }
    }
}

fn fill_holes(image: &mut RgbaImage) {
    let (width, height) = image.dimensions();
    let regions = components(image, false);
    let max_hole = ((width as usize * height as usize) / HOLE_SHARE).max(MIN_HOLE);
    let mut sum = [0u64; 3];
    let mut count = 0u64;
    for y in 0..height {
        for x in 0..width {
            let pixel = image.get_pixel(x, y);
            if pixel[3] > EDGE_ALPHA {
                for channel in 0..3 {
                    sum[channel] += pixel[channel] as u64;
                }
                count += 1;
            }
        }
    }
    if count == 0 {
        return;
    }
    let fill = Rgba([
        (sum[0] / count) as u8,
        (sum[1] / count) as u8,
        (sum[2] / count) as u8,
        255,
    ]);
    for (region, touches_border) in regions {
        if touches_border || region.len() > max_hole {
            continue;
        }
        for pixel in region {
            *image.get_pixel_mut(pixel % width, pixel / width) = fill;
        }
    }
}

fn feather_edge(image: &mut RgbaImage) {
    let (width, height) = image.dimensions();
    let alpha: Vec<u8> = image.pixels().map(|pixel| pixel[3]).collect();
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if alpha[index] <= EDGE_ALPHA {
                continue;
            }
            let touches_clear = neighbours(x, y).iter().any(|(nx, ny)| {
                nx >= &width || ny >= &height || alpha[(ny * width + nx) as usize] <= EDGE_ALPHA
            });
            if touches_clear {
                image.get_pixel_mut(x, y)[3] = EDGE_FEATHER;
            }
        }
    }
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

    fn subject(width: u32, height: u32) -> RgbaImage {
        let mut image = RgbaImage::from_pixel(width, height, Rgba([250, 250, 250, 255]));
        for y in height / 4..height * 3 / 4 {
            for x in width / 4..width * 3 / 4 {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
        image
    }

    #[test]
    fn background_becomes_transparent() {
        let mut image = subject(40, 40);
        let background = background_of(&image);
        clear_background(&mut image, background);
        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(image.get_pixel(20, 20)[3], 255);
    }

    #[test]
    fn a_gradient_background_is_removed_too() {
        let mut image = RgbaImage::new(40, 40);
        for y in 0..40 {
            let shade = 250 - (y as f32 * 0.9) as u8;
            for x in 0..40 {
                image.put_pixel(x, y, Rgba([shade, shade, shade, 255]));
            }
        }
        for y in 15..25 {
            for x in 15..25 {
                image.put_pixel(x, y, Rgba([20, 90, 200, 255]));
            }
        }
        let background = background_of(&image);
        clear_background(&mut image, background);
        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(image.get_pixel(0, 39)[3], 0);
        assert!(image.get_pixel(20, 20)[3] > 100);
    }

    #[test]
    fn tiny_islands_are_swept_away() {
        let mut image = subject(64, 64);
        for y in 2..5 {
            for x in 2..5 {
                image.put_pixel(x, y, Rgba([200, 30, 40, 255]));
            }
        }
        let background = background_of(&image);
        clear_background(&mut image, background);
        clean_islands(&mut image);
        assert_eq!(image.get_pixel(3, 3)[3], 0);
        assert_eq!(image.get_pixel(32, 32)[3], 255);
    }

    #[test]
    fn small_holes_are_filled() {
        let mut image = subject(64, 64);
        for y in 31..34 {
            for x in 31..34 {
                image.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
        fill_holes(&mut image);
        assert_eq!(image.get_pixel(32, 32)[3], 255);
    }

    #[test]
    fn the_edge_is_feathered() {
        let mut image = subject(40, 40);
        let background = background_of(&image);
        clear_background(&mut image, background);
        feather_edge(&mut image);
        let edge = image.get_pixel(10, 20)[3];
        assert!((EDGE_ALPHA..255).contains(&edge), "edge alpha was {edge}");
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
