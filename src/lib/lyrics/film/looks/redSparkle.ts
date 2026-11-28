import { remember } from "../drift";
import { glow } from "../glow";
import {
  clamp01,
  easeOutQuad,
  fitFont,
  groupWords,
  lerp,
  paint,
  type FilmFrame,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { twinkles } from "../twinkle";

const small = (px: number) => `700 ${px}px Lexend`;
const big = (px: number) => `italic 900 ${px}px Fraunces`;
const RED: [number, number, number] = [232, 18, 22];
const BIG_RED = "#d10600";
const SIZE = 0.047;
const PITCH = 0.066;
const SPREAD = 0.0032;
const FADE = 0.17;

const groupsOf = remember((lines) => groupWords(lines, 10));

function wrap(
  context: CanvasRenderingContext2D,
  words: FilmWord[],
  font: string,
  room: number,
): FilmWord[][] {
  context.font = font;
  const rows: FilmWord[][] = [];
  for (const word of words) {
    const last = rows[rows.length - 1];
    const joined = last ? [...last.map((item) => item.text), word.text].join(" ") : word.text;
    if (last && context.measureText(joined).width <= room) last.push(word);
    else rows.push([word]);
  }
  return rows;
}

function letterSpots(context: CanvasRenderingContext2D, text: string, font: string, spacing: number) {
  context.save();
  context.font = font;
  context.letterSpacing = `${spacing}px`;
  const letters = Array.from(text);
  const spots = letters.map((letter, at) => ({
    letter,
    x: context.measureText(letters.slice(0, at).join("")).width,
  }));
  context.restore();
  return spots;
}

function spread(frame: FilmFrame, words: FilmWord[], start: number, end: number, key: string): void {
  const context = frame.context;
  const longest = words.map((word) => word.text).sort((a, b) => b.length - a.length)[0]!;
  const font = small(fitFont(context, longest, small, SIZE * frame.unit * frame.size, 0.84 * frame.width));
  const rows = wrap(context, words, font, 0.7 * frame.width);
  const fade = clamp01((end - frame.time) / FADE) ** 2;
  const widest = Math.max(...rows.map((row) => row.map((word) => word.text).join(" ").length), 1);
  const gap = Math.min((frame.time - start) * SPREAD * frame.unit, (0.2 * frame.width) / widest);
  rows.forEach((row, rowAt) => {
    const text = row.map((word) => word.text).join(" ");
    const spots = letterSpots(context, text, font, gap);
    context.save();
    context.font = font;
    context.letterSpacing = `${gap}px`;
    const width = context.measureText(text).width;
    context.restore();
    const left = (frame.width - width) / 2;
    const y = frame.height * 0.503 + (rowAt - (rows.length - 1) / 2) * PITCH * frame.unit * frame.size;
    let spot = 0;
    for (const word of row) {
      Array.from(word.text).forEach((_, at) => {
        const { letter, x } = spots[spot++]!;
        const begin = word.start + at * 0.03;
        const alpha = easeOutQuad(clamp01((frame.time - begin) / 0.2)) * fade;
        if (alpha <= 0) return;
        let color = "#ffffff";
        if (rowAt > 0) {
          const pale = begin + 0.35 + frame.rand(`${key}:${word.start}:${at}`) * 0.9;
          const white = clamp01((frame.time - pale) / 0.25);
          color = `rgb(${RED.map((part) => lerp(part, 255, white)).join(",")})`;
        }
        paint(context, letter, left + x, y, { font, align: "left", alpha, color });
      });
      spot++;
    }
  });
}

function finale(frame: FilmFrame, word: FilmWord, end: number): void {
  const context = frame.context;
  let px = 0.31 * frame.unit * frame.size;
  context.font = big(px);
  const width = context.measureText(word.text).width;
  if (width > 0.84 * frame.width) px *= (0.84 * frame.width) / width;
  const rise = easeOutQuad(clamp01((frame.time - word.start) / FADE));
  const fall = clamp01((end - frame.time) / FADE);
  paint(context, word.text, frame.width / 2, frame.height * 0.5, {
    font: big(px),
    color: BIG_RED,
    alpha: rise * fall * fall,
  });
}

export const redSparkle: FilmLook = {
  id: "red-sparkle",
  name: "Red Sparkle",
  fonts: [small(100), big(100)],
  effects: [glow(0.3, 0.27), twinkles({ size: 0.28, number: 0.15, rotate: 0.25, strength: 0.6 })],
  draw: (frame) => {
    const group = groupsOf(frame).find((item) => frame.time >= item.start && frame.time < item.end);
    if (!group) return;
    const line = Number(group.key.split(":")[0]);
    const last = group.words[group.words.length - 1]!;
    const owner = frame.lines.find((item) => item.index === line);
    if (group.end === owner?.end && line % 3 === 1 && group.words.length >= 3) {
      if (frame.time >= last.start) finale(frame, last, group.end);
      else spread(frame, group.words.slice(0, -1), group.start, last.start - 0.03, group.key);
      return;
    }
    spread(frame, group.words, group.start, group.end, group.key);
  },
};
