import { glow } from "../glow";
import { groupWords, paint, upper, type FilmFrame, type FilmLook } from "../kit";

const serif = (px: number) => `400 ${px}px "Bodoni Moda"`;
const heavy = (px: number) => `900 ${px}px Montserrat`;
const ORANGE = "#d22e14";
const SERIF_SIZE = 0.076;
const SERIF_SQUEEZE = 0.83;
const HEAVY_SIZE = 0.071;
const HEAVY_SQUEEZE = 0.96;
const HEAVY_TURNS = [true, false, true, true, false, false, false, false, false];
const SERIF_SCALES = [1, 0.75, 0.75, 0.75, 0.75, 1.25];
const FLICKER = [0.9, 0.9, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 0.9, 0.9, 0.9, 0.9, 1, 1, 1, 1, 0.9, 0.9, 0.9];
const LONG = 1.2;
const STRETCH_RATE = 1.95;
const MIDDLE = 0.503;

function centred(context: CanvasRenderingContext2D, font: string, middle: number, tall: number): number {
  context.font = font;
  return middle + (context.measureText("H").actualBoundingBoxAscent * tall) / 2;
}

function serifScreen(frame: FilmFrame, text: string, turn: number, tick: number, long: boolean): void {
  const context = frame.context;
  const step = long ? Math.min(tick, 24) : tick;
  const alpha = step % 15 === 8 ? 0 : FLICKER[step % FLICKER.length]!;
  if (alpha <= 0) return;
  let px = SERIF_SIZE * SERIF_SCALES[turn % SERIF_SCALES.length]! * frame.unit * frame.size;
  context.font = serif(px);
  context.letterSpacing = `${-0.03 * px}px`;
  const width = context.measureText(text).width * SERIF_SQUEEZE;
  context.letterSpacing = "0px";
  if (width > 0.9 * frame.width) px *= (0.9 * frame.width) / width;
  paint(context, text, frame.width / 2, centred(context, serif(px), frame.height * MIDDLE, 1.3), {
    font: serif(px),
    spacing: -0.03 * px,
    scaleX: SERIF_SQUEEZE,
    scaleY: 1.3,
    alpha,
    baseline: "alphabetic",
    stroke: { color: "#fff", width: 0.016 * px },
  });
}

function heavyScreen(frame: FilmFrame, text: string, elapsed: number, tick: number, alone: boolean): void {
  if (tick === 2 || tick === 3) return;
  const context = frame.context;
  let px = HEAVY_SIZE * (alone ? 1.25 : 1) * frame.unit * frame.size;
  context.font = heavy(px);
  context.letterSpacing = "0px";
  let width = context.measureText(text).width * HEAVY_SQUEEZE;
  if (width > 0.9 * frame.width) {
    px *= (0.9 * frame.width) / width;
    width = 0.9 * frame.width;
  }
  context.font = serif(px);
  const squeeze = width / Math.max(context.measureText(text).width, 1);
  const tall = Math.min(1 + STRETCH_RATE * elapsed, 5);
  const middle = frame.height * MIDDLE;
  paint(context, text, frame.width / 2, centred(context, serif(px), middle, tall), {
    font: serif(px),
    color: ORANGE,
    alpha: 0.72,
    scaleX: squeeze,
    scaleY: tall,
    baseline: "alphabetic",
  });
  paint(context, text, frame.width / 2, centred(context, heavy(px), middle, 1), {
    font: heavy(px),
    color: ORANGE,
    scaleX: HEAVY_SQUEEZE,
    baseline: "alphabetic",
  });
}

export const flickerSerif: FilmLook = {
  id: "flicker-serif",
  name: "Flicker Serif",
  fonts: [serif(100), heavy(100)],
  effects: [glow(0.5, 0.43, [1, 1, 1], 1)],
  draw: (frame) => {
    const groups = groupWords(frame.lines, 3);
    const index = groups.findIndex((group) => frame.time >= group.start && frame.time < group.end);
    if (index < 0) return;
    const group = groups[index]!;
    const text = upper(group.words.map((word) => word.text).join(" "));
    const elapsed = frame.time - group.start;
    const tick = Math.floor(elapsed * 30 + 0.001);
    if (HEAVY_TURNS[index % HEAVY_TURNS.length])
      return heavyScreen(frame, text, elapsed, tick, group.words.length === 1);
    let turn = 0;
    for (let at = 0; at < index; at++) if (!HEAVY_TURNS[at % HEAVY_TURNS.length]) turn++;
    serifScreen(frame, text, turn, tick, group.end - group.start > LONG);
  },
};
