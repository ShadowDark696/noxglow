import { ramp, remember, scaled, swayed, textRows, zoomed, type Sway } from "../drift";
import { glow } from "../glow";
import { easeOutCubic, fitFont, paint, upper, type FilmLook } from "../kit";

const wide = (px: number) => `800 ${px}px Montserrat`;
const STRETCH = 1.37;
const SIZE = 47;
const PITCH = 40;
const YELLOW = "#fbf500";
const TAIL = 0.05;
const SWAY: Sway = {
  across: 15,
  down: 18,
  turn: 2.8,
  periodAcross: 60,
  periodDown: 120,
  peakAcross: 50,
  peakDown: 105,
  peakTurn: 135,
  x: -2,
  y: -4,
};

const screens = remember((lines) =>
  lines
    .filter((line) => line.words.length)
    .map((line) => ({
      start: line.start,
      end: line.end,
      rows: textRows(line.words, 10).map((row) => ({ text: upper(row.text), start: row.start })),
    })),
);

export const wideStack: FilmLook = {
  id: "wide-stack",
  name: "Wide Stack",
  fonts: [wide(100)],
  effects: [glow(0.36, 0.5)],
  draw: (frame) => {
    const time = frame.time;
    const screen = screens(frame).find((one) => time >= one.start && time < one.end);
    if (!screen) return;
    const context = frame.context;
    const shown = screen.rows.filter((row) => time >= row.start);
    if (!shown.length) return;
    const elapsed = time - screen.start;
    const left = screen.end - time;
    const newest = shown[shown.length - 1]!;
    const arrive = ramp(elapsed, 0.066, 0.24, 0);
    const leave = ramp(left, TAIL, 0.3, 0);
    const kick = shown.length > 1 ? ramp(time - newest.start, 0.033, 0.05, 0) : 0;
    const pitch = scaled(frame, PITCH);
    const count = screen.rows.length;
    const rise = count >= 3 ? ramp(elapsed, 0.5, scaled(frame, 50), 0, easeOutCubic) : 0;
    const top = -pitch * (count - 1) * 0.5 + rise - scaled(frame, count >= 3 ? -2 : 2);
    swayed(frame, SWAY, () => {
      context.save();
      context.globalAlpha = ramp(elapsed, 0.1, 0.35, 1) * (left < TAIL ? 0.75 : 1);
      zoomed(context, Math.max(arrive, leave, kick), left < TAIL ? scaled(frame, 34) : 0, () => {
        shown.forEach((row, at) => {
          const px = fitFont(context, row.text, wide, scaled(frame, SIZE), (frame.width * 0.86) / STRETCH);
          paint(context, row.text, 0, top + at * pitch + px * 0.09, {
            font: wide(px),
            color: row === newest ? YELLOW : "#fff",
            scaleX: STRETCH,
          });
        });
      });
      context.restore();
    });
  },
};
