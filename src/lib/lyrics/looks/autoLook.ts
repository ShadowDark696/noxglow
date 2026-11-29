import type { LyricLine, Palette, Track } from "@shared/contract";
import { hexToRgb01 } from "@/lib/color";

export interface SongMood {
  hue: number;
  saturation: number;
  lightness: number;
  wordsPerSecond: number;
  bpm: number | null;
  isExplicit: boolean;
  keywords: string;
  words: string;
}

const POOLS = {
  rap: ["word-pop", "kinetic", "negative-stack", "wide-stack", "bolt-pop", "stacked-poster"],
  loud: ["poster-bold", "red-stage", "rgb-split", "neon-scatter", "color-burst", "horror-stretch"],
  warm: ["fire", "ember-serif", "red-sparkle", "flicker-serif", "glow-stack"],
  cool: ["teal-sweep", "neon-drizzle", "holo", "chrome", "wet-glass", "prism-rows"],
  pink: ["pink-neon", "neon-tube", "swipe-neon", "rubber-sway"],
  soft: ["liquid", "word-float", "reveal", "lyric-scroll", "tall-white", "glow-stack"],
  acoustic: ["typewriter-ink", "torn-paper", "chalk-slant", "marker-drift", "wall-scrawl", "clipped-labels"],
  retro: ["vhs", "crt", "fisheye-tube", "rgb-split"],
} as const;

type PoolName = keyof typeof POOLS;

function toHsl(hex: string): [number, number, number] {
  const [red, green, blue] = hexToRgb01(hex);
  const high = Math.max(red, green, blue);
  const low = Math.min(red, green, blue);
  const lightness = (high + low) / 2;
  const delta = high - low;
  if (delta === 0) return [0, 0, lightness];
  const saturation = delta / (1 - Math.abs(2 * lightness - 1));
  const sector =
    high === red
      ? ((green - blue) / delta) % 6
      : high === green
        ? (blue - red) / delta + 2
        : (red - green) / delta + 4;
  return [(sector * 60 + 360) % 360, saturation, lightness];
}

function lyricDensity(lines: LyricLine[]): number {
  const timed = lines.filter((line) => line.endMs > line.startMs && line.text.trim().length > 0);
  if (timed.length === 0) return 0;
  const words = timed.reduce((total, line) => total + line.text.split(/\s+/).filter(Boolean).length, 0);
  const seconds = timed.reduce((total, line) => total + (line.endMs - line.startMs) / 1000, 0);
  return words / Math.max(1, seconds);
}

export function readMood(
  track: Track | null,
  palette: Palette,
  lines: LyricLine[],
  bpm: number | null,
): SongMood {
  const [hue, saturation, lightness] = toHsl(palette.accent || palette.primary);
  return {
    hue,
    saturation,
    lightness,
    wordsPerSecond: lyricDensity(lines),
    bpm,
    isExplicit: track?.explicit ?? false,
    keywords: `${track?.title ?? ""} ${track?.album ?? ""}`.toLowerCase(),
    words: lines
      .map((line) => line.text)
      .join(" ")
      .toLowerCase(),
  };
}

const OLD_TIMES =
  /cadena|esclav|ancestr|abuel|tierra|historia|siglo|imperio|guerra|reina|rey |chain|slave|ancestor|history|empire|kingdom|war /;

function warmthOf(hue: number): "warm" | "pink" | "cool" | "green" {
  if (hue < 50 || hue >= 345) return "warm";
  if (hue >= 290) return "pink";
  if (hue >= 150) return "cool";
  return "green";
}

function poolFor(mood: SongMood): PoolName {
  if (/acoustic|unplugged|live|session|demo|piano/.test(mood.keywords)) return "acoustic";
  if (/80s|retro|synthwave|vhs/.test(mood.keywords)) return "retro";
  const isPale = mood.saturation < 0.22;
  const tone = warmthOf(mood.hue);
  if (OLD_TIMES.test(mood.words)) return tone === "cool" ? "acoustic" : "warm";
  if (mood.wordsPerSecond >= 3.2) return "rap";
  if (isPale) return mood.lightness < 0.35 ? "soft" : "acoustic";
  const isFast = (mood.bpm ?? 100) >= 128;
  if (tone === "warm") return isFast && mood.saturation > 0.6 ? "loud" : "warm";
  if (tone === "pink") return "pink";
  if (tone === "cool") return "cool";
  return isFast ? "loud" : "soft";
}

function hashOf(text: string): number {
  let value = 2166136261;
  for (const char of text) value = Math.imul(value ^ char.charCodeAt(0), 16777619);
  return value >>> 0;
}

export function pickAutoLook(trackId: string, mood: SongMood): string {
  const pool = POOLS[poolFor(mood)];
  return pool[hashOf(trackId) % pool.length] ?? "liquid";
}
