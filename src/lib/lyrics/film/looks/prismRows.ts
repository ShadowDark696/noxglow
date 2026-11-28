import { beats, remember, scaled, since, type Beat } from "../drift";
import { clamp01, easeOutQuad, fitFont, paint, upper, type FilmFrame, type FilmLook } from "../kit";
import { prismTrail } from "../prism";

const chunky = (px: number) => `${px}px "Luckiest Guy"`;
const SIZE = 54;
const TALL = 1.12;
const PITCH = 71;
const DROP = 0.13;
const CLIMB = 37;
const CLIMB_MOST = 90;
const LEAN = -36 * (Math.PI / 180);
const OPEN_SHARE = 0.31;
const OPEN_MOST = 0.5;
const CLOSE_MOST = 1.1;
const CLOSE_CURVE = 1.45;
const DEPTH = 2;

interface Stack {
  start: number;
  end: number;
  beats: Beat[];
}

const stacksOf = remember((lines) => {
  const stacks: Stack[] = [];
  for (const beat of beats(lines, 3)) {
    if (beat.place === 0) stacks.push({ start: beat.start, end: beat.end, beats: [] });
    const stack = stacks[stacks.length - 1]!;
    stack.beats.push(beat);
    stack.end = beat.end;
  }
  return stacks;
});

function turnAt(elapsed: number, length: number): number {
  const open = Math.min(OPEN_SHARE * length, OPEN_MOST);
  const close = Math.min((1 - OPEN_SHARE) * length, CLOSE_MOST);
  if (elapsed < open) return LEAN * (1 - elapsed / open) ** 1.2;
  const left = length - elapsed;
  return left >= close ? 0 : (Math.PI / 2) * (1 - left / close) ** CLOSE_CURVE;
}

function row(frame: FilmFrame, beat: Beat, y: number, turn: number, alpha: number): void {
  const context = frame.context;
  const text = upper(beat.text);
  const px = fitFont(context, text, chunky, scaled(frame, SIZE), frame.width * 0.8);
  const elapsed = frame.time - beat.start;
  const letters = Array.from(text);
  context.font = chunky(px);
  const grow = letters.map((_, at) => 0.7 + 0.3 * easeOutQuad(clamp01((elapsed - at * 0.015) / 0.27)));
  const widths = letters.map((letter) => context.measureText(letter).width);
  const total = widths.reduce((sum, width) => sum + width, 0);
  const cos = Math.cos(turn);
  const sin = Math.sin(turn);
  const depth = DEPTH * total;
  const near = (x: number) => 1 / (1 - (x * sin) / depth);
  const project = (x: number) => x * cos * near(x);
  const shift = turn < 0 ? (total * (1 - cos)) / 2 : 0;
  let x = -total / 2;
  letters.forEach((letter, at) => {
    const from = project(x);
    const to = project(x + widths[at]!);
    const width = (to - from) / Math.max(widths[at]!, 0.001);
    const tall = grow[at]! * near(x + widths[at]! / 2);
    paint(context, letter, (from + to) / 2 + shift, y + px * DROP * tall, {
      font: chunky(px),
      color: "#fff",
      alpha,
      scaleX: width,
      scaleY: tall * TALL,
    });
    x += widths[at]!;
  });
}

export const prismRows: FilmLook = {
  id: "prism-rows",
  name: "Prism Rows",
  fonts: [chunky(100)],
  effects: [prismTrail(0.5, 1)],
  draw: (frame) => {
    const stack = [...stacksOf(frame)]
      .reverse()
      .find((item) => frame.time >= item.start && frame.time < item.end + 0.1);
    if (!stack) return;
    const context = frame.context;
    context.save();
    context.translate(frame.width / 2, frame.height / 2);
    const count = stack.beats.length;
    const top =
      scaled(frame, -3 - 18 * (count - 2)) -
      Math.min(scaled(frame, CLIMB) * (frame.time - stack.start), scaled(frame, CLIMB_MOST));
    stack.beats.forEach((beat, at) => {
      if (frame.time < beat.start) return;
      const gone = stack.end + 0.07 - (count - 1 - at) * 0.1;
      if (frame.time >= gone) return;
      const turn = turnAt(frame.time - beat.start, Math.max(gone - beat.start, 0.2));
      const alpha = 1 - since(frame.time, stack.end - 0.19, 0.2);
      row(frame, beat, top + at * scaled(frame, PITCH), Math.min(turn, 1.53), alpha);
    });
    context.restore();
  },
};
