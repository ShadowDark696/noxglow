import { clamp01, paint, upper, type FilmLine, type FilmLook, type FilmWord } from "../kit";
import { BOARD, onBoard } from "../list";

const chunky = (px: number) => `700 ${px}px "Passion One"`;
const wide = (px: number) => `900 ${px}px "Exo 2"`;
const NEEDS_WIDE = /[şŞıİğĞ]/;
const ROWS = [
  { cap: 33, y: 246, letters: 8 },
  { cap: 22, y: 284.5, letters: 15 },
  { cap: 37, y: 318.5, letters: 8 },
  { cap: 54, y: 379, letters: 16 },
];
const CHUNKY_CAP = 0.64;
const WIDE_CAP = 0.69;
const MARGIN = 17;
const MOST_WORDS = 5;

interface Screen {
  rows: FilmWord[][];
  start: number;
  end: number;
  wide: boolean;
}

const cache = new WeakMap<FilmLine[], Screen[]>();

function screens(lines: FilmLine[]): Screen[] {
  const known = cache.get(lines);
  if (known) return known;
  const out: Screen[] = [];
  for (const line of lines) {
    const isWide = NEEDS_WIDE.test(upper(line.words.map((word) => word.text).join(" ")));
    let rows: FilmWord[][] = [[]];
    let letters = 0;
    let count = 0;
    let start = line.words[0]?.start ?? line.start;
    const close = (end: number) => {
      out.push({ rows, start, end, wide: isWide });
      rows = [[]];
      letters = 0;
      count = 0;
    };
    for (const word of line.words) {
      const row = rows.length - 1;
      if (
        rows[row]!.length > 0 &&
        (letters + word.text.length > ROWS[row]!.letters || count === MOST_WORDS)
      ) {
        if (row + 1 === ROWS.length) {
          close(word.start);
          start = word.start;
        } else rows.push([]);
        letters = 0;
      }
      rows[rows.length - 1]!.push(word);
      letters += word.text.length;
      count++;
    }
    close(line.end);
  }
  out.forEach((screen, at) => {
    const next = out[at + 1];
    if (next) screen.end = Math.min(screen.end, next.start);
  });
  cache.set(lines, out);
  return out;
}

function fadeIn(elapsed: number): number {
  return 1 - (1 - clamp01((elapsed + 0.012) / 0.28)) ** 2.4;
}

export const playbackScreen: FilmLook = {
  id: "playback-screen",
  name: "Playback Screen",
  fonts: [chunky(100), wide(100)],
  draw: (frame) => {
    const lines = frame.lines;
    if (!lines.length) return;
    const first = lines[0]!.start;
    const last = lines[lines.length - 1]!.end;
    if (frame.time < first - 1 / 15 || frame.time >= last) return;
    const screen = screens(lines).find((one) => frame.time >= one.start && frame.time < one.end);
    onBoard(frame, (context, width) => {
      if (!screen) return;
      const face = screen.wide ? wide : chunky;
      const squeeze = screen.wide ? 0.86 : 1;
      const cap = screen.wide ? WIDE_CAP : CHUNKY_CAP;
      screen.rows.forEach((row, at) => {
        context.font = face(100);
        context.letterSpacing = "0px";
        const space = context.measureText(" ").width / 100;
        const span =
          row.reduce((sum, word) => sum + context.measureText(upper(word.text)).width / 100 + space, -space) *
          squeeze;
        const px = Math.min(ROWS[at]!.cap / cap, (Math.min(width, BOARD) - 2 * MARGIN) / span);
        const gap = space * px * squeeze;
        let x = MARGIN;
        for (const word of row) {
          const text = upper(word.text);
          const elapsed = frame.time - word.start;
          if (elapsed >= 0) {
            paint(context, text, x, ROWS[at]!.y, {
              font: face(px),
              align: "left",
              alpha: fadeIn(elapsed),
              scaleX: squeeze,
            });
          }
          context.font = face(px);
          x += context.measureText(text).width * squeeze + gap;
        }
      });
    });
  },
};
