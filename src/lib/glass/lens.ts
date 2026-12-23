export interface Lens {
  width: number;
  height: number;
  radius: number;
  edge: number;
  strength: number;
}

const NEUTRAL = 128;
const REACH = 127;
const MIN_EDGE = 0.07;
const RADIUS_EDGE = 0.85;
const MAX_SHIFT = 0.9;

export function lensFor(width: number, height: number, radius: number, scale: number): Lens {
  const short = Math.min(width, height);
  const corner = Math.min(radius, short / 2);
  return {
    width,
    height,
    radius: corner,
    edge: Math.max(short * MIN_EDGE, corner * RADIUS_EDGE),
    strength: scale > 0 ? Math.min(1, (short * MAX_SHIFT) / scale) : 0,
  };
}

export function lensPixels(lens: Lens): Uint8ClampedArray<ArrayBuffer> {
  const { width, height, radius, edge } = lens;
  const pixels = new Uint8ClampedArray(width * height * 4);
  const reach = REACH * lens.strength;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const px = x + 0.5 - width / 2;
      const py = y + 0.5 - height / 2;
      const qx = Math.abs(px) - width / 2 + radius;
      const qy = Math.abs(py) - height / 2 + radius;
      const cornerX = Math.max(qx, 0);
      const cornerY = Math.max(qy, 0);
      const corner = Math.hypot(cornerX, cornerY);
      const depth = radius - corner - Math.min(Math.max(qx, qy), 0);
      const rim = 1 - Math.min(Math.max(depth / edge, 0), 1);
      const bend = (1 - Math.sqrt(1 - rim * rim)) * reach;
      const nx = corner > 0 ? cornerX / corner : Number(qx > qy);
      const ny = corner > 0 ? cornerY / corner : Number(qx <= qy);
      const at = (y * width + x) * 4;
      pixels[at] = NEUTRAL - Math.sign(px) * nx * bend;
      pixels[at + 1] = NEUTRAL - Math.sign(py) * ny * bend;
      pixels[at + 2] = NEUTRAL;
      pixels[at + 3] = 255;
    }
  }
  return pixels;
}
