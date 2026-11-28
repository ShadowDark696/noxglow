import { lean } from "../effects";
import { glow } from "../glow";
import { clamp01, lerp, paint, type FilmFrame, type FilmLook } from "../kit";
import { BOARD, onBoard, rowsFor, scrollRows, type ListStyle } from "../list";

const style: ListStyle = {
  font: (px) => `600 ${px}px Inter`,
  size: 27,
  pitch: 55.4,
  x: 19,
  y: 212,
  before: 1,
  after: 5,
  fill: 256,
  limit: 470,
  read: 1.25,
  rowCase: "first",
  wrap: false,
};
const SUNG = "#66FFFB";
const WAITING = "#E0FFFE";
const DIM = 0.42;
const TILT = 0.34;

const fadeIn = (elapsed: number) => 1 - Math.exp(-((Math.max(elapsed, 0) / 0.233) ** 1.6));
const fadeOut = (left: number) => clamp01(left / 0.253);
const settle = (elapsed: number) => 15 * Math.exp(-Math.max(elapsed - 0.15, 0) / 0.27);

function sweep(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  font: string,
  from: number,
  to: number,
): void {
  context.font = font;
  context.textAlign = "left";
  context.textBaseline = "middle";
  context.letterSpacing = "0px";
  const fill = context.createLinearGradient(from, 0, to, 0);
  fill.addColorStop(0, SUNG);
  fill.addColorStop(1, WAITING);
  context.fillStyle = fill;
  context.fillText(text, x, 0);
}

function pose(frame: FilmFrame) {
  const scale = (frame.unit * frame.size) / BOARD;
  return {
    pivot: (frame.width / 2 - 256 * scale + 2 * scale) / frame.width,
    horizon: (frame.height / 2 + 6 * scale) / frame.height,
    depth: (TILT * frame.width) / (BOARD * scale),
  };
}

export const movingLyrics: FilmLook = {
  id: "moving-lyrics",
  name: "Moving Lyrics",
  fonts: [style.font(100), `500 100px Inter`],
  effects: [lean(pose), glow(0.5, 0.35)],
  draw: (frame) => {
    const rows = rowsFor(frame, style);
    const first = rows[0]?.start ?? 0;
    const last = rows[rows.length - 1]?.end ?? 0;
    if (frame.time < first || frame.time >= last) return;
    const alpha = fadeIn(frame.time - first) * fadeOut(last - frame.time);
    onBoard(frame, (context) => {
      context.globalAlpha = alpha;
      context.translate(0, settle(frame.time - first));
      scrollRows(context, frame.time, style, rows, ({ row, place, ride, left, type }) => {
        const focus = place === 0 ? ride : place === 1 ? 1 - ride : 0;
        const grow = lerp(1, style.read, focus);
        const arriving = place === style.before ? clamp01((left - 0.033) / 0.15) : 1;
        context.save();
        context.scale(grow, grow);
        context.globalAlpha *= lerp(DIM, 1, focus) * arriving;
        const live = place === 0 && left > 0.05;
        const font = style.font(type);
        for (const word of row.words) {
          const x = word.at * type;
          if (!live) {
            paint(context, word.shown, x, 0, { font, align: "left", color: "#fff" });
            continue;
          }
          const span = word.wide * type;
          const soft = row.wide * type * 0.1;
          const sung = clamp01((frame.time - word.start) / Math.max(word.end - word.start, 0.05));
          const edge = lerp(x - soft, x + span, sung);
          if (sung <= 0) paint(context, word.shown, x, 0, { font, align: "left", color: WAITING });
          else if (sung >= 1) paint(context, word.shown, x, 0, { font, align: "left", color: SUNG });
          else sweep(context, word.shown, x, font, edge, edge + soft);
        }
        context.restore();
      });
    });
  },
};
