import { glow } from "../glow";
import { echo, framedFlash, storm } from "../haunt";
import {
  fitFont,
  paint,
  tween,
  upper,
  type FilmFrame,
  type FilmGroup,
  type FilmLine,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { bulge } from "../tube";

const tall = (px: number) => `600 ${px}px Oswald`;
const RED = "#ff0006";
const CAP = 0.81;
const MOST = 2.7;

const said = (words: FilmWord[]) => upper(words.map((word) => word.text).join(" "));
const grow = (elapsed: number, length: number, ease = (v: number) => v) =>
  tween(elapsed, length, 1, MOST, ease);

function chunks(lines: FilmLine[], most: number, letters: number): FilmGroup[] {
  return lines.flatMap((line) => {
    const rows: FilmWord[][] = [];
    for (const word of line.words) {
      const last = rows[rows.length - 1];
      const count = last ? last.reduce((sum, one) => sum + one.text.length, 0) : 0;
      if (last && last.length < most && count + word.text.length <= letters) last.push(word);
      else rows.push([word]);
    }
    return rows.map((words, at) => ({
      key: `${line.index}:${at}`,
      start: words[0]!.start,
      end: rows[at + 1]?.[0]!.start ?? line.end,
      words,
    }));
  });
}

function stretched(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  px: number,
  stretch: number,
  color: string,
) {
  paint(context, text, x, y + px * CAP * 0.5 * stretch, {
    font: tall(px),
    color,
    scaleY: stretch,
    baseline: "alphabetic",
    spacing: px * -0.05,
  });
}

function shredded(frame: FilmFrame, text: string, px: number, stretch: number, elapsed: number) {
  const context = frame.context;
  context.font = tall(px);
  const width = context.measureText(text).width;
  const hard = elapsed < 1.5 / 30 ? 1 : 0.12;
  const strip = 0.006 * frame.unit;
  const left = frame.width / 2 - width / 2;
  for (let at = 0; at * strip < width; at++) {
    const coin = frame.rand(`shred:${at}:${text}`);
    const other = frame.rand(`shred2:${at}:${text}`);
    if (hard === 1 && coin < 0.25) continue;
    const reach = hard * other * other * 0.4 * frame.unit;
    context.save();
    context.beginPath();
    context.rect(left + at * strip, 0, strip * 0.8, frame.height);
    context.clip();
    stretched(
      context,
      text,
      frame.width / 2,
      frame.height / 2 - reach / 2 + hard * coin * 0.05 * frame.unit,
      px,
      stretch + reach / (px * CAP),
      RED,
    );
    context.restore();
  }
}

function single(frame: FilmFrame, row: FilmGroup, share: number, color: string, length: number) {
  const context = frame.context;
  const text = said(row.words);
  const px = fitFont(context, text, tall, share * frame.unit * frame.size, 0.86 * frame.width);
  const elapsed = frame.time - row.start;
  if (color === RED && elapsed < 2.5 / 30) return shredded(frame, text, px, 1.5, elapsed);
  const stretch =
    color === RED
      ? elapsed < 0.1
        ? 1.5
        : 2.2 + 0.5 * Math.min((elapsed - 0.1) / 0.4, 1)
      : grow(elapsed, length);
  stretched(context, text, frame.width / 2, frame.height / 2, px, stretch, color);
}

function behind(frame: FilmFrame, row: FilmGroup) {
  const context = frame.context;
  const last = row.words[row.words.length - 1]!;
  if (frame.time >= last.start) {
    const text = upper(last.text);
    const px = fitFont(context, text, tall, 0.2 * frame.unit * frame.size, 0.55 * frame.width);
    const stretch = Math.min((0.46 * Math.min(frame.height, frame.unit * 1.2) * frame.size) / (px * CAP), 6);
    stretched(context, text, frame.width / 2, frame.height * 0.525, px, stretch, "#fff");
  }
  const text = said(row.words);
  const px = fitFont(context, text, tall, 0.086 * frame.unit * frame.size, 0.8 * frame.width);
  stretched(
    context,
    text,
    frame.width / 2,
    frame.height * 0.51,
    px,
    Math.min(1 + (frame.time - row.start) * 8.5, MOST),
    RED,
  );
}

function spread(frame: FilmFrame, row: FilmGroup) {
  const context = frame.context;
  const words = row.words;
  const head = words[0]!.text.length <= 2 && words.length > 2 ? 2 : 1;
  const tail = words[words.length - 2]!.text.length <= 3 && words.length - head > 2 ? 2 : 1;
  const parts = [
    words.slice(0, head),
    words.slice(head, words.length - tail),
    words.slice(words.length - tail),
  ].filter((part) => part.length);
  const sizes = parts.map((_, at) => (at === 0 ? 2 : 1.4));
  const gap = 0.5;
  context.font = tall(100);
  const total =
    parts.reduce((sum, part, at) => sum + context.measureText(said(part)).width * sizes[at]! * 0.94, 0) +
    gap * 100 * (parts.length - 1);
  const scale = (0.69 * Math.min(frame.width, frame.unit * 1.25) * frame.size * 100) / total;
  let x = frame.width / 2 - (total * scale) / 200;
  parts.forEach((part, at) => {
    const px = scale * sizes[at]!;
    context.font = tall(100);
    const width = context.measureText(said(part)).width * (px / 100) * 0.94;
    const stretch = at === 0 ? grow(frame.time - row.start, Math.max(row.end - row.start, 0.6)) : 1;
    if (frame.time >= part[0]!.start)
      stretched(context, said(part), x + width / 2, frame.height / 2, px, stretch, RED);
    x += width + gap * scale;
  });
}

const flash = echo({ size: 0.2, blur: 0.2, luminance: 0.4, chromatic: 0.3333, speed: 0.3333 });

export const horrorStretch: FilmLook = {
  id: "horror-stretch",
  name: "Horror Stretch",
  fonts: [tall(100)],
  effects: [bulge(0.21), framedFlash(flash, 0.4, 0.1), storm(0.33), glow(0.3, 0.4)],
  draw: (frame) => {
    const rows = chunks(frame.lines, 5, 22);
    const at = rows.findIndex((row) => frame.time >= row.start && frame.time < row.end);
    if (at < 0) return;
    const row = rows[at]!;
    if (row.words.length >= 4) return spread(frame, row);
    const turn = at % 4;
    if (turn === 0) single(frame, row, 0.072, "#fff", Math.max(row.end - row.start, 0.4) * 1.6);
    else if (turn === 2) single(frame, row, 0.122, RED, 0.2);
    else behind(frame, row);
  },
};
