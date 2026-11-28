import {
  fitFont,
  groupAt,
  groupWords,
  paint,
  startedCount,
  upper,
  type FilmFrame,
  type FilmGroup,
  type FilmLook,
} from "../kit";

const body = (px: number) => `700 ${px}px Montserrat`;
const shout = (px: number) => `italic 900 ${px}px Saira`;
const palette = [
  "#ea3671",
  "#c0fd50",
  "#87fcd0",
  "#d34c50",
  "#4da1f8",
  "#ec5be7",
  "#fbeb58",
  "#9144f6",
  "#ee803a",
];
const LEAN = -0.2;
const SQUEEZE = 0.85;
const STAIR_AT = 5;
const MOST_STEPS = 7;
const STEP_BASE = 0.0336;
const STEP_BY_LETTERS = 1.582;
const STEP_MOST = 0.12;
const STEP_RISE = 1.02;
const STEP_RUN = 0.67;
const WORD_SIZE = 0.133;
const WORD_GAP = 0.154;
const SHOUT_SIZE = 0.137;
const SHOUT_GAP = 0.191;
const SHOUT_CHANCE = 0.41;
const SHOUT_LETTERS = 5;

function stairs(frame: FilmFrame, group: FilmGroup, unit: number): void {
  const steps = group.words.map((word) => [word]);
  while (steps.length > MOST_STEPS)
    steps.splice(steps.length - 2, 2, [...steps[steps.length - 2]!, ...steps[steps.length - 1]!]);
  const letters = group.words.reduce((sum, word) => sum + word.text.length, 0);
  const px =
    Math.min(
      Math.min(STEP_BASE + STEP_BY_LETTERS / letters, STEP_MOST),
      (0.9 * frame.height) / unit / (steps.length * STEP_RISE),
    ) * unit;
  steps.forEach((step, at) => {
    if (!startedCount(step, frame.time)) return;
    const offset = at - (steps.length - 1) / 2;
    const text = step.map((word) => word.text).join(" ");
    paint(
      frame.context,
      text,
      frame.width / 2 + offset * STEP_RUN * px,
      frame.height / 2 + offset * STEP_RISE * px,
      {
        font: body(px),
        color: palette[at % palette.length],
        skewX: LEAN,
        scaleX: SQUEEZE,
      },
    );
  });
}

function shouting(frame: FilmFrame, group: FilmGroup, unit: number): void {
  const rows: FilmGroup["words"][] = [];
  for (const word of group.words) {
    const last = rows[rows.length - 1];
    if (last && last.map((one) => one.text).join(" ").length + 1 + word.text.length <= SHOUT_LETTERS)
      last.push(word);
    else rows.push([word]);
  }
  rows.forEach((row, at) => {
    if (!startedCount(row, frame.time)) return;
    const text = upper(row.map((word) => word.text).join(" "));
    const px = fitFont(frame.context, text, shout, SHOUT_SIZE * unit, 0.9 * frame.width);
    const y = frame.height / 2 - 0.015 * unit + (at - (rows.length - 1) / 2) * SHOUT_GAP * unit;
    paint(frame.context, text, frame.width / 2, y, { font: shout(px), color: "#fe0000" });
  });
}

function column(frame: FilmFrame, group: FilmGroup, unit: number, hue: number): void {
  group.words.forEach((word, at) => {
    if (frame.time < word.start) return;
    const px = fitFont(frame.context, word.text, body, WORD_SIZE * unit, (0.86 * frame.width) / SQUEEZE);
    const y = frame.height / 2 + (at - (group.words.length - 1) / 2) * WORD_GAP * unit;
    paint(frame.context, word.text, frame.width / 2, y, {
      font: body(px),
      color: palette[(hue + at) % palette.length],
      skewX: LEAN,
      scaleX: SQUEEZE,
    });
  });
}

export const rainbowStairs: FilmLook = {
  id: "rainbow-stairs",
  name: "Rainbow Stairs",
  fonts: [body(100), shout(100)],
  draw: (frame) => {
    const group = groupAt(groupWords(frame.lines, 8), frame.time);
    if (!group) return;
    const unit = frame.unit * frame.size;
    if (group.words.length >= STAIR_AT) return stairs(frame, group, unit);
    if (group.words.length >= 3 && frame.rand(`loud:${group.key}`) < SHOUT_CHANCE)
      return shouting(frame, group, unit);
    column(frame, group, unit, Math.floor(frame.rand(`hue:${group.key}`) * palette.length));
  },
};
