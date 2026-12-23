import { lensFor, lensPixels, type Lens } from "./lens";

const CACHE_LIMIT = 48;
const cache = new Map<string, string>();

export function createDisplacementMapUrl(
  width: number,
  height: number,
  radius: number,
  scale: number,
): string {
  const lens = lensFor(Math.max(2, Math.round(width)), Math.max(2, Math.round(height)), radius, scale);
  const key = `${lens.width}x${lens.height}x${lens.radius}x${lens.strength}`;
  const known = cache.get(key);
  if (known) return known;
  const url = stretchTile(lens).toDataURL("image/png");
  if (cache.size >= CACHE_LIMIT) cache.delete(cache.keys().next().value as string);
  cache.set(key, url);
  return url;
}

function createCanvas(width: number, height: number): [HTMLCanvasElement, CanvasRenderingContext2D] {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  return [canvas, canvas.getContext("2d") as CanvasRenderingContext2D];
}

function stretchTile(lens: Lens): HTMLCanvasElement {
  const { width, height } = lens;
  const cap = Math.ceil(Math.max(lens.radius, lens.edge)) + 1;
  const narrow = Math.min(width, cap * 2 + 1);
  const [tile, tileContext] = createCanvas(narrow, height);
  tileContext.putImageData(new ImageData(lensPixels({ ...lens, width: narrow }), narrow, height), 0, 0);
  if (narrow === width) return tile;
  const [output, context] = createCanvas(width, height);
  context.imageSmoothingEnabled = false;
  context.drawImage(tile, 0, 0, cap, height, 0, 0, cap, height);
  context.drawImage(tile, cap, 0, 1, height, cap, 0, width - cap * 2, height);
  context.drawImage(tile, narrow - cap, 0, cap, height, width - cap, 0, cap, height);
  return output;
}
