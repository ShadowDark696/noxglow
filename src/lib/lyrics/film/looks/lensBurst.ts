import { glow } from "../glow";
import { clamp01, paint, upper, type FilmFrame, type FilmLine, type FilmLook, type FilmWord } from "../kit";
import { contour, warped, type Warp } from "../lens";

interface Card {
  kind: "whole" | "words";
  start: number;
  end: number;
  rows: FilmWord[][];
  color: string;
  key: string;
  followed: boolean;
}

const WHOLE_COLORS = ["rgb(244, 62, 18)", "rgb(230, 212, 140)", "rgb(251, 247, 98)"];
const PALE = "rgb(236, 240, 240)";
const ROW_LETTERS = 14;
const LINGER = 0.3;
const WHOLE_LINES = 3;
const WHOLE_SIZE = 0.0642;
const NARROW = 0.96;
const WHOLE_PITCH = 0.0713;
const WORD_SIZE = 0.0645;
const WORD_PITCH = 0.0947;
const WORD_GAP = 0.34;
const CENTER_X = 0.49;
const CENTER_Y = 0.5;
const WORD_MIDDLE = 0.495;
const SWAY_X = 0.0098;
const SWAY_Y = 0.017;
const STEPS = [0, 4, 8, 12, 16, 20, 24, 28, 31, 34, 37, 40, 43, 46, 49, 52, 58, 64].map(
  (value) => value / 64,
);
const ZOOMS = [9, 6, 4.3, 3.5, 2.9, 2.28, 1.87, 1.6, 1.48, 1.35, 1.25, 1.18, 1.12, 1.07, 1.04, 1.02, 1, 1];
const BARRELS = [-7, -7, -6, -6, -5, -3.5, -2.8, -2.2, -1.8, -1.4, -1, -0.7, -0.4, -0.2, 0, 0, 0, 0];
const LONGEST = 64 / 30;

const wide = (px: number) => `${px}px Montserrat`;
const roundFor = (text: string) =>
  /[şŞİğĞ]/.test(text) ? (px: number) => `${px}px Quicksand` : (px: number) => `${px}px Fredoka`;

let warps: Warp[] = [];
let cache: { lines: FilmLine[]; cards: Card[] } | null = null;
const sheets: OffscreenCanvas[] = [];

function rowsOf(words: FilmWord[]): FilmWord[][] {
  const rows: FilmWord[][] = [];
  let row: FilmWord[] = [];
  let letters = 0;
  for (const word of words) {
    if (row.length && letters + 1 + word.text.length > ROW_LETTERS) {
      rows.push(row);
      row = [];
      letters = 0;
    }
    letters += word.text.length + (row.length ? 1 : 0);
    row.push(word);
  }
  if (row.length) rows.push(row);
  return rows;
}

function cardsOf(lines: FilmLine[]): Card[] {
  const cards: Card[] = [];
  let colorAt = 0;
  for (const line of lines) {
    if (!line.words.length) continue;
    const kind = line.index % 5 < WHOLE_LINES ? "whole" : "words";
    const rows = rowsOf(line.words);
    const made: Card[] = [];
    for (let at = 0; at < rows.length; at += 2) {
      const pair = rows.slice(at, at + 2);
      made.push({
        kind,
        start: pair[0]![0]!.start,
        end: line.end,
        rows: pair,
        color: kind === "whole" ? WHOLE_COLORS[colorAt++ % WHOLE_COLORS.length]! : PALE,
        key: `${line.index}:${at}`,
        followed: false,
      });
    }
    made.forEach((card, at) => {
      const next = made[at + 1];
      if (next) card.end = next.start;
    });
    cards.push(...made);
  }
  cards.forEach((card, at) => {
    const next = cards[at + 1];
    card.followed = !!(next && next.start - card.end < 0.5);
  });
  return cards;
}

function sheet(number: number, width: number, height: number): OffscreenCanvasRenderingContext2D {
  const old = sheets[number];
  if (!old || old.width !== width || old.height !== height)
    sheets[number] = new OffscreenCanvas(width, height);
  const context = sheets[number]!.getContext("2d")!;
  context.clearRect(0, 0, width, height);
  return context;
}

function curve(values: number[], at: number): number {
  let step = 0;
  while (step < STEPS.length - 2 && at > STEPS[step + 1]!) step += 1;
  return (
    values[step]! +
    (values[step + 1]! - values[step]!) * clamp01((at - STEPS[step]!) / (STEPS[step + 1]! - STEPS[step]!))
  );
}

function whole(frame: FilmFrame, card: Card, number: number): Warp {
  const { width, height, unit, time } = frame;
  const scale = unit * frame.size;
  const context = sheet(number, width, height);
  const gone = card.end + LINGER;
  const length = Math.min(gone - card.start, LONGEST);
  const grown = clamp01((time - card.start) / length);
  const texts = card.rows.map((row) => upper(row.map((word) => word.text).join(" ")));
  let px = WHOLE_SIZE * scale;
  context.font = wide(px);
  const widest = Math.max(...texts.map((text) => context.measureText(text).width)) * NARROW;
  if (widest > width * 0.84) px *= (width * 0.84) / widest;
  const alpha = card.followed
    ? 1 - Math.pow(clamp01(1 - (gone - time) / length), 2.5)
    : 1 - clamp01((time - card.end) / LINGER);
  texts.forEach((text, at) => {
    const y = height * CENTER_Y + (at - (texts.length - 1) / 2) * WHOLE_PITCH * scale;
    paint(context as unknown as CanvasRenderingContext2D, text, width * CENTER_X, y, {
      font: wide(px),
      color: card.color,
      alpha,
      scaleX: NARROW,
      spacing: -0.05 * px * 0.2,
    });
  });
  const reach = Math.max(
    Math.min(widest, width * 0.9) / width,
    Math.max(...texts.map((text) => text.length)) / 22,
  );
  const zoom = Math.max(1, Math.min(curve(ZOOMS, grown), (width * 0.84) / widest));
  const barrel = curve(BARRELS, grown) * clamp01((0.6 - reach) / 0.1);
  return { canvas: sheets[number]!, strength: 0, x: CENTER_X, y: CENTER_Y, zoom, barrel };
}

function words(frame: FilmFrame, card: Card, out: Warp[]): void {
  const { width, height, unit, time, context } = frame;
  const scale = unit * frame.size;
  const font = roundFor(
    card.rows
      .flat()
      .map((word) => word.text)
      .join(""),
  );
  let px = WORD_SIZE * scale;
  context.font = font(px);
  const widths = card.rows.map((row) => row.map((word) => context.measureText(word.text).width));
  const rowWide = (at: number) =>
    widths[at]!.reduce((sum, value) => sum + value, 0) + WORD_GAP * px * (widths[at]!.length - 1);
  const widest = Math.max(...card.rows.map((_, at) => rowWide(at)));
  const fit = widest > width * 0.84 ? (width * 0.84) / widest : 1;
  px *= fit;
  const elapsed = time - card.start;
  const swayX = SWAY_X * unit * Math.sin(((elapsed - 0.6) * Math.PI * 2) / 1.2);
  const swayY = SWAY_Y * unit * Math.cos((elapsed * Math.PI * 2) / 4.8);
  card.rows.forEach((row, rowAt) => {
    let cursor = width * 0.5 - (rowWide(rowAt) * fit) / 2 + swayX;
    const y = height * WORD_MIDDLE + (rowAt - (card.rows.length - 1) / 2) * WORD_PITCH * scale + swayY;
    row.forEach((word, at) => {
      const size = widths[rowAt]![at]! * fit;
      const x = cursor + size / 2;
      cursor += size + WORD_GAP * px;
      if (time < word.start) return;
      const since = time - word.start;
      const length = word.end - word.start;
      const strength =
        120 *
        Math.max(0, length < 0.5 ? 1 - since / length : 1 - since * 2) *
        Math.min(1, (0.4 * width) / size);
      if (strength < 8 || out.length >= 2) {
        paint(context, word.text, x, y, { font: font(px), color: PALE });
        return;
      }
      const layer = sheet(out.length, width, height);
      paint(layer as unknown as CanvasRenderingContext2D, word.text, x, y, { font: font(px), color: PALE });
      out.push({
        canvas: sheets[out.length]!,
        strength,
        x: 0.5 + (x < width / 2 ? 0.05 : -0.05),
        y: 0.5 + (y < height / 2 ? 0.05 : -0.05),
      });
    });
  });
}

export const lensBurst: FilmLook = {
  id: "lens-burst",
  name: "Lens Burst",
  fonts: [wide(100), "100px Fredoka", "100px Quicksand"],
  effects: [warped(() => warps), contour({ range: 0.25, intensity: 0.28, speed: 0.28 }), glow(0.18, 0.18)],
  draw: (frame) => {
    if (cache?.lines !== frame.lines) cache = { lines: frame.lines, cards: cardsOf(frame.lines) };
    const out: Warp[] = [];
    for (const card of cache.cards) {
      if (
        card.kind === "whole" &&
        frame.time >= card.start &&
        frame.time < card.end + LINGER &&
        out.length < 2
      ) {
        out.push(whole(frame, card, out.length));
      }
      if (card.kind === "words" && frame.time >= card.start && frame.time < card.end) words(frame, card, out);
    }
    warps = out;
  },
};
