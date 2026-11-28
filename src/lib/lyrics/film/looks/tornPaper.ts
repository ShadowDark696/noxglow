import { paint, type FilmFrame, type FilmLine, type FilmLook, type FilmWord } from "../kit";
import { shaking } from "../shake";

type Kind = "dark" | "rows" | "scatter";

interface Tear {
  teeth: number;
  amp: number;
  side: number;
  comb: boolean;
  slant: number;
  top: number;
  bottom: number;
  wide: number;
  tall: number;
}

interface Page {
  kind: Kind;
  key: string;
  start: number;
  end: number;
  rows: FilmWord[][];
}

const TEARS: Tear[] = [
  {
    teeth: 9,
    amp: 0.035,
    side: 0.018,
    comb: false,
    slant: 0.03,
    top: 0.11,
    bottom: 0.13,
    wide: 1.5,
    tall: 2.05,
  },
  {
    teeth: 12,
    amp: 0.05,
    side: 0.012,
    comb: false,
    slant: -0.05,
    top: 0.13,
    bottom: 0.11,
    wide: 1.45,
    tall: 1.95,
  },
  { teeth: 22, amp: 0.05, side: 0.008, comb: false, slant: 0, top: 0.09, bottom: 0.1, wide: 1.5, tall: 2.25 },
  {
    teeth: 18,
    amp: 0.045,
    side: 0.008,
    comb: false,
    slant: 0.015,
    top: 0.1,
    bottom: 0.08,
    wide: 1.4,
    tall: 2.1,
  },
  {
    teeth: 14,
    amp: 0.06,
    side: 0.012,
    comb: false,
    slant: -0.02,
    top: 0.1,
    bottom: 0.1,
    wide: 1.35,
    tall: 1.8,
  },
  { teeth: 60, amp: 0.035, side: 0.004, comb: true, slant: 0, top: 0.08, bottom: 0.08, wide: 1.6, tall: 2.4 },
  {
    teeth: 16,
    amp: 0.05,
    side: 0.01,
    comb: false,
    slant: 0.02,
    top: 0.1,
    bottom: 0.11,
    wide: 1.32,
    tall: 1.72,
  },
];

const SPOTS: Record<number, { at: number[]; y: number[] }[]> = {
  1: [
    { at: [0], y: [0] },
    { at: [0], y: [0] },
  ],
  2: [
    { at: [-2.6, 2.6], y: [-3.2, 2.3] },
    { at: [-2.6, 2.6], y: [1.6, -3.4] },
  ],
  3: [
    { at: [-4.8, 1.8, 4.9], y: [-3.2, 2.3, -5.4] },
    { at: [-4.7, 2.2, 5.3], y: [1.6, -5.6, -0.7] },
  ],
};

const KINDS: Kind[] = ["dark", "rows", "scatter", "rows"];
const BOARD = 512;
const UNIT = 0.0717;
const LIGHT_SIZE = 0.083;
const DARK_SIZE = 0.076;
const ROW_PITCH = 0.181;
const GAP = 0.03;
const LIGHT_TALL = 1.1;
const DARK_TALL = 0.74;
const SALT = 6;
const ROW_LETTERS = 10;
const SCATTER_LETTERS = 8;

const handFor = (text: string) =>
  /[şŞıİğĞçÇöÖüÜ]/.test(text) ? (px: number) => `${px * 0.92}px Kalam` : (px: number) => `${px}px Gaegu`;

function takeLetters(words: FilmWord[], from: number, most: number, half: number): number {
  let count = 0;
  let at = from;
  while (at < words.length && count < most) {
    count += words[at]!.text.length;
    at += 1;
    if (count >= half) break;
  }
  return at;
}

function pagesOf(line: FilmLine, rand: (key: string) => number): Page[] {
  const words = line.words;
  if (!words.length) return [];
  const pages: Page[] = [];
  const add = (kind: Kind, rows: FilmWord[][]) =>
    pages.push({
      kind,
      key: `${line.index}:${pages.length}`,
      start: rows[0]![0]!.start,
      end: line.end,
      rows,
    });
  const half = words.reduce((sum, word) => sum + word.text.length, 0) / 2;
  let at = 0;
  while (at < words.length) {
    const left = words.length - at;
    if (left <= 2) {
      add("dark", [words.slice(at)]);
      at = words.length;
    } else if (left <= 4) {
      const take = Math.min(left, 3);
      add("scatter", [words.slice(at, at + take)]);
      at += take;
    } else {
      const kind = KINDS[Math.floor(rand(`page:${SALT}:${line.index}:${at}`) * KINDS.length)]!;
      if (kind === "dark") {
        add("dark", [[words[at]!]]);
        at += 1;
      } else if (kind === "scatter") {
        const end = Math.min(Math.max(takeLetters(words, at, SCATTER_LETTERS, half), at + 1), at + 3);
        add("scatter", [words.slice(at, end)]);
        at = end;
      } else {
        const first = takeLetters(words, at, ROW_LETTERS, half);
        const second = takeLetters(words, first, ROW_LETTERS, half);
        add(
          "rows",
          second > first ? [words.slice(at, first), words.slice(first, second)] : [words.slice(at, first)],
        );
        at = second;
      }
    }
  }
  pages.forEach((page, place) => {
    const next = pages[place + 1];
    if (next) page.end = next.start;
  });
  return pages;
}

function edge(
  context: OffscreenCanvasRenderingContext2D,
  tear: Tear,
  coin: (part: string, step: number) => number,
) {
  const bite = (part: string, step: number) =>
    tear.comb
      ? (step % 2 ? tear.amp : 0) * (0.6 + 0.4 * coin(part, step))
      : tear.amp * (coin(part, step) * 0.7 + coin(`${part}+`, Math.floor(step / 4)) * 0.8);
  const left = 0.06;
  const right = 0.94;
  const sides = 14;
  const body = 1 - tear.top - tear.bottom;
  context.beginPath();
  for (let step = 0; step <= tear.teeth; step++) {
    const along = step / tear.teeth;
    context.lineTo(
      (left + (right - left) * along) * BOARD,
      (tear.top + tear.slant * (along - 0.5) + bite("top", step)) * BOARD,
    );
  }
  for (let step = 1; step < sides; step++) {
    context.lineTo(
      (right - coin("right", step) * tear.side + tear.slant * 0.5) * BOARD,
      (tear.top + body * (step / sides)) * BOARD,
    );
  }
  for (let step = tear.teeth; step >= 0; step--) {
    const along = step / tear.teeth;
    context.lineTo(
      (left + (right - left) * along) * BOARD,
      (1 - tear.bottom - tear.slant * (along - 0.5) - bite("bottom", step)) * BOARD,
    );
  }
  for (let step = sides - 1; step > 0; step--) {
    context.lineTo(
      (left + coin("left", step) * tear.side - tear.slant * 0.5) * BOARD,
      (tear.top + body * (step / sides)) * BOARD,
    );
  }
  context.closePath();
}

function scrap(tear: Tear, number: number, rand: (key: string) => number, dark: boolean): OffscreenCanvas {
  const canvas = new OffscreenCanvas(BOARD, BOARD);
  const context = canvas.getContext("2d")!;
  const coin = (part: string, step: number) => rand(`tear:${number}:${part}:${step}`);
  edge(context, tear, coin);
  const shade = dark ? 24 : 236;
  context.fillStyle = `rgb(${shade},${shade},${shade})`;
  context.fill();
  context.globalCompositeOperation = "source-atop";
  for (let fiber = 0; fiber < 700; fiber++) {
    const x = coin("fx", fiber) * BOARD;
    const y = coin("fy", fiber) * BOARD;
    const tone = coin("fv", fiber);
    context.strokeStyle = dark
      ? `rgba(${tone > 0.5 ? "60,60,60" : "0,0,0"},0.25)`
      : `rgba(${tone > 0.55 ? "255,255,255" : "150,150,150"},${0.1 + 0.16 * coin("fa", fiber)})`;
    context.lineWidth = 1 + coin("fw", fiber) * 2;
    context.beginPath();
    context.moveTo(x, y);
    context.lineTo(x + (coin("fd", fiber) - 0.5) * 6, y + 12 + coin("fl", fiber) * 60);
    context.stroke();
  }
  context.globalCompositeOperation = "source-over";
  return canvas;
}

let scraps: { light: OffscreenCanvas[]; dark: OffscreenCanvas[] } | null = null;
let pageCache: { lines: FilmLine[]; pages: Page[] } | null = null;

function scrapsFor(rand: (key: string) => number) {
  scraps ??= {
    light: TEARS.map((tear, at) => scrap(tear, at, rand, false)),
    dark: TEARS.map((tear, at) => scrap(tear, at, rand, true)),
  };
  return scraps;
}

function pagesFor(frame: FilmFrame): Page[] {
  if (pageCache?.lines !== frame.lines) {
    pageCache = { lines: frame.lines, pages: frame.lines.flatMap((line) => pagesOf(line, frame.rand)) };
  }
  return pageCache.pages;
}

function draw(frame: FilmFrame): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const page = pagesFor(frame).find((item) => time >= item.start && time < item.end);
  if (!page) return;
  const papers = scrapsFor(frame.rand);
  const scale = unit * frame.size;
  const step = UNIT * scale;
  const dark = page.kind === "dark";
  const middle = width / 2;
  const centre = height / 2 + 0.03 * unit;
  const jiggle = Math.floor((time % 1) * 5);
  const side = page.key.split(":").reduce((sum, part) => sum + Number(part), 0) % 2;
  const hand = handFor(
    page.rows
      .flat()
      .map((word) => word.text)
      .join(""),
  );
  const tearOf = (row: number, place: number) =>
    Math.floor(frame.rand(`tear:${page.key}:${row}:${place}`) * TEARS.length);
  const gap = (dark ? 0 : GAP) * scale;
  const wideOf = (word: FilmWord, tear: Tear, px: number) => {
    context.font = hand(px);
    return context.measureText(word.text).width * tear.wide * 0.93 + px * 0.3;
  };
  const rowWide = (row: FilmWord[], at: number, px: number) =>
    row.reduce((sum, word, place) => sum + wideOf(word, TEARS[tearOf(at, place)]!, px), 0) +
    gap * (row.length - 1);
  let px = (dark ? DARK_SIZE : LIGHT_SIZE) * scale;
  const room = width - 0.05 * unit;
  page.rows.forEach((row, at) => {
    const need =
      page.kind === "scatter"
        ? Math.max(...row.map((word, place) => wideOf(word, TEARS[tearOf(at, place)]!, px))) * 2
        : rowWide(row, at, px);
    if (need > room) px *= room / need;
  });
  page.rows.forEach((row, at) => {
    let cursor = middle - rowWide(row, at, px) / 2;
    row.forEach((word, place) => {
      const number = tearOf(at, place);
      const tear = TEARS[number]!;
      const wide = wideOf(word, tear, px);
      let x = cursor + wide / 2;
      let y = centre;
      cursor += wide + gap;
      if (page.kind === "rows") y += (at - (page.rows.length - 1) / 2) * ROW_PITCH * scale;
      if (page.kind === "scatter") {
        const spot = SPOTS[Math.min(row.length, 3)]![side]!;
        x = middle + ((spot.at[place]! * width) / unit) * step;
        y += spot.y[place]! * step;
        x = Math.min(Math.max(x, wide / 2 + 0.02 * unit), width - wide / 2 - 0.02 * unit);
      }
      if (!dark) {
        const loose = frame.rand(`loose:${page.key}:${at}:${place}`) > 0.3 ? 1 : 0;
        x += (frame.rand(`jx:${page.key}:${place}:${at}:${jiggle}`) - 0.5) * 0.004 * scale * loose;
        y += (frame.rand(`jy:${page.key}:${place}:${at}:${jiggle}`) - 0.5) * 0.004 * scale * loose;
      }
      if (page.kind === "rows" && time < word.start) return;
      const tall = step * tear.tall * (dark ? DARK_TALL : LIGHT_TALL);
      const paper = dark ? papers.dark[number]! : papers.light[number]!;
      context.drawImage(paper, x - wide / 2, y - tall / 2, wide, tall);
      paint(context, word.text, x, y, { font: hand(px), color: dark ? "rgb(235,235,235)" : "rgb(20,20,20)" });
    });
  });
}

export const tornPaper: FilmLook = {
  id: "torn-paper",
  name: "Torn Paper",
  fonts: ["100px Gaegu", "100px Kalam"],
  effects: [shaking(0.01, 0.01)],
  draw,
};
