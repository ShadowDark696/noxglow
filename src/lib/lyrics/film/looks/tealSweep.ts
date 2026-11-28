import { glow } from "../glow";
import { tone, type Curves } from "../grade";
import {
  easeOutQuad,
  fitFont,
  groupWords,
  paint,
  tween,
  upper,
  type FilmFrame,
  type FilmGroup,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { bands, ripple, veil } from "../sweep";
import { bulge } from "../tube";

const square = (px: number) => `900 ${px}px Orbitron`;
const block = (px: number) => `800 ${px}px Montserrat`;
const TEAL = "#18e0a8";
const LINGER = 0.17;
const DIM: Curves = [
  [0, 0.078, 0.157, 0.263, 0.408, 0.58, 0.757, 0.886, 0.965],
  [0, 0.078, 0.161, 0.263, 0.408, 0.584, 0.757, 0.886, 0.965],
  [0, 0.09, 0.176, 0.275, 0.427, 0.608, 0.761, 0.871, 0.957],
];

const letters = (words: FilmWord[]) => words.reduce((sum, word) => sum + word.text.length, 0);

function packed(words: FilmWord[]): FilmWord[][] {
  const rows: FilmWord[][] = [];
  for (const word of words) {
    const last = rows[rows.length - 1];
    const fits =
      last &&
      (letters(last) + word.text.length <= 6 ||
        (last.length === 1 &&
          last[0]!.text.length >= 6 &&
          word.text.length >= 6 &&
          last[0]!.text.length + word.text.length <= 14));
    if (fits) last.push(word);
    else rows.push([word]);
  }
  return rows;
}

function group(frame: FilmFrame, row: FilmGroup, fade: number) {
  const context = frame.context;
  const rows = packed(row.words);
  const face = /[şŞğĞİ]/.test(row.words.map((word) => word.text).join("")) ? block : square;
  const base = 0.118 * frame.unit * frame.size;
  const pitch = 0.11 * frame.unit * frame.size;
  rows.forEach((line, at) => {
    if (frame.time < line[0]!.start) return;
    const text = upper(line.map((word) => word.text).join(" "));
    const px = fitFont(context, text, face, base, 0.72 * frame.width);
    const y = frame.height / 2 + (at - (rows.length - 1) / 2) * pitch;
    paint(context, text, frame.width / 2, y, {
      font: face(px),
      color: TEAL,
      alpha: tween(frame.time - line[0]!.start, 0.45, 0, 1, easeOutQuad) * fade,
    });
  });
}

export const tealSweep: FilmLook = {
  id: "teal-sweep",
  name: "Teal Sweep",
  fonts: [square(100), block(100)],
  effects: [
    glow(1, 1),
    ripple({ distortion: 0.28, intensity: 0.33, size: 0.35, speed: 0.18 }),
    bands(0.075, 0.175),
    tone(DIM),
    veil(0.1, 0.7775),
    bulge(0.51),
  ],
  draw: (frame) => {
    for (const row of groupWords(frame.lines, 5)) {
      if (frame.time < row.start || frame.time >= row.end + LINGER) continue;
      group(frame, row, frame.time < row.end ? 1 : 0.35 * tween(frame.time - row.end, LINGER, 1, 0));
    }
  },
};
