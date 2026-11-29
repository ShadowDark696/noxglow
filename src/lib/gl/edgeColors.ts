import { hexToRgb01, type Rgb } from "@/lib/color";

export interface Hsb {
  hue: number;
  saturation: number;
  brightness: number;
}

const RESTING_A: Hsb = { hue: 0.74, saturation: 0.68, brightness: 1 };
const RESTING_B: Hsb = { hue: 0.54, saturation: 0.9, brightness: 1 };
const HUE_APART = 3 / 24;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

export function hexToHsb(hex: string): Hsb {
  const [red, green, blue] = hexToRgb01(hex);
  const high = Math.max(red, green, blue);
  const chroma = high - Math.min(red, green, blue);
  let hue = 0;
  if (chroma > 0) {
    if (high === red) hue = (green - blue) / chroma;
    else if (high === green) hue = (blue - red) / chroma + 2;
    else hue = (red - green) / chroma + 4;
    hue = (hue / 6 + 1) % 1;
  }
  return { hue, saturation: high > 0 ? chroma / high : 0, brightness: high };
}

export function hsbToRgb({ hue, saturation, brightness }: Hsb): Rgb {
  const sector = (((hue % 1) + 1) % 1) * 6;
  const chroma = brightness * saturation;
  const middle = chroma * (1 - Math.abs((sector % 2) - 1));
  const floor = brightness - chroma;
  const order: Rgb[] = [
    [chroma, middle, 0],
    [middle, chroma, 0],
    [0, chroma, middle],
    [0, middle, chroma],
    [middle, 0, chroma],
    [chroma, 0, middle],
  ];
  const [red, green, blue] = order[Math.min(Math.floor(sector), 5)]!;
  return [red + floor, green + floor, blue + floor];
}

function lit(hex: string): Hsb | null {
  const color = hexToHsb(hex);
  if (color.saturation <= 0.2 || color.brightness <= 0.18) return null;
  return {
    hue: color.hue,
    saturation: clamp(color.saturation, 0.55, 1),
    brightness: Math.max(color.brightness, 0.92),
  };
}

function hueGap(first: Hsb, second: Hsb): number {
  const gap = Math.abs(first.hue - second.hue);
  return Math.min(gap, 1 - gap);
}

export function artworkPair(primary: string, accent: string): [Hsb, Hsb] {
  const first = lit(primary);
  const second = lit(accent);
  if (!first && !second) return [RESTING_A, RESTING_B];
  if (!first || !second) {
    const only = (first ?? second)!;
    return [only, only];
  }
  return [first, hueGap(first, second) >= HUE_APART ? second : first];
}

const toLinear = (value: number) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);

const toGamma = (value: number) =>
  clamp(value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055, 0, 1);

export function rgbToOklab([red, green, blue]: Rgb): Rgb {
  const r = toLinear(red);
  const g = toLinear(green);
  const b = toLinear(blue);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

export function oklabToRgb([lightness, a, b]: Rgb, out: Rgb): Rgb {
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  out[0] = toGamma(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
  out[1] = toGamma(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
  out[2] = toGamma(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);
  return out;
}
