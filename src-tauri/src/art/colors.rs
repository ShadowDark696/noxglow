use image::RgbaImage;

const SAMPLE_STRIDE: u32 = 3;
const MIN_ACCENT_LUMINANCE: f64 = 0.5;

#[derive(Clone, Copy, Debug)]
struct Pixel {
    channels: [u8; 3],
}

impl Pixel {
    fn luminance(self) -> f64 {
        let linear = |value: u8| {
            let channel = f64::from(value) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.channels[0])
            + 0.7152 * linear(self.channels[1])
            + 0.0722 * linear(self.channels[2])
    }

    fn hex(self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}",
            self.channels[0], self.channels[1], self.channels[2]
        )
    }
}

fn sample(image: &RgbaImage) -> Vec<Pixel> {
    let mut pixels = Vec::new();
    let mut y = 0;
    while y < image.height() {
        let mut x = 0;
        while x < image.width() {
            let pixel = image.get_pixel(x, y);
            if pixel[3] > 40 {
                pixels.push(Pixel {
                    channels: [pixel[0], pixel[1], pixel[2]],
                });
            }
            x += SAMPLE_STRIDE;
        }
        y += SAMPLE_STRIDE;
    }
    pixels
}

fn widest_channel(bucket: &[Pixel]) -> (usize, u8) {
    let mut best = (0usize, 0u8);
    for channel in 0..3 {
        let min = bucket
            .iter()
            .map(|pixel| pixel.channels[channel])
            .min()
            .unwrap_or(0);
        let max = bucket
            .iter()
            .map(|pixel| pixel.channels[channel])
            .max()
            .unwrap_or(0);
        let range = max.saturating_sub(min);
        if range > best.1 {
            best = (channel, range);
        }
    }
    best
}

fn average(bucket: &[Pixel]) -> Pixel {
    let count = bucket.len().max(1) as u64;
    let mut sum = [0u64; 3];
    for pixel in bucket {
        for (channel, value) in pixel.channels.iter().enumerate() {
            sum[channel] += u64::from(*value);
        }
    }
    Pixel {
        channels: [
            (sum[0] / count) as u8,
            (sum[1] / count) as u8,
            (sum[2] / count) as u8,
        ],
    }
}

pub fn dominant_colors(image: &RgbaImage, count: usize) -> Vec<Pixel> {
    let count = count.max(1);
    let pixels = sample(image);
    if pixels.is_empty() {
        return vec![
            Pixel {
                channels: [16, 16, 24],
            };
            count
        ];
    }
    let mut buckets: Vec<Vec<Pixel>> = vec![pixels];
    while buckets.len() < count {
        let Some(slot) = buckets
            .iter()
            .enumerate()
            .filter(|(_, bucket)| bucket.len() > 1)
            .max_by_key(|(_, bucket)| widest_channel(bucket).1)
            .map(|(index, _)| index)
        else {
            break;
        };
        let bucket = buckets.remove(slot);
        let (channel, _) = widest_channel(&bucket);
        let mut ordered = bucket;
        ordered.sort_by_key(|pixel| pixel.channels[channel]);
        let middle = ordered.len() / 2;
        let right = ordered.split_off(middle);
        buckets.push(ordered);
        buckets.push(right);
    }
    let mut colors: Vec<Pixel> = buckets
        .iter()
        .filter(|bucket| !bucket.is_empty())
        .map(|bucket| average(bucket))
        .collect();
    colors.sort_by(|left, right| {
        right
            .luminance()
            .partial_cmp(&left.luminance())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    colors.dedup_by(|left, right| left.channels == right.channels);
    while colors.len() < count {
        let fallback = colors.last().copied().unwrap_or(Pixel {
            channels: [16, 16, 24],
        });
        colors.push(fallback);
    }
    colors.truncate(count);
    colors
}

pub fn hex_colors(image: &RgbaImage) -> Vec<String> {
    dominant_colors(image, 5)
        .into_iter()
        .map(Pixel::hex)
        .collect()
}

fn lighten(pixel: Pixel, until: f64) -> Pixel {
    let mut channels = pixel.channels;
    for _ in 0..32 {
        let current = Pixel { channels };
        if current.luminance() >= until {
            return current;
        }
        for channel in channels.iter_mut() {
            *channel = (*channel as f64 * 0.85 + 255.0 * 0.15).round() as u8;
        }
    }
    Pixel { channels }
}

pub fn readable_accent(image: &RgbaImage) -> String {
    let colors = dominant_colors(image, 5);
    let brightest = colors
        .iter()
        .copied()
        .max_by(|left, right| {
            left.luminance()
                .partial_cmp(&right.luminance())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(Pixel {
            channels: [240, 240, 240],
        });
    let readable = if brightest.luminance() < MIN_ACCENT_LUMINANCE {
        lighten(brightest, MIN_ACCENT_LUMINANCE)
    } else {
        brightest
    };
    readable.hex()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn solid(color: [u8; 3]) -> RgbaImage {
        RgbaImage::from_pixel(24, 24, Rgba([color[0], color[1], color[2], 255]))
    }

    #[test]
    fn five_colors_are_returned() {
        let colors = hex_colors(&solid([200, 30, 40]));
        assert_eq!(colors.len(), 5);
        assert!(colors
            .iter()
            .all(|color| color.starts_with('#') && color.len() == 7));
    }

    #[test]
    fn dominant_color_close_to_the_real_one() {
        let colors = hex_colors(&solid([200, 30, 40]));
        assert!(colors.iter().any(|color| color == "#c81e28"));
    }

    #[test]
    fn accent_is_readable_on_black() {
        let image = solid([20, 10, 40]);
        let accent = readable_accent(&image);
        let value = u32::from_str_radix(accent.trim_start_matches('#'), 16).expect("hex");
        let channels = [(value >> 16) as u8, (value >> 8) as u8, value as u8];
        let pixel = Pixel { channels };
        assert!(pixel.luminance() >= MIN_ACCENT_LUMINANCE);
    }

    #[test]
    fn transparent_image_falls_back() {
        let image = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        let colors = hex_colors(&image);
        assert_eq!(colors.len(), 5);
    }

    #[test]
    fn tiny_image_has_no_panic() {
        let image = RgbaImage::from_pixel(1, 1, Rgba([1, 2, 3, 255]));
        assert_eq!(hex_colors(&image).len(), 5);
    }
}
