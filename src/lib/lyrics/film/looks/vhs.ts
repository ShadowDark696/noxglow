import { tape } from "../effects";
import {
  fitFont,
  groupWords,
  paint,
  upper,
  type FilmFrame,
  type FilmGroup,
  type FilmLook,
  type FilmWord,
} from "../kit";

const pixel = (px: number) => `400 ${px}px VT323`;
const CAP = 0.62;
const STRETCH = 1.74;
const DROP = "#042193";
const EDGE = "#04083d";

interface Piece {
  word: FilmWord;
  x: number;
  y: number;
  tall: number;
}

function wide(context: CanvasRenderingContext2D, word: FilmWord, tall: number): number {
  context.font = pixel(tall / (CAP * STRETCH));
  return context.measureText(upper(word.text)).width;
}

function stamp(frame: FilmFrame, text: string, x: number, y: number, tall: number): void {
  const px = tall / (CAP * STRETCH);
  const shift = 0.011 * frame.unit;
  const ink = { font: pixel(px), align: "left" as const, baseline: "alphabetic" as const, scaleY: STRETCH };
  paint(frame.context, text, x + shift, y + tall + shift, {
    ...ink,
    color: DROP,
    stroke: { color: DROP, width: 0.04 * px },
  });
  paint(frame.context, text, x, y + tall, {
    ...ink,
    color: "#fff",
    stroke: { color: EDGE, width: 0.04 * px },
  });
}

function arrange(context: CanvasRenderingContext2D, words: FilmWord[], unit: number, coin: number): Piece[] {
  if (words.length === 2) {
    const tilted = coin > 0.5;
    const first = (tilted ? 0.19 : 0.2) * unit;
    const second = (tilted ? 0.27 : 0.2) * unit;
    return [
      { word: words[0]!, x: 0, y: 0, tall: first },
      { word: words[1]!, x: wide(context, words[0]!, first), y: first * (tilted ? 0.39 : 0.5), tall: second },
    ];
  }
  const lead = 0.37 * unit;
  const pieces: Piece[] = [{ word: words[0]!, x: 0, y: 0, tall: lead }];
  const side = wide(context, words[0]!, lead) + 0.07 * unit;
  const next = (words[1]!.text.length <= 3 ? 0.17 : 0.135) * unit;
  pieces.push({ word: words[1]!, x: side, y: 0.04 * unit, tall: next });
  let x = side;
  const y = 0.04 * unit + next + 0.03 * unit;
  words.slice(2).forEach((word, at) => {
    const tall = (at > 0 ? 0.16 : word.text.length === 1 ? 0.2 : 0.085) * unit;
    pieces.push({ word, x, y, tall });
    x += wide(context, word, tall) + 0.015 * unit;
  });
  return pieces;
}

function cluster(frame: FilmFrame, group: FilmGroup): void {
  const context = frame.context;
  const pieces = arrange(context, group.words, frame.unit * frame.size, frame.rand(group.key));
  const right = Math.max(...pieces.map((one) => one.x + wide(context, one.word, one.tall)));
  const bottom = Math.max(...pieces.map((one) => one.y + one.tall));
  const fit = Math.min(1, (0.9 * frame.width) / right, (0.8 * frame.height) / bottom);
  const left = frame.width * 0.51 - (right * fit) / 2;
  const top = frame.height * 0.585 - (bottom * fit) / 2;
  for (const piece of pieces) {
    if (frame.time >= piece.word.start) {
      stamp(frame, upper(piece.word.text), left + piece.x * fit, top + piece.y * fit, piece.tall * fit);
    }
  }
}

function single(frame: FilmFrame, word: FilmWord): void {
  const context = frame.context;
  const text = upper(word.text);
  const px = fitFont(
    context,
    text,
    pixel,
    (0.22 * frame.unit * frame.size) / (CAP * STRETCH),
    0.88 * frame.width,
  );
  const tall = px * CAP * STRETCH;
  context.font = pixel(px);
  const width = context.measureText(text).width;
  stamp(frame, text, frame.width * 0.505 - width / 2, frame.height * 0.505 - tall / 2, tall);
}

export const vhs: FilmLook = {
  id: "vhs",
  name: "VHS",
  fonts: [pixel(100)],
  effects: [tape({ cell: 0.0044, lag: 0.0043, smear: 0.0012, gain: [0.88, 0.86, 0.92] })],
  draw: (frame) => {
    const line = frame.lines.find((one) => frame.time >= one.start && frame.time < one.end);
    if (!line) return;
    if (line.words.length === 1 || line.words.length === 5) {
      const word = [...line.words].reverse().find((one) => frame.time >= one.start);
      if (word) single(frame, word);
      return;
    }
    const group = groupWords([line], 4).find((one) => frame.time >= one.start && frame.time < one.end);
    if (!group) return;
    if (group.words.length === 1) single(frame, group.words[0]!);
    else cluster(frame, group);
  },
};
