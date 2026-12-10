import type { EffectPreset } from "@shared/contract";

export const EQ_BANDS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

export const EQ_CURVES: Record<string, number[]> = {
  original: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  "bass-boost": [7, 6, 5, 3, 1, 0, 0, 0, 0, 0],
  treble: [0, 0, 0, 0, 0, 1, 3, 5, 6, 7],
  vocal: [-2, -2, -1, 1, 3, 4, 4, 3, 1, 0],
  acoustic: [3, 3, 2, 1, 1, 1, 2, 3, 3, 2],
  electronic: [5, 4, 1, 0, -2, 1, 1, 2, 4, 5],
  "hip-hop": [6, 5, 2, 3, -1, -1, 1, 0, 2, 3],
  pop: [-1, 0, 2, 4, 5, 4, 2, 0, -1, -1],
  rock: [5, 4, 3, 1, -1, -1, 1, 3, 4, 5],
  "late-night": [3, 2, 1, 0, -1, -2, -2, -3, -4, -5],
  "next-room": [2, 2, 1, 0, -3, -8, -14, -20, -24, -24],
};

const FLAT = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

export function curveFor(preset: EffectPreset, gains: number[]): number[] {
  if (preset === "custom") {
    return EQ_BANDS.map((_, index) => gains[index] ?? 0);
  }
  return EQ_CURVES[preset] ?? FLAT;
}

export function formatHz(hz: number): string {
  if (hz >= 1000) {
    const thousands = hz / 1000;
    return `${Number.isInteger(thousands) ? thousands : thousands.toFixed(1)}k`;
  }
  return `${Math.round(hz)}`;
}

export function curvePath(gains: number[], width: number, height: number): string {
  const count = Math.max(1, gains.length - 1);
  return gains
    .map((gain, index) => {
      const x = (index / count) * width;
      const y = height - ((Math.max(-12, Math.min(12, gain)) + 12) / 24) * height;
      return `${index === 0 ? "M" : "L"}${x.toFixed(1)} ${y.toFixed(1)}`;
    })
    .join(" ");
}
