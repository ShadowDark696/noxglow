pub type Rgb = [f64; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsb {
    pub hue: f64,
    pub saturation: f64,
    pub brightness: f64,
}

const SILVER: Hsb = Hsb {
    hue: 0.6,
    saturation: 0.06,
    brightness: 1.0,
};
const HUE_APART: f64 = 3.0 / 24.0;

fn rgb_of(hex: &str) -> Rgb {
    let clean = hex.trim_start_matches('#');
    let mut full: String = if clean.chars().count() == 3 {
        clean.chars().flat_map(|digit| [digit, digit]).collect()
    } else {
        clean.chars().take(6).collect()
    };
    while full.len() < 6 {
        full.push('0');
    }
    let value = u32::from_str_radix(&full, 16).unwrap_or(0);
    [16, 8, 0].map(|shift| f64::from((value >> shift) & 255) / 255.0)
}

pub fn hsb_of(hex: &str) -> Hsb {
    let [red, green, blue] = rgb_of(hex);
    let high = red.max(green).max(blue);
    let chroma = high - red.min(green).min(blue);
    let sector = if chroma <= 0.0 {
        0.0
    } else if high == red {
        (green - blue) / chroma
    } else if high == green {
        (blue - red) / chroma + 2.0
    } else {
        (red - green) / chroma + 4.0
    };
    Hsb {
        hue: (sector / 6.0).rem_euclid(1.0),
        saturation: if high > 0.0 { chroma / high } else { 0.0 },
        brightness: high,
    }
}

pub fn rgb_from(color: Hsb) -> Rgb {
    let sector = color.hue.rem_euclid(1.0) * 6.0;
    let chroma = color.brightness * color.saturation;
    let middle = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let floor = color.brightness - chroma;
    let mixed = match sector as u32 {
        0 => [chroma, middle, 0.0],
        1 => [middle, chroma, 0.0],
        2 => [0.0, chroma, middle],
        3 => [0.0, middle, chroma],
        4 => [middle, 0.0, chroma],
        _ => [chroma, 0.0, middle],
    };
    mixed.map(|channel| channel + floor)
}

fn lit(hex: &str) -> Option<Hsb> {
    let color = hsb_of(hex);
    if color.saturation <= 0.2 || color.brightness <= 0.06 {
        return None;
    }
    Some(Hsb {
        hue: color.hue,
        saturation: color.saturation.clamp(0.55, 1.0),
        brightness: color.brightness.max(0.92),
    })
}

fn hue_gap(first: Hsb, second: Hsb) -> f64 {
    let gap = (first.hue - second.hue).abs();
    gap.min(1.0 - gap)
}

pub fn artwork_pair(primary: &str, accent: &str) -> [Hsb; 2] {
    match (lit(primary), lit(accent)) {
        (None, None) => [SILVER, SILVER],
        (Some(only), None) | (None, Some(only)) => [only, only],
        (Some(first), Some(second)) if hue_gap(first, second) >= HUE_APART => [first, second],
        (Some(first), Some(_)) => [first, first],
    }
}

fn to_linear(value: f64) -> f64 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn to_gamma(value: f64) -> f64 {
    let curved = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    curved.clamp(0.0, 1.0)
}

pub fn oklab_from(color: Rgb) -> Rgb {
    let [r, g, b] = color.map(to_linear);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

pub fn rgb_from_oklab([lightness, a, b]: Rgb) -> Rgb {
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        to_gamma(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        to_gamma(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        to_gamma(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(first: Rgb, second: Rgb) -> bool {
        first.iter().zip(second).all(|(a, b)| (a - b).abs() < 1e-4)
    }

    #[test]
    fn grey_artwork_glows_silver() {
        assert_eq!(artwork_pair("#808080", "#202020"), [SILVER, SILVER]);
    }

    #[test]
    fn artwork_with_one_color_keeps_one_color() {
        let [first, second] = artwork_pair("#ff3020", "#ff4020");
        assert_eq!(first, second);
        assert!(first.brightness >= 0.92);
    }

    #[test]
    fn distant_colors_stay_apart() {
        let [first, second] = artwork_pair("#2040ff", "#ff4020");
        assert!(hue_gap(first, second) > HUE_APART);
    }

    #[test]
    fn a_color_survives_both_round_trips() {
        for hex in ["#7c5cff", "#ff7ad9", "#0f8", "#102030"] {
            let color = rgb_of(hex);
            assert!(close(color, rgb_from(hsb_of(hex))), "{hex}");
            assert!(close(color, rgb_from_oklab(oklab_from(color))), "{hex}");
        }
    }

    #[test]
    fn a_broken_color_is_black() {
        assert_eq!(rgb_of("nope"), [0.0; 3]);
        assert_eq!(rgb_of(""), [0.0; 3]);
    }
}
