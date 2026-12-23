import marks from "./marks.json";

type Pen = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;

export const SIDE = 128;
const FILL = 0.8;
const FAR = 1e20;

function sweep(grid: Float64Array, start: number, stride: number, length: number): void {
  const line = new Float64Array(length);
  const edges = new Float64Array(length + 1);
  const seats = new Uint16Array(length);
  for (let q = 0; q < length; q++) line[q] = grid[start + q * stride] ?? FAR;
  let k = 0;
  edges[0] = -FAR;
  edges[1] = FAR;
  for (let q = 1; q < length; q++) {
    let s = 0;
    do {
      const r = seats[k] ?? 0;
      s = ((line[q] ?? 0) - (line[r] ?? 0) + q * q - r * r) / (q - r) / 2;
    } while (s <= (edges[k] ?? 0) && --k > -1);
    k += 1;
    seats[k] = q;
    edges[k] = s;
    edges[k + 1] = FAR;
  }
  k = 0;
  for (let q = 0; q < length; q++) {
    while ((edges[k + 1] ?? FAR) < q) k += 1;
    const r = seats[k] ?? 0;
    grid[start + q * stride] = (line[r] ?? 0) + (q - r) ** 2;
  }
}

function transform(grid: Float64Array): void {
  for (let x = 0; x < SIDE; x++) sweep(grid, x, SIDE, SIDE);
  for (let y = 0; y < SIDE; y++) sweep(grid, y * SIDE, 1, SIDE);
}

function distance(cover: Float32Array): Float32Array {
  const outer = new Float64Array(cover.length);
  const inner = new Float64Array(cover.length);
  for (const [i, a] of cover.entries()) {
    outer[i] = a >= 0.996 ? 0 : a <= 0.004 ? FAR : Math.max(0, 0.5 - a) ** 2;
    inner[i] = a >= 0.996 ? FAR : a <= 0.004 ? 0 : Math.max(0, a - 0.5) ** 2;
  }
  transform(outer);
  transform(inner);
  return cover.map((_, i) => Math.sqrt(outer[i] ?? 0) - Math.sqrt(inner[i] ?? 0));
}

function soften(field: Float32Array): Float32Array {
  let now = field;
  for (const stride of [1, SIDE, 1, SIDE]) {
    const before = now;
    now = before.map(
      (value, i) => value * 0.5 + (before[i - stride] ?? value) * 0.25 + (before[i + stride] ?? value) * 0.25,
    );
  }
  return now;
}

function paint(pen: Pen, path: string, fit = 1): Float32Array {
  const scale = (SIDE * FILL * fit) / 24;
  pen.setTransform(1, 0, 0, 1, 0, 0);
  pen.clearRect(0, 0, SIDE, SIDE);
  pen.setTransform(scale, 0, 0, scale, (SIDE - 24 * scale) / 2, (SIDE - 24 * scale) / 2);
  pen.fill(new Path2D(path));
  const { data } = pen.getImageData(0, 0, SIDE, SIDE);
  return Float32Array.from({ length: SIDE * SIDE }, (_, i) => (data[i * 4 + 3] ?? 0) / 255);
}

function fillHoles(cover: Float32Array): Float32Array {
  const outside = new Uint8Array(cover.length);
  const stack = [0];
  while (stack.length > 0) {
    const i = stack.pop() ?? 0;
    if (outside[i] || (cover[i] ?? 0) > 0.5) continue;
    outside[i] = 1;
    const x = i % SIDE;
    if (x > 0) stack.push(i - 1);
    if (x < SIDE - 1) stack.push(i + 1);
    if (i >= SIDE) stack.push(i - SIDE);
    if (i < cover.length - SIDE) stack.push(i + SIDE);
  }
  const edge = (i: number): boolean =>
    outside[i - 1] === 1 || outside[i + 1] === 1 || outside[i - SIDE] === 1 || outside[i + SIDE] === 1;
  return cover.map((a, i) => (outside[i] || edge(i) ? a : 1));
}

function board(): Pen {
  if (typeof OffscreenCanvas === "undefined") {
    const canvas = document.createElement("canvas");
    canvas.width = SIDE;
    canvas.height = SIDE;
    const pen = canvas.getContext("2d", { willReadFrequently: true });
    if (pen) return pen;
  } else {
    const pen = new OffscreenCanvas(SIDE, SIDE).getContext("2d", { willReadFrequently: true });
    if (pen) return pen;
  }
  throw new Error("canvas");
}

export function measureMarks(): Float32Array<ArrayBuffer> {
  const pen = board();
  const wide = SIDE * 3;
  const data = new Float32Array(wide * SIDE * 2 * 2);
  const tile = fillHoles(paint(pen, marks[1]?.path ?? ""));
  for (const [slot, { path, cut, fit }] of marks.entries()) {
    const drawn = paint(pen, path, fit);
    const base = fit ? tile : fillHoles(drawn);
    const carved = base.map((a, i) => Math.max(0, a - (drawn[i] ?? 0)));
    const emblem = cut ? paint(pen, cut) : fit ? drawn : carved;
    const body = soften(distance(base));
    const detail = soften(distance(emblem));
    const left = (slot % 3) * SIDE;
    const top = Math.floor(slot / 3) * SIDE;
    for (let i = 0; i < body.length; i++) {
      const spot = ((top + Math.floor(i / SIDE)) * wide + left + (i % SIDE)) * 2;
      data[spot] = ((body[i] ?? 0) * 2) / SIDE;
      data[spot + 1] = Math.min(((detail[i] ?? 0) * 2) / SIDE, 4);
    }
  }
  return data;
}
