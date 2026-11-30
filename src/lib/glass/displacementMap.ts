const EDGE_WIDTH = 0.07;
const CACHE_LIMIT = 48;
const cache = new Map<string, string>();

export function createDisplacementMapUrl(width: number, height: number, radius: number): string {
  const key = `${Math.round(width)}x${Math.round(height)}x${radius}`;
  const known = cache.get(key);
  if (known) return known;
  const url = buildMapUrl(width, height, radius);
  if (cache.size >= CACHE_LIMIT) cache.delete(cache.keys().next().value as string);
  cache.set(key, url);
  return url;
}

function buildMapUrl(width: number, height: number, radius: number): string {
  const edge = Math.min(width, height) * (EDGE_WIDTH * 0.5);
  const svg = `<svg viewBox="0 0 ${width} ${height}" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="r" x1="100%" y1="0%" x2="0%" y2="0%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="red"/></linearGradient><linearGradient id="b" x1="0%" y1="0%" x2="0%" y2="100%"><stop offset="0%" stop-color="#0000"/><stop offset="100%" stop-color="blue"/></linearGradient></defs><rect width="${width}" height="${height}" fill="black"/><rect width="${width}" height="${height}" rx="${radius}" fill="url(#r)"/><rect width="${width}" height="${height}" rx="${radius}" fill="url(#b)" style="mix-blend-mode:screen"/><rect x="${edge}" y="${edge}" width="${width - edge * 2}" height="${height - edge * 2}" rx="${radius}" fill="hsl(0 0% 50% / 0.93)" style="filter:blur(2px)"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}
