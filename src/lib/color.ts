export type Rgb = [number, number, number];

export function hexToRgb01(hex: string): Rgb {
  const clean = hex.replace("#", "");
  const full = clean.length === 3 ? [...clean].map((char) => char + char).join("") : clean;
  const value = Number.parseInt(full.padEnd(6, "0").slice(0, 6), 16);
  return [((value >> 16) & 255) / 255, ((value >> 8) & 255) / 255, (value & 255) / 255];
}

export function withAlpha(hex: string, alpha: number): string {
  const [red, green, blue] = hexToRgb01(hex);
  return `rgba(${Math.round(red * 255)}, ${Math.round(green * 255)}, ${Math.round(blue * 255)}, ${alpha})`;
}
