import {
  clamp01,
  cubicBezier,
  groupAt,
  groupWords,
  lerp,
  paint,
  startedCount,
  upper,
  type FilmLook,
  type FilmWord,
  type Ink,
} from "../kit";

type Face = (px: number) => string;

const loud: Face = (px) => `italic 900 ${px}px Montserrat`;
const tag: Face = (px) => `italic 900 ${px}px Saira`;
const scrawl: Face = (px) => `400 ${px}px "Permanent Marker"`;

interface Slot {
  face: Face;
  color: string;
  x: number;
  kind: "slide" | "pop";
  wide: number;
  cap: number;
}

const SLOTS: Slot[] = [
  { face: loud, color: "#f2fe53", x: 0.355, kind: "slide", wide: 0.8, cap: 0 },
  { face: loud, color: "#f6fe63", x: 0.424, kind: "slide", wide: 0.8, cap: 0.05 },
  { face: tag, color: "#f6fe63", x: 0.6, kind: "pop", wide: 1, cap: 0.076 },
  { face: loud, color: "#f6fe63", x: 0.55, kind: "slide", wide: 0.8, cap: 0 },
  { face: scrawl, color: "#7b94f8", x: 0.7, kind: "pop", wide: 1, cap: 0.068 },
];
const CAP_TO_PX = 0.7;
const LETTER_BUDGET = 0.488;
const MOST_HEIGHT = 0.125;
const ROW_NUDGE = [0, 0.008, 0.018, 0.008, -0.012];
const FIRST_ROW = 0.094;
const ENTRY = 0.15;
const NO_MARKER = /[şŞİğĞ]/;
const swipe = cubicBezier(0.95, 0, 0.32, 1);
const POP_TIMES = [0, 0.2667, 0.6, 1.1];
const POP_SCALE = [0.35, 1.3, 0.95, 1];
const POP_TILT = [46, -25, 5, 0];
const LETTER_STAGGER = 0.1;
const LETTER_TAIL = 1.1;

function keyframe(values: number[], at: number): number {
  if (at >= POP_TIMES[POP_TIMES.length - 1]!) return values[values.length - 1]!;
  const index = Math.max(
    0,
    POP_TIMES.findIndex((_, step) => at < POP_TIMES[step + 1]!),
  );
  const share = (at - POP_TIMES[index]!) / (POP_TIMES[index + 1]! - POP_TIMES[index]!);
  return lerp(values[index]!, values[index + 1]!, share * share * (3 - 2 * share));
}

function rowsOf(words: FilmWord[]): { words: FilmWord[]; slot: Slot }[] {
  const rows = words.map((word) => [word]);
  while (rows.length > SLOTS.length) {
    let pick = 0;
    let fewest = Infinity;
    for (let at = 0; at < rows.length - 1; at++) {
      const letters = [...rows[at]!, ...rows[at + 1]!].reduce((sum, word) => sum + word.text.length, 0);
      if (letters <= fewest) {
        pick = at;
        fewest = letters;
      }
    }
    rows.splice(pick, 2, [...rows[pick]!, ...rows[pick + 1]!]);
  }
  return rows.map((row, at) => ({ words: row, slot: SLOTS[at]! }));
}

function slide(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  font: string,
  slot: Slot,
  fit: number,
  elapsed: number,
  unit: number,
): void {
  const ink: Ink = {
    font,
    color: slot.color,
    scaleX: slot.wide * fit,
    scaleY: fit,
    align: "center",
    baseline: "alphabetic",
  };
  const progress = clamp01(elapsed / ENTRY);
  if (progress >= 1) return paint(context, text, x, y, ink);
  const eased = swipe(Math.min(1, 1.1 * progress));
  const from = -(1 - eased) * 0.46 * unit;
  const smear = (1 - eased) * 0.08 * unit + 0.012 * unit;
  const copies = 7;
  for (let copy = 0; copy < copies; copy++) {
    paint(context, text, x + from + (copy / (copies - 1)) * smear, y, {
      ...ink,
      alpha: (eased < 0.5 ? 0.3 : 0.5) * (1 - copy / copies),
    });
  }
  if (eased >= 0.5) paint(context, text, x + from, y, { ...ink, alpha: eased });
}

function pop(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  font: string,
  slot: Slot,
  fit: number,
  elapsed: number,
): void {
  const ink: Ink = { font, color: slot.color, align: "center", baseline: "alphabetic" };
  context.font = font;
  const width = context.measureText(text).width * slot.wide * fit;
  const letters = [...text];
  const span = LETTER_STAGGER * (letters.length - 1) + LETTER_TAIL;
  const clock = (elapsed / ENTRY) * span;
  const left = x - width / 2;
  let before = "";
  letters.forEach((letter, at) => {
    const own = clock - at * LETTER_STAGGER;
    const letterWidth = context.measureText(letter).width;
    const offset = context.measureText(before).width;
    before += letter;
    if (own <= 0) return;
    const grow = keyframe(POP_SCALE, own) * fit;
    const alpha = own >= 0.1667 ? 1 : lerp(0.15, 1, own / 0.1667);
    const tilt = (-keyframe(POP_TILT, own) * Math.PI) / 180;
    paint(context, letter, left + (offset + letterWidth / 2) * slot.wide * fit, y, {
      ...ink,
      alpha,
      rotate: tilt,
      scaleX: grow * slot.wide,
      scaleY: grow,
    });
  });
}

export const stackAttack: FilmLook = {
  id: "stack-attack",
  name: "Stack Attack",
  fonts: [loud(100), tag(100), scrawl(100)],
  draw: (frame) => {
    const context = frame.context;
    const group = groupAt(groupWords(frame.lines, SLOTS.length + 1), frame.time);
    if (!group) return;
    const unit = frame.unit * frame.size;
    let baseline = 0;
    rowsOf(group.words).forEach((row, at) => {
      const text = upper(row.words.map((word) => word.text).join(" "));
      const slot = NO_MARKER.test(text) && row.slot.face === scrawl ? { ...row.slot, face: tag } : row.slot;
      const height = slot.cap
        ? slot.cap * unit
        : Math.min(LETTER_BUDGET / Math.max(text.length, 1), MOST_HEIGHT) * unit;
      const font = slot.face(height / CAP_TO_PX);
      context.font = font;
      const width = context.measureText(text).width * slot.wide;
      const fit = Math.min(1, (0.96 * frame.width) / width);
      const shown = height * fit;
      baseline = (at === 0 ? FIRST_ROW * frame.height - shown / 2 : baseline + ROW_NUDGE[at]! * unit) + shown;
      const half = (width * fit) / 2;
      const x = Math.min(
        Math.max(slot.x * frame.width, half + 0.02 * frame.width),
        frame.width - half - 0.02 * frame.width,
      );
      if (!startedCount(row.words, frame.time)) return;
      const elapsed = frame.time - row.words[0]!.start;
      if (slot.kind === "slide") slide(context, text, x, baseline, font, slot, fit, elapsed, unit);
      else pop(context, text, x, baseline, font, slot, fit, elapsed);
    });
  },
};
