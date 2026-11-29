use crate::contract::{EdgeColorMode, Palette, Settings, TraySettings, TrayShape};
use image::imageops::FilterType;
use image::RgbaImage;
use std::f32::consts::{PI, TAU};
use std::path::Path;
use tauri::image::Image;

pub const SIDE: u32 = 32;
pub const BEATS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const ART_SIDE: u32 = 128;
const GRID: u32 = 4;
const RESTING_A: Hsb = Hsb {
    hue: 0.74,
    saturation: 0.68,
    brightness: 1.0,
};
const RESTING_B: Hsb = Hsb {
    hue: 0.54,
    saturation: 0.9,
    brightness: 1.0,
};
const HUE_APART: f32 = 3.0 / 24.0;

type Rgb = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hsb {
    hue: f32,
    saturation: f32,
    brightness: f32,
}

pub fn load_artwork(path: &Path) -> Option<RgbaImage> {
    let bytes = std::fs::read(path).ok()?;
    let picture = image::load_from_memory(&bytes).ok()?.into_rgba8();
    Some(image::imageops::resize(
        &picture,
        ART_SIDE,
        ART_SIDE,
        FilterType::Lanczos3,
    ))
}

pub fn ring_colors(settings: &Settings, palette: &Palette) -> (Rgb, Rgb) {
    let edge = &settings.edge;
    let (first, second) = if edge.color_mode == EdgeColorMode::Custom {
        let pick = |index: usize, fallback: &str| {
            hex_to_hsb(
                edge.custom_colors
                    .get(index)
                    .map_or(fallback, String::as_str),
            )
        };
        (pick(0, &palette.primary), pick(1, &palette.accent))
    } else {
        artwork_pair(&palette.primary, &palette.accent)
    };
    let first = hsb_to_rgb(first);
    let second = if edge.two_colors {
        hsb_to_rgb(second)
    } else {
        first
    };
    (first, second)
}

pub fn paint(
    artwork: &RgbaImage,
    colors: (Rgb, Rgb),
    tray: &TraySettings,
    beat: f32,
) -> Image<'static> {
    let side = SIDE as f32;
    let round = tray.shape == TrayShape::Circle;
    let (first, second) = colors;
    let mut pixels = vec![[0.0f32; 4]; (SIDE * SIDE) as usize];
    if tray.ring {
        let glow = side * 0.14 * tray.ring_glow as f32;
        let inset = (glow * 0.6).min(side * 0.1);
        let outer = side - 2.0 * inset;
        let width =
            (outer * (0.06 + 0.12 * tray.ring_thickness as f32) * (1.0 + 0.5 * beat)).max(1.2);
        let inner = Frame::new(inset + width, outer - 2.0 * width, round);
        let ring = Frame::new(inset, outer, round);
        let shadow_alpha = (0.5 + 0.5 * beat).min(1.0);
        let sigma = glow * (1.0 + beat) / 2.0;
        for (index, pixel) in pixels.iter_mut().enumerate() {
            let (x, y) = center_of(index);
            if sigma > 0.0 {
                let spread = 0.5 * erfc(ring.distance(x, y) / (sigma * std::f32::consts::SQRT_2));
                blend(pixel, first, shadow_alpha * spread);
            }
            let sweep = sweep_color(x, y, first, second);
            blend(pixel, sweep, ring.coverage(x, y));
            draw_artwork(pixel, artwork, &inner, index);
        }
    } else {
        let whole = Frame::new(0.0, side, round);
        for (index, pixel) in pixels.iter_mut().enumerate() {
            draw_artwork(pixel, artwork, &whole, index);
        }
    }
    let mut bytes = Vec::with_capacity(pixels.len() * 4);
    for [red, green, blue, alpha] in pixels {
        let unmultiply = |value: f32| {
            if alpha > 0.0 {
                (value / alpha * 255.0).round().clamp(0.0, 255.0) as u8
            } else {
                0
            }
        };
        bytes.extend_from_slice(&[
            unmultiply(red),
            unmultiply(green),
            unmultiply(blue),
            (alpha * 255.0).round() as u8,
        ]);
    }
    Image::new_owned(bytes, SIDE, SIDE)
}

struct Frame {
    origin: f32,
    side: f32,
    radius: f32,
}

impl Frame {
    fn new(origin: f32, side: f32, round: bool) -> Self {
        let side = side.max(0.0);
        let radius = if round { side / 2.0 } else { side * 0.24 };
        Self {
            origin,
            side,
            radius,
        }
    }

    fn distance(&self, x: f32, y: f32) -> f32 {
        let half = self.side / 2.0;
        let center = self.origin + half;
        let reach = half - self.radius;
        let dx = (x - center).abs() - reach;
        let dy = (y - center).abs() - reach;
        let outside = dx.max(0.0).hypot(dy.max(0.0));
        outside + dx.max(dy).min(0.0) - self.radius
    }

    fn coverage(&self, x: f32, y: f32) -> f32 {
        (0.5 - self.distance(x, y)).clamp(0.0, 1.0)
    }
}

fn center_of(index: usize) -> (f32, f32) {
    let column = index as u32 % SIDE;
    let row = index as u32 / SIDE;
    (column as f32 + 0.5, row as f32 + 0.5)
}

fn draw_artwork(pixel: &mut [f32; 4], artwork: &RgbaImage, frame: &Frame, index: usize) {
    let (x, y) = center_of(index);
    let coverage = frame.coverage(x, y);
    if coverage <= 0.0 || frame.side <= 0.0 {
        return;
    }
    let mut sum = [0.0f32; 4];
    for step_y in 0..GRID {
        for step_x in 0..GRID {
            let sample_x = x - 0.5 + (step_x as f32 + 0.5) / GRID as f32;
            let sample_y = y - 0.5 + (step_y as f32 + 0.5) / GRID as f32;
            let u = ((sample_x - frame.origin) / frame.side).clamp(0.0, 0.999);
            let v = ((sample_y - frame.origin) / frame.side).clamp(0.0, 0.999);
            let texel = artwork.get_pixel(
                (u * artwork.width() as f32) as u32,
                (v * artwork.height() as f32) as u32,
            );
            let alpha = texel[3] as f32 / 255.0;
            for channel in 0..3 {
                sum[channel] += texel[channel] as f32 / 255.0 * alpha;
            }
            sum[3] += alpha;
        }
    }
    let count = (GRID * GRID) as f32;
    let alpha = sum[3] / count * coverage;
    if alpha <= 0.0 {
        return;
    }
    let color = [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]];
    blend(pixel, color, alpha);
}

fn blend(pixel: &mut [f32; 4], color: Rgb, alpha: f32) {
    let keep = 1.0 - alpha;
    for channel in 0..3 {
        pixel[channel] = color[channel] * alpha + pixel[channel] * keep;
    }
    pixel[3] = alpha + pixel[3] * keep;
}

fn sweep_color(x: f32, y: f32, first: Rgb, second: Rgb) -> Rgb {
    let middle = SIDE as f32 / 2.0;
    let angle = ((y - middle).atan2(x - middle) + PI / 2.0).rem_euclid(TAU);
    let share = angle / TAU;
    let (from, to, amount) = if share < 0.5 {
        (first, second, share * 2.0)
    } else {
        (second, first, (share - 0.5) * 2.0)
    };
    [0, 1, 2].map(|channel| from[channel] + (to[channel] - from[channel]) * amount)
}

fn erfc(value: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.5 * value.abs());
    let poly = -value * value - 1.265_512_2
        + t * (1.000_023_7
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_204
                                + t * (1.488_516 + t * (-0.822_152_23 + t * 0.170_872_77))))))));
    let result = t * poly.exp();
    if value >= 0.0 {
        result
    } else {
        2.0 - result
    }
}

fn parse_hex(value: &str) -> Rgb {
    let clean = value.trim_start_matches('#');
    if clean.len() < 6 || !clean.is_char_boundary(6) {
        return [0.0, 0.0, 0.0];
    }
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&clean[range], 16).unwrap_or(0) as f32 / 255.0
    };
    [channel(0..2), channel(2..4), channel(4..6)]
}

fn hex_to_hsb(hex: &str) -> Hsb {
    let [red, green, blue] = parse_hex(hex);
    let high = red.max(green).max(blue);
    let chroma = high - red.min(green).min(blue);
    let mut hue = 0.0;
    if chroma > 0.0 {
        hue = if high == red {
            (green - blue) / chroma
        } else if high == green {
            (blue - red) / chroma + 2.0
        } else {
            (red - green) / chroma + 4.0
        };
        hue = (hue / 6.0 + 1.0) % 1.0;
    }
    Hsb {
        hue,
        saturation: if high > 0.0 { chroma / high } else { 0.0 },
        brightness: high,
    }
}

fn hsb_to_rgb(color: Hsb) -> Rgb {
    let sector = color.hue.rem_euclid(1.0) * 6.0;
    let chroma = color.brightness * color.saturation;
    let middle = chroma * (1.0 - ((sector % 2.0) - 1.0).abs());
    let floor = color.brightness - chroma;
    let [red, green, blue] = match sector as u32 {
        0 => [chroma, middle, 0.0],
        1 => [middle, chroma, 0.0],
        2 => [0.0, chroma, middle],
        3 => [0.0, middle, chroma],
        4 => [middle, 0.0, chroma],
        _ => [chroma, 0.0, middle],
    };
    [red + floor, green + floor, blue + floor]
}

fn lit(hex: &str) -> Option<Hsb> {
    let color = hex_to_hsb(hex);
    if color.saturation <= 0.2 || color.brightness <= 0.18 {
        return None;
    }
    Some(Hsb {
        hue: color.hue,
        saturation: color.saturation.clamp(0.55, 1.0),
        brightness: color.brightness.max(0.92),
    })
}

fn artwork_pair(primary: &str, accent: &str) -> (Hsb, Hsb) {
    match (lit(primary), lit(accent)) {
        (None, None) => (RESTING_A, RESTING_B),
        (Some(only), None) | (None, Some(only)) => (only, only),
        (Some(first), Some(second)) => {
            let gap = (first.hue - second.hue).abs();
            if gap.min(1.0 - gap) >= HUE_APART {
                (first, second)
            } else {
                (first, first)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tray() -> TraySettings {
        TraySettings::default()
    }

    fn red_square() -> RgbaImage {
        RgbaImage::from_pixel(ART_SIDE, ART_SIDE, image::Rgba([255, 0, 0, 255]))
    }

    fn pixel(icon: &Image<'_>, x: u32, y: u32) -> [u8; 4] {
        let offset = ((y * SIDE + x) * 4) as usize;
        let rgba = icon.rgba();
        [
            rgba[offset],
            rgba[offset + 1],
            rgba[offset + 2],
            rgba[offset + 3],
        ]
    }

    #[test]
    fn artwork_fills_the_middle_inside_the_ring() {
        let colors = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let icon = paint(&red_square(), colors, &tray(), 0.0);
        assert_eq!(pixel(&icon, 16, 16), [255, 0, 0, 255]);
        let top = pixel(&icon, 16, 3);
        assert!(
            top[1] > 200 && top[0] < 40,
            "ring top should be the first color: {top:?}"
        );
    }

    #[test]
    fn beat_thickens_the_ring() {
        let colors = ([0.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        let calm = paint(&red_square(), colors, &tray(), 0.0);
        let loud = paint(&red_square(), colors, &tray(), 1.0);
        let ring_rows = |icon: &Image<'_>| (0..16).filter(|&y| pixel(icon, 16, y)[1] > 128).count();
        assert!(ring_rows(&loud) > ring_rows(&calm));
    }

    #[test]
    fn circle_leaves_the_corners_clear_without_a_ring() {
        let settings = TraySettings {
            ring: false,
            shape: TrayShape::Circle,
            ..tray()
        };
        let icon = paint(&red_square(), ([1.0; 3], [1.0; 3]), &settings, 0.0);
        assert_eq!(pixel(&icon, 0, 0)[3], 0);
        assert_eq!(pixel(&icon, 16, 16), [255, 0, 0, 255]);
    }

    #[test]
    fn grey_artwork_falls_back_to_resting_colors() {
        assert_eq!(artwork_pair("#808080", "#202020"), (RESTING_A, RESTING_B));
    }
}
