import { easeOutCubic, clamp01, upper, type FilmFrame, type FilmLine, type FilmLook } from "../kit";
import { halo } from "../effects";
import { glow } from "../glow";
import { remember } from "../drift";

type Way = "up" | "down" | "left" | "right" | "zoom";

interface Hit {
  text: string;
  start: number;
  end: number;
  color: string;
  into: Way;
  out: Way;
  copies: number;
  tilt: number;
  key: string;
  row?: "top" | "bottom";
  split?: boolean;
}

const face = (px: number) => `${px}px Montserrat`;
const PALETTE = ["#ffffff", "#00cd00", "#f70000", "#0620ff", "#00e4ff", "#ffe100"];
const WAY_OF: Record<string, Way> = {
  "#ffffff": "up",
  "#00cd00": "up",
  "#f70000": "down",
  "#0620ff": "down",
  "#00e4ff": "left",
  "#ffe100": "left",
  "#ff00ff": "zoom",
};
const SIZE = 0.1367;
const ENTER = 8 / 30;
const ENTER_SIDE = 3 / 30;
const LEAVE = 4 / 30;
const RISE = 0.375;
const FALL = 0.3;
const PAIR_GAP = 0.31;
const TRIO_GAP = 0.2715;
const ROW_GAP = 0.1;
const ROW_FALL = 0.62;
const SMEAR = 16;

function noise(a: number, b: number): number {
  const value = Math.sin(a * 12.9898 + b * 78.233) * 43758.5453;
  return value - Math.floor(value);
}

function closeGaps(hits: Hit[]): Hit[] {
  hits.forEach((hit, at) => {
    const next = hits[at + 1];
    if (next) hit.end = next.start;
  });
  return hits;
}

function singles(line: FilmLine): Hit[] {
  const out: Hit[] = [];
  let turn = 0;
  let at = 0;
  while (at < line.words.length) {
    let last = at;
    while (
      last + 1 < line.words.length &&
      line.words[last + 1]!.start - line.words[last]!.start < 0.12 &&
      last - at < 1
    )
      last++;
    const words = line.words.slice(at, last + 1);
    const color = PALETTE[turn++ % PALETTE.length]!;
    const way = WAY_OF[color]!;
    out.push({
      text: words.map((word) => word.text).join(" "),
      start: words[0]!.start,
      end: words[words.length - 1]!.end,
      color,
      into: way,
      out: way,
      copies: 1,
      tilt: (noise(line.index, at) - 0.5) * 0.07,
      key: `${line.index}:${at}`,
    });
    at = last + 1;
  }
  return closeGaps(out);
}

function twoRows(line: FilmLine): Hit[] {
  const cut = Math.ceil(line.words.length / 3);
  const head = line.words.slice(0, cut);
  const tail = line.words.slice(cut);
  const base = { end: line.end, copies: 1, tilt: -0.05 };
  return [
    {
      ...base,
      text: head.map((word) => word.text).join(" "),
      start: head[0]!.start,
      color: "#ffffff",
      into: "right",
      out: "up",
      key: `${line.index}:a`,
      row: "top",
    },
    {
      ...base,
      text: tail.map((word) => word.text).join(" "),
      start: tail[0]!.start,
      color: "#0620ff",
      into: "left",
      out: "down",
      key: `${line.index}:b`,
      row: "bottom",
    },
  ];
}

function echoes(line: FilmLine): Hit[] {
  const words = line.words;
  const parts: [typeof words, number][] = [
    [words.slice(0, words.length - 2), 1],
    [[words[words.length - 2]!], 2],
    [[words[words.length - 1]!], 3],
  ];
  return closeGaps(
    parts.map(([part, copies], at) => ({
      text: part.map((word) => word.text).join(" "),
      start: part[0]!.start,
      end: line.end,
      color: copies === 1 ? "#ff00ff" : copies === 2 ? "#00cd00" : "#00e4ff",
      into: "zoom",
      out: copies === 1 ? "left" : "zoom",
      copies,
      tilt: 0,
      key: `${line.index}:${at}`,
      split: copies > 1,
    })),
  );
}

const hits = remember((lines) =>
  lines.flatMap((line) => {
    if (!line.words.length) return [];
    if (line.words.length === 2 || line.words.length === 3) return twoRows(line);
    if (line.words.length === 4) return echoes(line);
    return singles(line);
  }),
);

function push(way: Way, amount: number, unit: number): [number, number] {
  if (way === "up") return [0, amount * unit];
  if (way === "down") return [0, -amount * unit];
  if (way === "left") return [amount * unit, 0];
  if (way === "right") return [-amount * unit, 0];
  return [0, 0];
}

const OPPOSITE: Record<Way, Way> = { left: "right", right: "left", up: "down", down: "up", zoom: "zoom" };

function motion(hit: Hit, time: number, unit: number, width: number, frame: FilmFrame) {
  const elapsed = time - hit.start;
  const left = hit.end - time;
  const sideways = hit.into === "left" || hit.into === "right";
  const enter =
    1 - easeOutCubic(clamp01(elapsed / (sideways ? ENTER_SIDE : hit.into === "zoom" ? 4 / 30 : ENTER)));
  const leave = clamp01(1 - left / LEAVE) ** 2;
  const [inX, inY] = push(hit.into, sideways ? (width * 1.9) / unit : RISE, unit);
  const sideOut = hit.out === "left" || hit.out === "right";
  const [outX, outY] = push(
    OPPOSITE[hit.out],
    sideOut ? (width * 1.4) / unit : hit.row ? ROW_FALL : FALL,
    unit,
  );
  const along = clamp01(elapsed / Math.max(hit.end - hit.start, 0.2));
  const driftX = (frame.rand(`dx:${hit.key}`) - 0.5) * 0.08 * unit * along;
  const driftY = (frame.rand(`dy:${hit.key}`) - 0.3) * 0.06 * unit * along;
  return {
    dx: inX * enter + outX * leave + driftX,
    dy: inY * enter + outY * leave + driftY,
    zoom:
      (hit.into === "zoom" ? 1 - enter * 0.4 : 1) *
      (hit.out === "zoom" && hit.copies !== 2 ? 1 - leave * 0.5 : 1),
    open: hit.copies === 2 ? (1 - enter) * (1 - leave) : 1 - enter,
    run: hit.copies === 3 ? leave * width * 1.4 : 0,
    alpha: clamp01(elapsed / (2 / 30)) * (1 - leave * leave),
  };
}

function strike(frame: FilmFrame, hit: Hit): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const text = upper(hit.text);
  let px = SIZE * unit * frame.size;
  context.font = face(px);
  const measured = context.measureText(text).width;
  if (measured > width * 0.92) px *= (width * 0.92) / measured;
  context.font = face(px);
  const span = context.measureText(text).width;
  const middle =
    height * (hit.copies === 2 ? 0.53 : 0.5) +
    (hit.copies > 1 ? 0 : (frame.rand(`y:${hit.key}`) - 0.5) * 0.07 * unit);
  const step = 1 / 30 / SMEAR;
  context.save();
  context.globalCompositeOperation = "lighter";
  context.textAlign = "center";
  context.textBaseline = "middle";
  context.fillStyle = hit.color;
  for (let copy = 0; copy < SMEAR; copy++) {
    const moment = time - copy * step;
    if (moment < hit.start || moment >= hit.end) continue;
    const move = motion(hit, moment, unit, span, frame);
    context.globalAlpha = move.alpha / SMEAR;
    const open = hit.split ? move.open : 1;
    for (let at = 0; at < hit.copies; at++) {
      const gap = hit.copies === 2 ? PAIR_GAP : TRIO_GAP;
      let y = middle + (at - (hit.copies - 1) / 2) * gap * unit * open;
      if (hit.row === "top") y = height * 0.48 - ROW_GAP * unit * 0.48;
      if (hit.row === "bottom") y = height * 0.48 + ROW_GAP * unit * 0.72;
      const run = at === 1 ? 0 : (at - 1) * move.run;
      const zoom = at === 1 && hit.copies === 3 ? move.zoom : hit.copies === 3 ? 1 : move.zoom;
      context.save();
      context.translate(width / 2 + move.dx + run, y + move.dy);
      context.rotate(hit.tilt);
      context.scale(zoom, zoom);
      context.font = face(px);
      context.fillText(text, 0, 0);
      context.restore();
    }
  }
  context.restore();
}

export const swipeNeon: FilmLook = {
  id: "swipe-neon",
  name: "Swipe Neon",
  fonts: [face(100)],
  effects: [
    halo([
      [0.04, 0.09],
      [0.11, 0.17],
    ]),
    glow(0.4, 0.6),
  ],
  draw: (frame) => {
    for (const hit of hits(frame)) {
      if (frame.time >= hit.start && frame.time < hit.end + 1 / 30) strike(frame, hit);
    }
  },
};
