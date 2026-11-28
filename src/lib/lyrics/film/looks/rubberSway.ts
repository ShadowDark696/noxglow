import { spoken } from "../drift";
import {
  clamp01,
  easeOutQuad,
  fitFont,
  paint,
  tween,
  upper,
  type FilmFrame,
  type FilmLine,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { melt, stock } from "../sweep";

const rubber = (px: number) => `800 ${px}px 'Libre Franklin'`;
const CAP = 0.74;
const WHITE = "#fff";
const ACCENTS = new Map([
  [0, "#f0660c"],
  [3, "#873206"],
  [6, "#4e8b24"],
  [10, "#0f0fc1"],
  [13, "#ad090d"],
  [16, "#d1d763"],
  [19, "#c525c3"],
  [22, "#3795db"],
]);
const SPOTS = [
  [0, 0.05],
  [0, -0.05],
  [0.03, 0.03],
  [-0.03, -0.03],
  [0, 0],
];

interface Motion {
  dx?: number;
  dy?: number;
  alpha?: number;
  zoom?: number;
}

const hue = (order: number) => ACCENTS.get(order % 25) ?? WHITE;

function swaying(
  frame: FilmFrame,
  text: string,
  x: number,
  y: number,
  px: number,
  stretch: number,
  color: string,
  coin: number,
  motion: Motion,
) {
  const context = frame.context;
  context.font = rubber(px);
  const width = context.measureText(text).width;
  const turn = coin * 6.28;
  const zoom = motion.zoom ?? 1;
  let before = "";
  Array.from(text).forEach((letter, at) => {
    const left = context.measureText(before).width;
    const own = context.measureText(letter).width;
    before += letter;
    const offset = (left + own / 2 - width / 2) * zoom;
    const bob = Math.sin(at * 2.3 + frame.time * 7 + turn) * 0.021 * frame.unit * frame.size;
    const swell = 1 + 0.2 * Math.sin(at * 3.3 - frame.time * 4.4 + turn * 2);
    paint(context, letter, x + offset + (motion.dx ?? 0), y + bob + (motion.dy ?? 0), {
      font: rubber(px),
      color,
      alpha: motion.alpha ?? 1,
      rotate: 0.085 * Math.sin(at * 1.7 + frame.time * 3.9 + turn * 3),
      scaleX: swell * zoom,
      scaleY: swell * stretch * zoom,
    });
  });
}

const flat = (order: number) => order > 0 && (order % 7 === 0 || order % 7 === 3);
const leaves = (order: number) => order < 2 || order % 7 === 3;
const pops = (order: number) => order % 16 === 8;

function motion(frame: FilmFrame, word: FilmWord, fall: number, order: number): Motion {
  const out = leaves(order) ? clamp01(1 - (word.end - frame.time) / 0.1) : 0;
  return {
    dy: out * out * fall,
    alpha: tween(out, 1, 1, 0) * tween(frame.time - word.start, 0.03, 0.2, 1),
    zoom: pops(order) ? tween(frame.time - word.start, 0.14, 7, 1, easeOutQuad) : 1,
  };
}

function alone(frame: FilmFrame, word: FilmWord, order: number, line: FilmLine) {
  const context = frame.context;
  const text = upper(word.text);
  const stretch = flat(order) ? 0.67 : 2;
  const px = fitFont(context, text, rubber, 0.15 * frame.unit * frame.size, 0.72 * frame.width);
  const spot = SPOTS[order % SPOTS.length]!;
  context.font = rubber(px);
  const half = context.measureText(text).width / 2;
  const tall = px * CAP * stretch;
  const margin = 0.02 * frame.width;
  const x = Math.min(
    Math.max(frame.width * (0.5 + 0.55 * spot[0]!), half + margin),
    frame.width - half - margin,
  );
  const y = Math.min(Math.max(frame.height * (0.5 - 0.55 * spot[1]!), tall / 2), frame.height - tall / 2);
  const coin = frame.rand(line.index + word.text);
  swaying(frame, text, x, y, px, stretch, hue(order), coin, motion(frame, word, tall * 2.6, order));
}

function pair(frame: FilmFrame, line: FilmLine) {
  const context = frame.context;
  [line.words.slice(0, 2), line.words.slice(2)].forEach((words, at) => {
    const shown = words.filter((word) => frame.time >= word.start);
    if (!shown.length) return;
    const full = upper(words.map((word) => word.text).join(" "));
    const px = fitFont(context, full, rubber, 0.125 * frame.unit * frame.size, 0.72 * frame.width);
    const text = upper(shown.map((word) => word.text).join(" "));
    const y = frame.height * (at === 0 ? 0.42 : 0.58);
    swaying(frame, text, frame.width * 0.5, y, px, 2, WHITE, frame.rand(`${line.index}${at}`), {});
  });
}

export const rubberSway: FilmLook = {
  id: "rubber-sway",
  name: "Rubber Sway",
  fonts: [rubber(100)],
  effects: [
    stock({ grain: 0.1, hue: 0.15, chroma: 0.01, lift: 0.5, offset: -0.05 }),
    melt({ least: 0.0015, most: 0.0075, period: 0.8, gain: 0.97 }),
  ],
  draw: (frame) => {
    const found = spoken(frame.lines, frame.time);
    if (!found) return;
    if (found.line.words.length === 3) pair(frame, found.line);
    else alone(frame, found.word, found.order, found.line);
  },
};
