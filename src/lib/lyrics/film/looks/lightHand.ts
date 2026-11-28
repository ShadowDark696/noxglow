import { wobble } from "../effects";
import {
  clamp01,
  lerp,
  paint,
  type FilmFrame,
  type FilmGroup,
  type FilmLine,
  type FilmLook,
  type Ink,
} from "../kit";

const NEEDS_ROUND = /[şŞıİğĞçÇöÖüÜ]/;
const printed = (px: number, weight = 700) => `${weight} ${px}px Gaegu`;
const rounded = (px: number, weight = 700) => `${weight} ${px}px Mali`;
const faceFor = (text: string, px: number, weight = 700) =>
  NEEDS_ROUND.test(text) ? rounded(px, weight) : printed(px, weight);

const SIZE = 0.089;
const SPACING = 0.1;
const LETTER_PACE = 0.045;
const LAST_LETTER_PACE = 0.015;
const MOST_WORDS = 3;
const MOST_LETTERS = 16;
const UNDER_BLUR = 0.0075;
const UNDER_COLOR = "rgb(120,120,180)";
const LEAVE_SHARE = 0.4;
const LEAVE_LONGEST = 0.7;
const GHOST_GROW = 0.35;
const GHOST_SCALE = 1.48;
const GHOST_SKEW = -0.15;
const GHOST_X = 0.115;
const GHOST_Y = 0.05;
const GHOST_FROM_X = -0.04;
const GHOST_FROM_Y = -0.058;
const GHOST_SHARP = 0.004;
const GHOST_SOFT = 0.012;
const GHOST_LIGHT: [number, number][] = [
  [0, 170],
  [0.5, 170],
  [0.62, 137],
  [0.77, 107],
  [0.92, 24],
  [1, 8],
];

function phrases(line: FilmLine): FilmGroup[] {
  const out: FilmGroup[] = [];
  for (const word of line.words) {
    const last = out[out.length - 1];
    const length = last ? last.words.map((one) => one.text).join(" ").length + 1 + word.text.length : 0;
    if (last && last.words.length < MOST_WORDS && length <= MOST_LETTERS) last.words.push(word);
    else {
      if (last) last.end = word.start;
      out.push({ key: `${line.index}:${out.length}`, start: word.start, end: line.end, words: [word] });
    }
  }
  return out;
}

function ghostLight(progress: number): number {
  const next = GHOST_LIGHT.findIndex(([at]) => progress < at);
  if (next <= 0) return GHOST_LIGHT[GHOST_LIGHT.length - 1]![1];
  const [fromAt, from] = GHOST_LIGHT[next - 1]!;
  const [toAt, to] = GHOST_LIGHT[next]!;
  return lerp(from, to, (progress - fromAt) / (toAt - fromAt));
}

function ghost(
  frame: FilmFrame,
  text: string,
  font: string,
  spacing: number,
  progress: number,
  since: number,
  unit: number,
) {
  const context = frame.context;
  const grow = clamp01(since / GHOST_GROW);
  const settle = grow * grow * (3 - 2 * grow);
  const alpha = clamp01(progress / 0.55) ** 1.5 * (1 - clamp01((progress - 0.5) / 0.5) ** 1.6);
  const x = frame.width / 2 + GHOST_X * frame.width + GHOST_FROM_X * unit * (1 - settle);
  const y = frame.height / 2 + GHOST_Y * unit + GHOST_FROM_Y * unit * (1 - settle);
  const ink: Ink = { font, spacing, alpha, skewX: GHOST_SKEW, scaleX: GHOST_SCALE, scaleY: GHOST_SCALE };
  const light = Math.round(ghostLight(progress));
  context.save();
  context.filter = `blur(${(GHOST_SOFT * unit).toFixed(1)}px)`;
  paint(context, text, x, y, { ...ink, color: "rgb(16,16,30)" });
  context.filter = `blur(${(GHOST_SHARP * unit).toFixed(1)}px)`;
  paint(context, text, x, y, { ...ink, color: `rgb(${light},${light},${Math.min(255, light + 28)})` });
  context.restore();
}

export const lightHand: FilmLook = {
  id: "light-hand",
  name: "Light Hand",
  fonts: [printed(100), rounded(100), printed(100, 400), rounded(100, 400)],
  effects: [wobble(0.0028, 0.0006)],
  draw: (frame) => {
    const context = frame.context;
    const unit = frame.unit * frame.size;
    const line = frame.lines.find((one) => frame.time >= one.start && frame.time < one.end);
    if (!line || !line.words.length) return;
    const groups = phrases(line);
    const final = groups[groups.length - 1]!;
    const leave = Math.min(LEAVE_LONGEST, LEAVE_SHARE * (line.end - final.start));
    const since = frame.time - (line.end - leave);
    const progress = since >= 0 ? since / leave : 0;
    const group = groups.find((one) => frame.time >= one.start && frame.time < one.end);
    if (!group) return;
    const text = group.words.map((word) => word.text).join(" ");
    let px = SIZE * unit;
    context.font = faceFor(text, px);
    context.letterSpacing = `${SPACING * px}px`;
    const room = 0.82 * frame.width;
    const measured = context.measureText(text).width;
    if (measured > room) px *= room / measured;
    const font = faceFor(text, px);
    const spacing = SPACING * px;
    context.font = font;
    context.letterSpacing = `${spacing}px`;
    const left = frame.width / 2 - context.measureText(text).width / 2;
    const y = frame.height / 2;
    if (since >= 0) ghost(frame, text, faceFor(text, px, 400), spacing, progress, since, unit);
    const alpha = 1 - clamp01((progress - 0.15) / 0.4);
    if (alpha <= 0) return;
    const together = group.words.some((word, at) => at > 0 && word.start === group.words[at - 1]!.start);
    const shown: [string, number][] = [];
    let written = "";
    let complete = true;
    group.words.forEach((word, at) => {
      const pace = at === group.words.length - 1 ? LAST_LETTER_PACE : LETTER_PACE;
      const step = together ? 0 : Math.min(pace, Math.max(word.end - word.start, 0.001) / word.text.length);
      [...word.text].forEach((letter, index) => {
        const x = left + context.measureText(written).width;
        written += letter;
        if (frame.time >= word.start + index * step) shown.push([letter, x]);
        else complete = false;
      });
      written += " ";
    });
    if (complete) {
      context.save();
      context.filter = `blur(${(UNDER_BLUR * unit).toFixed(1)}px)`;
      paint(context, text, left, y, { font, align: "left", spacing, color: UNDER_COLOR, alpha });
      context.restore();
    }
    if (since >= 0) context.globalCompositeOperation = "lighter";
    for (const [letter, x] of shown) paint(context, letter, x, y, { font, align: "left", spacing, alpha });
    context.globalCompositeOperation = "source-over";
  },
};
