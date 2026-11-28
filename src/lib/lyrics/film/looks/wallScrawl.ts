import { sheen } from "../effects";
import { echo } from "../haunt";
import { clamp01, paint, upper, type FilmFrame, type FilmLine, type FilmLook, type FilmWord } from "../kit";
import { scrawledWall } from "../wall";

interface Row {
  words: FilmWord[];
  size: number;
  y: number;
  align?: "before" | "after";
}

interface Shot {
  start: number;
  end: number;
  rows: Row[];
  together: boolean;
}

const SIZE = 0.0848;
const INK = "rgb(245, 247, 242)";
const CAP = 0.643;
const NARROW = 0.79;
const TIGHT = 0.05;
const LOOSE = 0.3;

const stencil = (px: number) => `${px}px "Black Ops One"`;

const three = (words: FilmWord[]): Row[] => [
  { words: [words[0]!], size: 1.5, y: -0.1523 },
  { words: [words[1]!], size: 1.5, y: 0 },
  { words: [words[2]!], size: 1.5, y: 0.1523 },
];
const bigMiddle = (words: FilmWord[]): Row[] => [
  { words: [words[0]!], size: 1, y: -0.2812, align: "before" },
  { words: [words[1]!], size: 3, y: -0.085 },
  { words: [words[2]!], size: 1, y: 0.1045, align: "after" },
];
const bigLast = (words: FilmWord[]): Row[] => [
  { words: [words[0]!, words[1]!], size: 1, y: -0.2461 },
  { words: [words[2]!], size: 2.6, y: 0.2129 },
];
const single = (words: FilmWord[]): Row[] => [{ words, size: 1.5, y: 0 }];
const LAYOUTS = [bigLast, three, bigMiddle];

let cache: { lines: FilmLine[]; shots: Shot[] } | null = null;

function shotsOf(lines: FilmLine[]): Shot[] {
  const shots: Shot[] = [];
  let turn = 0;
  for (const line of lines) {
    const made: Shot[] = [];
    let at = 0;
    const take = (count: number, layout: (words: FilmWord[]) => Row[], together: boolean) => {
      const words = line.words.slice(at, at + count);
      made.push({ start: words[0]!.start, end: line.end, rows: layout(words), together });
      at += count;
    };
    while (at < line.words.length) {
      const left = line.words.length - at;
      if (left <= 2) take(left, single, true);
      else if (left === 4) {
        take(2, single, true);
        take(2, single, true);
      } else {
        take(3, LAYOUTS[turn % LAYOUTS.length]!, false);
        turn += 1;
      }
    }
    made.forEach((shot, place) => {
      const next = made[place + 1];
      if (next) shot.end = next.start;
    });
    shots.push(...made);
  }
  return shots;
}

const spacing = (row: Row) =>
  row.words.reduce((sum, word) => sum + word.text.length, 0) <= 7 ? TIGHT : LOOSE;

function rowWidth(context: CanvasRenderingContext2D, row: Row, px: number): number {
  context.font = stencil(px);
  return (
    row.words.reduce((sum, word) => sum + context.measureText(upper(word.text)).width * NARROW, 0) +
    px * spacing(row) * (row.words.length - 1)
  );
}

function chipped(frame: FilmFrame, text: string, x: number, y: number, px: number): void {
  const context = frame.context;
  const tall = px * CAP;
  const letters = Array.from(text);
  context.save();
  context.globalCompositeOperation = "destination-out";
  context.fillStyle = "#000";
  letters.forEach((letter, at) => {
    context.font = stencil(px);
    const left = context.measureText(letters.slice(0, at).join("")).width * NARROW;
    const wide = context.measureText(letter).width * NARROW;
    for (let chip = 0; chip < 7; chip++) {
      const key = `${letter}:${chip}`;
      const cx = x + left + frame.rand(`cx:${key}`) * wide;
      const edge = chip < 3;
      const cy = y - (edge ? (frame.rand(`ce:${key}`) > 0.5 ? 0.02 : 0.97) : frame.rand(`cy:${key}`)) * tall;
      const radius = (0.012 + frame.rand(`cr:${key}`) * frame.rand(`cs:${key}`) * 0.035) * tall;
      context.beginPath();
      context.arc(cx, cy, radius, 0, Math.PI * 2);
      context.fill();
    }
  });
  context.restore();
}

function draw(frame: FilmFrame): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  if (cache?.lines !== frame.lines) cache = { lines: frame.lines, shots: shotsOf(frame.lines) };
  const shot = cache.shots.find((item) => time >= item.start && time < item.end);
  if (!shot) return;
  const scale = unit * frame.size;
  const middle = height * 0.4952;
  let fit = 1;
  for (const row of shot.rows) {
    const need = rowWidth(context, row, (row.size * SIZE * scale) / CAP);
    if (need * fit > width * 0.95) fit = (width * 0.95) / need;
  }
  const pxOf = (row: Row) => (row.size * SIZE * scale * fit) / CAP;
  const biggest = shot.rows.reduce((most, row) => (row.size > most.size ? row : most));
  const biggestWide = rowWidth(context, biggest, pxOf(biggest));
  for (const row of shot.rows) {
    const px = pxOf(row);
    const wide = rowWidth(context, row, px);
    let x = width / 2 - wide / 2;
    if (row.align === "before") x = width / 2 - biggestWide / 2 - 0.0254 * scale;
    if (row.align === "after") x = width / 2 + biggestWide / 2 + 0.0254 * scale - wide;
    const y = middle + row.y * scale + (row.size * SIZE * scale * fit) / 2;
    row.words.forEach((word, at) => {
      const text = upper(word.text);
      context.font = stencil(px);
      const step =
        context.measureText(text).width * NARROW + (at < row.words.length - 1 ? px * spacing(row) : 0);
      const lead = shot.together ? row.words[0]! : word;
      const grown = (time - lead.start) / Math.max(lead.end - lead.start, 0.05);
      if (time >= lead.start) {
        paint(context, text, x, y, {
          font: stencil(px),
          color: INK,
          align: "left",
          baseline: "alphabetic",
          scaleX: NARROW,
          alpha: clamp01(grown * 4),
        });
        chipped(frame, text, x, y, px);
      }
      x += step;
    });
  }
}

const smeared = echo({ luminance: 0.28, size: 0.15, chromatic: 0.07, blur: 1, speed: 0.3333 });

export const wallScrawl: FilmLook = {
  id: "wall-scrawl",
  name: "Wall Scrawl",
  fonts: [stencil(100), "100px Kalam"],
  effects: [
    sheen(0.7, 0.55),
    (kit, input, frame) => smeared(kit, input, { ...frame, time: Math.max(frame.time - 1 / 30, 0) }),
    scrawledWall({ intensity: 0.21, filter: 0.3, speed: 0.22 }),
  ],
  draw,
};
