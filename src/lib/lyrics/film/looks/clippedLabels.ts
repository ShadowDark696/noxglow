import { halftone } from "../halftone";
import { paint, upper, type FilmFrame, type FilmLine, type FilmLook, type FilmWord } from "../kit";

type Rgb = [number, number, number];

interface Clip {
  kind: "labels" | "fill";
  start: number;
  end: number;
  words: FilmWord[];
  turn: number;
}

const CREAM: Rgb = [255, 243, 169];
const OLIVE: Rgb = [92, 98, 87];
const ROSE: Rgb = [216, 129, 129];
const BRICK: Rgb = [184, 60, 60];
const PINE: Rgb = [46, 99, 57];
const RUST: Rgb = [151, 77, 48];
const BLUSH: Rgb = [255, 192, 196];
const SETS = [
  { text: [CREAM, CREAM, BRICK, ROSE], paper: [ROSE, BRICK, CREAM, CREAM] },
  { text: [CREAM, ROSE, CREAM, OLIVE], paper: [OLIVE, CREAM, ROSE, CREAM] },
  { text: [RUST, CREAM, PINE, BLUSH], paper: [BLUSH, PINE, CREAM, RUST] },
];
const BIG_COLORS = ["#99CC94", "#F094A2", "#FFF89F"];
const LABEL_SIZE = 0.105;
const LABEL_PITCH = 0.1445;
const LABEL_GAP = 0.0234;
const LABEL_PAD = 0.008;
const LABEL_TOP = 0.02;
const LABEL_BOTTOM = 0.016;
const LABEL_MIDDLE = 0.5225;
const FILL_SIZE = 0.118;
const FILL_PITCH = 0.188;
const FILL_TOP = 0.4414;
const BIG_SHARE = 0.91;
const BIG_TALL = 0.213;
const WIGGLE = (5 * Math.PI) / 180;
const WIGGLE_RATE = 0.6;
const SLANT = -0.2;

const print = (px: number) => `${px}px "PT Serif"`;
const heavy = (px: number) => `${px}px Ultra`;
const rgb = (color: Rgb) => `rgb(${color[0]}, ${color[1]}, ${color[2]})`;

let clipCache: { lines: FilmLine[]; clips: Clip[] } | null = null;
let crumple: OffscreenCanvas | null = null;

function clipsOf(lines: FilmLine[]): Clip[] {
  let long = 0;
  const turns = { labels: 0, fill: 0 };
  const clips: Clip[] = [];
  for (const line of lines) {
    if (!line.words.length) continue;
    let kind: Clip["kind"] = "labels";
    if (line.words.length >= 4) {
      kind = long % 2 === 0 ? "labels" : "fill";
      long += 1;
    }
    const size = kind === "labels" ? 4 : 6;
    const made: Clip[] = [];
    for (let at = 0; at < line.words.length; at += size) {
      const words = line.words.slice(at, at + size);
      made.push({ kind, start: words[0]!.start, end: line.end, words, turn: turns[kind] });
      turns[kind] += 1;
    }
    made.forEach((clip, at) => {
      const next = made[at + 1];
      if (next) clip.end = next.start;
    });
    clips.push(...made);
  }
  return clips;
}

function crumpled(rand: (key: string) => number): OffscreenCanvas {
  if (crumple) return crumple;
  const size = 512;
  const canvas = new OffscreenCanvas(size, size);
  const context = canvas.getContext("2d")!;
  const image = context.createImageData(size, size);
  const octaves = [5, 11, 23, 47].map((cells, at) => ({
    cells,
    grid: Array.from({ length: (cells + 1) * (cells + 1) }, (_, place) => rand(`crumple:${at}:${place}`)),
  }));
  const sample = (x: number, y: number, octave: (typeof octaves)[number]) => {
    const gx = x * octave.cells;
    const gy = y * octave.cells;
    const cx = Math.floor(gx);
    const cy = Math.floor(gy);
    const fx = gx - cx;
    const fy = gy - cy;
    const at = (px: number, py: number) => octave.grid[py * (octave.cells + 1) + px]!;
    return (
      (at(cx, cy) * (1 - fx) + at(cx + 1, cy) * fx) * (1 - fy) +
      (at(cx, cy + 1) * (1 - fx) + at(cx + 1, cy + 1) * fx) * fy
    );
  };
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let fold = 0;
      octaves.forEach((octave, at) => {
        fold += Math.abs(sample(x / size, y / size, octave) - 0.5) * (2 / (at + 1.5));
      });
      const tone = Math.min(255, 255 * (0.8 + fold * 0.32));
      const spot = (y * size + x) * 4;
      image.data[spot] = image.data[spot + 1] = image.data[spot + 2] = tone;
      image.data[spot + 3] = 255;
    }
  }
  context.putImageData(image, 0, 0);
  crumple = canvas;
  return canvas;
}

function labelRows(words: FilmWord[], wide: (row: FilmWord[]) => number, room: number) {
  let rows = words.length <= 3 ? [words] : [words.slice(0, 2), words.slice(2)];
  if (rows.some((row) => wide(row) > room)) {
    rows = [];
    for (const word of words) {
      const last = rows[rows.length - 1];
      if (last && last.length < 2 && wide([...last, word]) <= room) last.push(word);
      else rows.push([word]);
    }
  }
  return rows;
}

function labels(frame: FilmFrame, clip: Clip): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const scale = unit * frame.size;
  const set = SETS[clip.turn % SETS.length]!;
  const gap = LABEL_GAP * scale;
  let px = LABEL_SIZE * scale;
  context.font = print(px);
  const wide = (row: FilmWord[]) =>
    row.reduce((sum, word) => sum + context.measureText(word.text).width + 2 * LABEL_PAD * scale, 0) +
    gap * (row.length - 1);
  const room = width * 0.94;
  const rows = labelRows(clip.words, wide, room);
  const widest = Math.max(...rows.map(wide));
  if (widest > room) {
    px *= room / widest;
    context.font = print(px);
  }
  const boxes: [number, number, number, number][] = [];
  let count = 0;
  rows.forEach((row, at) => {
    const base = height * LABEL_MIDDLE + (at - (rows.length - 1) / 2) * LABEL_PITCH * scale;
    context.font = print(px);
    let cursor = width / 2 - wide(row) / 2;
    for (const word of row) {
      context.font = print(px);
      const metrics = context.measureText(word.text);
      const box = metrics.width + 2 * LABEL_PAD * scale;
      const top = base - metrics.actualBoundingBoxAscent - LABEL_TOP * scale;
      const bottom = base + metrics.actualBoundingBoxDescent + LABEL_BOTTOM * scale;
      const tone = count % set.text.length;
      count += 1;
      const middle = cursor + box / 2;
      cursor += box + gap;
      if (time < word.start) continue;
      const stretch = 1 + frame.rand(`label:${clip.turn}:${word.text}`) * 0.095;
      const low = base + (bottom - base) * stretch;
      context.fillStyle = rgb(set.paper[tone]!);
      context.fillRect(middle - box / 2, top, box, low - top);
      context.strokeStyle = "rgba(40, 40, 40, 0.55)";
      context.lineWidth = 0.002 * unit;
      context.strokeRect(middle - box / 2, top, box, low - top);
      boxes.push([middle - box / 2, top, box, low - top]);
      paint(context, word.text, middle, base, {
        font: print(px),
        baseline: "alphabetic",
        color: rgb(set.text[tone]!),
      });
    }
  });
  if (!boxes.length) return;
  context.save();
  context.beginPath();
  for (const [x, y, w, h] of boxes) context.rect(x, y, w, h);
  context.clip();
  context.globalCompositeOperation = "multiply";
  context.drawImage(crumpled(frame.rand), 0, 0, width, height);
  context.restore();
}

function rocking(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  font: string,
  color: string,
  tilt: number,
  scaleX = 1,
  scaleY = 1,
): void {
  context.font = font;
  const letters = Array.from(text);
  const left = x - (context.measureText(text).width * scaleX) / 2;
  letters.forEach((letter, at) => {
    const before = context.measureText(letters.slice(0, at).join("")).width;
    const after = context.measureText(letters.slice(0, at + 1).join("")).width;
    paint(context, letter, left + ((before + after) / 2) * scaleX, y, {
      font,
      color,
      baseline: "alphabetic",
      rotate: (at % 2 ? 1 : -1) * tilt,
      skewX: SLANT,
      scaleX,
      scaleY,
    });
    context.font = font;
  });
}

function fill(frame: FilmFrame, clip: Clip): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const scale = unit * frame.size;
  const last = clip.words[clip.words.length - 1]!;
  const rest = clip.words.slice(0, -1);
  const tilt = (since: number) => (((time - since) % WIGGLE_RATE) / WIGGLE_RATE >= 0.5 ? WIGGLE : 0);
  if (time >= last.start) {
    const text = upper(last.text);
    const share = width > height ? 0.6 : BIG_SHARE;
    const font = heavy(100);
    context.font = font;
    const metrics = context.measureText(text);
    const tall = metrics.actualBoundingBoxAscent + metrics.actualBoundingBoxDescent;
    const scaleX = (share * width) / metrics.width;
    const scaleY = Math.min((BIG_TALL * unit) / tall, scaleX * 1.2);
    const y = height * 0.4766 + (tall * scaleY) / 2 - metrics.actualBoundingBoxDescent * scaleY;
    const color = BIG_COLORS[clip.turn % BIG_COLORS.length]!;
    rocking(context, text, width / 2 - 0.02 * unit, y, font, color, tilt(last.start), scaleX, scaleY);
    return;
  }
  const letters = rest.reduce((sum, word) => sum + word.text.length, 0);
  let split = 1;
  let counted = rest[0]?.text.length ?? 0;
  while (split < rest.length - 1 && counted + rest[split]!.text.length <= letters / 2) {
    counted += rest[split]!.text.length;
    split += 1;
  }
  const rows = rest.length > 1 ? [rest.slice(0, split), rest.slice(split)] : [rest];
  let px = FILL_SIZE * scale;
  context.font = heavy(px);
  const widest = Math.max(
    ...rows.map((row) => context.measureText(row.map((word) => word.text).join(" ")).width),
  );
  if (widest > width * 0.92) px *= (width * 0.92) / widest;
  rows.forEach((row, at) => {
    const y = height * FILL_TOP + at * FILL_PITCH * scale;
    context.font = heavy(px);
    let cursor = width / 2 - context.measureText(row.map((word) => word.text).join(" ")).width / 2;
    row.forEach((word, place) => {
      context.font = heavy(px);
      const wide = context.measureText(word.text).width;
      const space = context.measureText(" ").width;
      if (time >= word.start) {
        const sway = tilt(clip.start) * 0.4 * (place % 2 ? 1 : -1);
        rocking(context, word.text, cursor + wide / 2, y, heavy(px), "#FFFFAE", sway);
      }
      cursor += wide + space;
    });
  });
}

export const clippedLabels: FilmLook = {
  id: "clipped-labels",
  name: "Clipped Labels",
  fonts: [print(100), heavy(100)],
  effects: [halftone(0.16, 0.16)],
  draw: (frame) => {
    if (clipCache?.lines !== frame.lines) clipCache = { lines: frame.lines, clips: clipsOf(frame.lines) };
    const clip = clipCache.clips.find((item) => frame.time >= item.start && frame.time < item.end);
    if (!clip) return;
    if (clip.kind === "labels") labels(frame, clip);
    else fill(frame, clip);
  },
};
