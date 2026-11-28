import { halo } from "../effects";
import {
  paint,
  startedCount,
  upper,
  type FilmFrame,
  type FilmLine,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { filmGrain, wornPrint } from "../print";

interface Face {
  family: string;
  weight: number;
  style: string;
  size: number;
  wide: number;
  pitch: number;
}

interface Poster {
  rows: FilmWord[][];
  start: number;
  end: number;
  turn: number;
}

const FACES: Face[] = [
  { family: "Exo 2", weight: 900, style: "normal", size: 0.1738, wide: 1, pitch: 0.1826 },
  { family: "Montserrat", weight: 900, style: "italic", size: 0.1934, wide: 0.89, pitch: 0.1973 },
  { family: "Fraunces", weight: 800, style: "normal", size: 0.168, wide: 0.93, pitch: 0.168 },
];
const STAGGER = [
  [-0.139, -0.012, -0.104, -0.012],
  [0.002, -0.004, -0.008, -0.01],
  [0, -0.129, 0.047, 0],
];
const LIFT = [0.006, -0.006, -0.03];
const TALL = 1.2;
const ROWS = 4;
const ROW_LETTERS = 5;

const faceFont = (face: Face, px: number) => `${face.style} ${face.weight} ${px}px "${face.family}"`;

let cache: { lines: FilmLine[]; posters: Poster[] } | null = null;

function rowsOf(words: FilmWord[]): FilmWord[][] {
  const rows: FilmWord[][] = [];
  for (const word of words) {
    const last = rows[rows.length - 1];
    const length = last ? last.map((item) => item.text).join(" ").length : 0;
    if (last && length + 1 + word.text.length <= ROW_LETTERS) last.push(word);
    else rows.push([word]);
  }
  return rows;
}

function postersOf(lines: FilmLine[]): Poster[] {
  const posters: Poster[] = [];
  for (const line of lines) {
    if (!line.words.length) continue;
    const rows = rowsOf(line.words);
    for (let at = 0; at < rows.length; at += ROWS) {
      const group = rows.slice(at, at + ROWS);
      const next = rows[at + ROWS];
      posters.push({
        rows: group,
        start: group[0]![0]!.start,
        end: next ? next[0]!.start : line.end,
        turn: posters.length % FACES.length,
      });
    }
  }
  return posters;
}

function draw(frame: FilmFrame): void {
  const context = frame.context;
  if (cache?.lines !== frame.lines) cache = { lines: frame.lines, posters: postersOf(frame.lines) };
  const poster = cache.posters.find((item) => frame.time >= item.start && frame.time < item.end);
  if (!poster) return;
  const scale = frame.unit * frame.size;
  const face = FACES[poster.turn]!;
  const room = 0.94 * frame.width;
  const px = face.size * scale;
  const pitch = face.pitch * scale;
  const top = frame.height / 2 + LIFT[poster.turn]! * scale - ((poster.rows.length - 1) * pitch) / 2;
  poster.rows.forEach((row, at) => {
    if (!startedCount(row, frame.time)) return;
    const text = upper(row.map((word) => word.text).join(" "));
    context.font = faceFont(face, px);
    const wide = context.measureText(text).width * face.wide;
    const fit = Math.min(1, room / wide);
    const slack = Math.max(0, (room - wide * fit) / 2);
    const shift = Math.min(slack, Math.max(-slack, STAGGER[poster.turn]![at]! * scale));
    paint(context, text, frame.width / 2 + shift, top + at * pitch, {
      font: faceFont(face, px),
      color: "#dc1010",
      scaleX: face.wide * fit,
      scaleY: TALL * fit,
    });
  });
}

export const stackedPoster: FilmLook = {
  id: "stacked-poster",
  name: "Stacked Poster",
  fonts: FACES.map((face) => faceFont(face, 100)),
  effects: [
    wornPrint(0.93, 0.45, 0.17),
    filmGrain(0.59),
    halo([
      [0.004, 0.16],
      [0.012, 0.05],
    ]),
  ],
  draw,
};
