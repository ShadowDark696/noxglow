import { lean, sheen } from "../effects";
import { glow } from "../glow";
import { clamp01, lerp, paint, type FilmFrame, type FilmLook } from "../kit";
import { BOARD, onBoard, rowsFor, scrollRows, type ListStyle } from "../list";

const style: ListStyle = {
  font: (px) => `600 ${px}px Inter`,
  size: 19.4,
  pitch: 37.8,
  x: 78,
  y: 239,
  before: 2,
  after: 4,
  fill: 213,
  limit: 350,
  read: 1.25,
  rowCase: "first",
  wrap: false,
};
const MIDDLE = 256;
const CONTROLS_Y = 402;
const LIST_BOTTOM = 338;
const BAR = { left: 77.5, right: 426, y: 349.5 };
const UNSUNG = 0.42;
const SWING_PERIOD = 6;
const GROW_KEYS: [number, number][] = [
  [0, 0.25],
  [0.067, 0.3],
  [0.2, 0.55],
  [0.4, 0.82],
  [0.467, 0.87],
  [0.533, 0.906],
  [0.667, 0.963],
  [0.8, 1],
];

const swing = (elapsed: number) =>
  -0.000053 + 0.000264 * Math.cos((2 * Math.PI * (elapsed - 123 / 30)) / SWING_PERIOD);
const open = (elapsed: number) => Math.min(1, 1.012 - 0.72 * Math.exp(-elapsed / 0.43));

function close(left: number): number {
  for (let at = 1; at < GROW_KEYS.length; at++) {
    const [toAt, to] = GROW_KEYS[at]!;
    const [fromAt, from] = GROW_KEYS[at - 1]!;
    if (left <= toAt) return lerp(from, to, (left - fromAt) / (toAt - fromAt));
  }
  return 1;
}

function clock(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  return `${String(Math.floor(whole / 60)).padStart(2, "0")}:${String(whole % 60).padStart(2, "0")}`;
}

function arrow(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  length: number,
  tall: number,
  line: number,
) {
  context.lineJoin = "round";
  context.lineWidth = line;
  context.beginPath();
  context.moveTo(x, y - tall / 2 + line / 2);
  context.lineTo(x + length, y);
  context.lineTo(x, y + tall / 2 - line / 2);
  context.closePath();
  context.fill();
  context.stroke();
}

function skip(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  width: number,
  tall: number,
  back = false,
) {
  context.save();
  context.translate(x, y);
  if (back) context.scale(-1, 1);
  context.fillStyle = "#fff";
  context.strokeStyle = "#fff";
  const length = width / 2 + width * 0.02;
  arrow(context, -width / 2, 0, length, tall, tall * 0.1);
  arrow(context, -width * 0.02, 0, length, tall, tall * 0.1);
  context.restore();
}

function pause(context: CanvasRenderingContext2D, x: number, y: number, width: number, tall: number) {
  context.fillStyle = "#fff";
  const bar = width * 0.4;
  context.beginPath();
  context.roundRect(x - width / 2, y - tall / 2, bar, tall, bar * 0.25);
  context.fill();
  context.beginPath();
  context.roundRect(x + width / 2 - bar, y - tall / 2, bar, tall, bar * 0.25);
  context.fill();
}

function span(frame: FilmFrame) {
  const rows = rowsFor(frame, style);
  return { rows, first: rows[0]?.start ?? 0, last: rows[rows.length - 1]?.end ?? 0 };
}

function pose(frame: FilmFrame) {
  const scale = (frame.unit * frame.size) / BOARD;
  const { first } = span(frame);
  return { pivot: 0.5, horizon: 0.5, depth: (swing(frame.time - first) * frame.width) / scale };
}

export const musicPlayer: FilmLook = {
  id: "music-player",
  name: "Music Player",
  fonts: [style.font(100), `500 100px Inter`],
  blend: "screen",
  effects: [lean(pose), sheen(0.44, 0.72), glow(0.35, 0.5)],
  draw: (frame) => {
    const { rows, first, last } = span(frame);
    if (!rows.length) return;
    const elapsed = frame.time - first;
    if (elapsed < 0 || frame.time >= last) return;
    const size = open(elapsed) * close(last - frame.time);
    const shrink = (y: number) => (y - MIDDLE) * (size ** 0.8 - 1);
    onBoard(frame, (context) => {
      context.translate(MIDDLE, MIDDLE);
      context.scale(size, size);
      context.translate(-MIDDLE, -MIDDLE);
      context.save();
      context.translate(MIDDLE, CONTROLS_Y + shrink(CONTROLS_Y));
      skip(context, -62, 0, 23, 15, true);
      pause(context, 0, 0, 21, 27);
      skip(context, 62, 0, 23, 15);
      context.restore();
      context.translate(0, shrink(BAR.y));
      const played = clamp01((elapsed - 0.9) / 5.17);
      context.fillStyle = "rgba(255,255,255,0.42)";
      context.beginPath();
      context.roundRect(BAR.left, BAR.y - 1, BAR.right - BAR.left, 2, 1);
      context.fill();
      context.fillStyle = "#fff";
      context.beginPath();
      context.roundRect(BAR.left, BAR.y - 1.6, (BAR.right - BAR.left) * played, 3.2, 1.6);
      context.fill();
      const small = "500 10.4px Inter";
      paint(context, clock(elapsed), BAR.left + 1, BAR.y + 13, { font: small, align: "left" });
      paint(context, clock(Math.ceil(last - first)), BAR.right, BAR.y + 13, { font: small, align: "right" });
      context.beginPath();
      context.rect(-2000, -2000, 5000, 2000 + LIST_BOTTOM);
      context.clip();
      context.translate(0, -shrink(BAR.y));
      scrollRows(context, frame.time, style, rows, ({ row, place, ride, left, type, y }) => {
        const focus = place > 0 ? 1 : place === 0 ? ride : 0;
        const grow = lerp(1, style.read, focus);
        const arriving = place === style.before ? clamp01((left - 0.033) / 0.15) : 1;
        context.save();
        context.translate(0, shrink(y));
        context.scale(grow, grow);
        const font = style.font(type);
        for (const word of row.words) {
          const length = Math.max(word.end - word.start, 0.05);
          const sung = place > 0 ? 1 : place < 0 ? 0 : clamp01((frame.time - word.start) / length);
          paint(context, word.shown, word.at * type, 0, {
            font,
            align: "left",
            alpha: Math.min(UNSUNG + sung, 1) * arriving,
          });
        }
        context.restore();
      });
    });
  },
};
