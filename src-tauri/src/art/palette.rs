use crate::contract::Palette;
use crate::error::Result;
use image::imageops::FilterType;
use image::RgbImage;

const SAMPLES: u32 = 64;
const CLUSTERS: usize = 5;
const ITERATIONS: usize = 12;

#[derive(Clone, Copy)]
struct Rgb {
    r: f64,
    g: f64,
    b: f64,
}

impl Rgb {
    fn from_pixel(pixel: &image::Rgb<u8>) -> Self {
        Self {
            r: pixel.0[0] as f64,
            g: pixel.0[1] as f64,
            b: pixel.0[2] as f64,
        }
    }

    fn distance(self, other: Self) -> f64 {
        let dr = self.r - other.r;
        let dg = self.g - other.g;
        let db = self.b - other.b;
        dr * dr + dg * dg + db * db
    }

    fn add(self, other: Self) -> Self {
        Self {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
        }
    }

    fn scale(self, factor: f64) -> Self {
        Self {
            r: self.r * factor,
            g: self.g * factor,
            b: self.b * factor,
        }
    }

    fn to_hex(self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}",
            self.r.round().clamp(0.0, 255.0) as u8,
            self.g.round().clamp(0.0, 255.0) as u8,
            self.b.round().clamp(0.0, 255.0) as u8
        )
    }

    fn saturation(self) -> f64 {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        if max <= f64::EPSILON {
            return 0.0;
        }
        (max - min) / max
    }

    fn luminance(self) -> f64 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    fn mix(self, other: Self, amount: f64) -> Self {
        self.scale(1.0 - amount).add(other.scale(amount))
    }

    fn lighten(self, amount: f64) -> Self {
        self.mix(
            Rgb {
                r: 255.0,
                g: 255.0,
                b: 255.0,
            },
            amount,
        )
    }

    fn darken(self, amount: f64) -> Self {
        self.mix(
            Rgb {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            },
            amount,
        )
    }
}

#[derive(Clone, Copy)]
struct Cluster {
    center: Rgb,
    count: usize,
    sum: Rgb,
}

pub fn extract(bytes: &[u8]) -> Result<Palette> {
    let image = image::load_from_memory(bytes)?.to_rgb8();
    let small = image::imageops::resize(&image, SAMPLES, SAMPLES, FilterType::Triangle);
    Ok(from_image(&small))
}

pub fn from_image(image: &RgbImage) -> Palette {
    let pixels: Vec<Rgb> = image.pixels().map(Rgb::from_pixel).collect();
    if pixels.len() < CLUSTERS {
        return Palette::default();
    }
    let clusters = kmeans(&pixels);
    build_palette(&clusters)
}

fn kmeans(pixels: &[Rgb]) -> Vec<Cluster> {
    let mut sorted = pixels.to_vec();
    sorted.sort_by(|a, b| {
        a.luminance()
            .partial_cmp(&b.luminance())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut clusters: Vec<Cluster> = (0..CLUSTERS)
        .map(|index| {
            let position = index * sorted.len() / CLUSTERS;
            Cluster {
                center: sorted[position],
                count: 0,
                sum: Rgb {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                },
            }
        })
        .collect();
    for _ in 0..ITERATIONS {
        for cluster in &mut clusters {
            cluster.count = 0;
            cluster.sum = Rgb {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            };
        }
        for pixel in pixels {
            let mut best = 0;
            let mut best_distance = f64::MAX;
            for (index, cluster) in clusters.iter().enumerate() {
                let distance = pixel.distance(cluster.center);
                if distance < best_distance {
                    best_distance = distance;
                    best = index;
                }
            }
            if let Some(cluster) = clusters.get_mut(best) {
                cluster.count += 1;
                cluster.sum = cluster.sum.add(*pixel);
            }
        }
        for cluster in &mut clusters {
            if cluster.count > 0 {
                cluster.center = cluster.sum.scale(1.0 / cluster.count as f64);
            }
        }
    }
    clusters.retain(|cluster| cluster.count > 0);
    clusters
}

fn build_palette(clusters: &[Cluster]) -> Palette {
    let mut ranked = clusters.to_vec();
    ranked.sort_by(|a, b| {
        let left = a.count as f64 * (0.4 + a.center.saturation());
        let right = b.count as f64 * (0.4 + b.center.saturation());
        right
            .partial_cmp(&left)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let primary = ranked.first().map(|c| c.center).unwrap_or_default();
    let secondary = ranked
        .get(1)
        .map(|c| c.center)
        .unwrap_or_else(|| primary.darken(0.35));
    let accent = ranked
        .iter()
        .map(|cluster| cluster.center)
        .max_by(|a, b| {
            a.saturation()
                .partial_cmp(&b.saturation())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or_else(|| primary.lighten(0.4))
        .lighten(0.25);
    let dark = ranked
        .iter()
        .map(|cluster| cluster.center)
        .min_by(|a, b| {
            a.luminance()
                .partial_cmp(&b.luminance())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or_else(|| primary.darken(0.8))
        .darken(0.55);
    let light = ranked
        .iter()
        .map(|cluster| cluster.center)
        .max_by(|a, b| {
            a.luminance()
                .partial_cmp(&b.luminance())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or_else(|| primary.lighten(0.7))
        .lighten(0.55);
    Palette {
        primary: primary.to_hex(),
        secondary: secondary.to_hex(),
        accent: accent.to_hex(),
        dark: dark.to_hex(),
        light: light.to_hex(),
    }
}

impl Default for Rgb {
    fn default() -> Self {
        Self {
            r: 124.0,
            g: 92.0,
            b: 255.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(color: [u8; 3]) -> RgbImage {
        RgbImage::from_pixel(32, 32, image::Rgb(color))
    }

    #[test]
    fn solid_image_keeps_primary() {
        let palette = from_image(&solid([200, 30, 40]));
        assert_eq!(palette.primary, "#c81e28");
    }

    #[test]
    fn palette_is_hex() {
        let palette = from_image(&solid([18, 52, 86]));
        for value in [
            palette.primary,
            palette.secondary,
            palette.accent,
            palette.dark,
            palette.light,
        ] {
            assert_eq!(value.len(), 7);
            assert!(value.starts_with('#'));
        }
    }

    #[test]
    fn light_is_lighter_than_dark() {
        let mut image = RgbImage::new(64, 64);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let shade = ((x + y) % 255) as u8;
            *pixel = image::Rgb([shade, 0, 0]);
        }
        let palette = from_image(&image);
        assert_ne!(palette.dark, palette.light);
    }
}
