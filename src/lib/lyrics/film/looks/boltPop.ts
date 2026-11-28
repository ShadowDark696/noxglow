import { boltStorm, steppedTime } from "../bolts";
import {
  groupAt,
  groupWords,
  paint,
  startedCount,
  upper,
  type FilmFrame,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { remember } from "../drift";
import { ripple } from "../sweep";

const PINK = "#e62872";
const PALE = "#f5e2ec";
const LINE_COLORS = [PALE, PALE, PINK, PALE, PINK, PALE, PALE, PALE, PALE];
const ROW_COLORS = [PINK, PALE, PINK, PALE, PALE];
const STEP = 1 / 6;
const OFFSET = 0.1;
const NARROW = 0.8;
const ALONE_NARROW = 0.92;
const STACK = 0.2;

const family = (text: string) => (/[şŞİğĞ]/.test(text) ? "Luckiest Guy" : "Lilita One");
const chunky = (px: number, text: string) => `400 ${px}px '${family(text)}'`;
const shout = (text: string) => upper(text).replace(/I/g, "i");
const stepped = (time: number) => Math.floor((time - OFFSET) / STEP + 1e-4) * STEP + OFFSET + 0.001;
const groupsOf = remember((lines) => groupWords(lines, 6));

function measured(context: CanvasRenderingContext2D, text: string, px: number, narrow: number): number {
  context.font = chunky(px, text);
  return context.measureText(text).width * narrow;
}

function alone(frame: FilmFrame, word: FilmWord, color: string): void {
  const context = frame.context;
  const text = shout(word.text);
  let px = 0.235 * frame.unit * frame.size;
  const width = measured(context, text, px, ALONE_NARROW);
  if (width > 0.8 * frame.width) px *= (0.8 * frame.width) / width;
  paint(context, text, frame.width * 0.5, frame.height * 0.5, {
    font: chunky(px, text),
    color,
    scaleX: ALONE_NARROW,
    rotate: (frame.rand(`tilt:${word.start}`) - 0.5) * 0.06,
  });
}

function oneRow(frame: FilmFrame, words: FilmWord[], time: number, color: string): void {
  const context = frame.context;
  const line = words.map((word) => word.text).join(" ");
  let px = 0.15 * frame.unit * frame.size;
  context.font = chunky(px, line);
  let squeeze = (0.7 * frame.width) / Math.max(context.measureText(line).width, 1);
  if (squeeze > 1.05) squeeze = 1.05;
  if (squeeze < 0.72) {
    px *= squeeze / 0.72;
    squeeze = 0.72;
  }
  context.font = chunky(px, line);
  const left = frame.width * 0.48 - (context.measureText(line).width * squeeze) / 2;
  const shown = startedCount(words, time);
  let before = "";
  words.forEach((word, at) => {
    context.font = chunky(px, line);
    const x = left + context.measureText(before).width * squeeze;
    before += `${word.text} `;
    if (at < shown) {
      paint(context, word.text, x, frame.height * 0.485, {
        font: chunky(px, line),
        color,
        scaleX: squeeze,
        align: "left",
      });
    }
  });
}

function column(frame: FilmFrame, words: FilmWord[], time: number): void {
  const context = frame.context;
  const texts = words.map((word) => shout(word.text));
  let px = STACK * frame.unit * frame.size;
  const widest = Math.max(...texts.map((text) => measured(context, text, px, NARROW)));
  if (widest > 0.8 * frame.width) px *= (0.8 * frame.width) / widest;
  const pitch = 0.232 * frame.unit * (px / (STACK * frame.unit * frame.size)) * frame.size;
  const shown = startedCount(words, time);
  texts.forEach((text, at) => {
    if (at >= shown) return;
    const y = frame.height * 0.5 + (at - (words.length - 1) / 2) * pitch;
    const drop = at === 0 ? Math.max(1 - (time - words[0]!.start) / 0.17, 0) : 0;
    paint(context, text, frame.width / 2, y + drop * 0.1 * frame.unit, {
      font: chunky(px, text),
      color: at === shown - 1 || drop > 0 ? PINK : PALE,
      scaleX: NARROW,
      alpha: 1 - drop * 0.5,
    });
  });
}

function zigzag(frame: FilmFrame, words: FilmWord[], time: number, key: string): void {
  const context = frame.context;
  const rows: FilmWord[][] = [];
  words.forEach((word, at) => {
    const last = rows[rows.length - 1];
    if (last && last.length === 1 && last[0]!.text.length === 1 && at > 0) last.push(word);
    else rows.push([word]);
  });
  const texts = rows.map((row) => shout(row.map((word) => word.text).join(" ")));
  let px = 0.16 * frame.unit * frame.size;
  const widest = Math.max(...texts.map((text) => measured(context, text, px, NARROW)));
  if (widest > 0.66 * frame.width) px *= (0.66 * frame.width) / widest;
  const fit = Math.min(1, 0.86 / Math.max(rows.length * 0.17, 0.01));
  px *= fit;
  const pitch = 0.17 * frame.unit * fit * (px / (0.16 * frame.unit * frame.size * fit));
  rows.forEach((row, at) => {
    const shown = startedCount(row, time);
    if (!shown) return;
    const y = frame.height * 0.53 + (at - (rows.length - 1) / 2) * pitch;
    const shift = (at % 2 ? 1 : -1) * (0.03 + frame.rand(`${key}:${at}`) * 0.1) * frame.unit;
    const full = texts[at]!;
    const sung = shout(
      row
        .slice(0, shown)
        .map((word) => word.text)
        .join(" "),
    );
    const x = frame.width / 2 + shift - measured(context, full, px, NARROW) / 2;
    paint(context, sung, x, y, {
      font: chunky(px, full),
      color: ROW_COLORS[at % ROW_COLORS.length]!,
      scaleX: NARROW,
      align: "left",
    });
  });
}

export const boltPop: FilmLook = {
  id: "bolt-pop",
  name: "Bolt Pop",
  fonts: ["400 100px 'Lilita One'", "400 100px 'Luckiest Guy'"],
  effects: [
    steppedTime(ripple({ speed: 0.66, size: 0.3, intensity: 0, distortion: 0.45 }), STEP, OFFSET),
    boltStorm(0.68, PINK, "#f1dde8"),
  ],
  draw: (frame) => {
    const time = stepped(frame.time);
    const group = groupAt(groupsOf(frame), time);
    if (!group) return;
    const line = Number(group.key.split(":")[0]);
    const count = group.words.length;
    const color = LINE_COLORS[line % LINE_COLORS.length]!;
    if (count === 1) alone(frame, group.words[0]!, color);
    else if (count >= 4) zigzag(frame, group.words, time, group.key);
    else if (count === 3 && line % 2 === 1) column(frame, group.words, time);
    else oneRow(frame, group.words, time, color);
  },
};
