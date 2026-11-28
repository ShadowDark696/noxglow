import { halo, sheen } from "../effects";
import { glow } from "../glow";
import {
  clamp01,
  easeOutCubic,
  paint,
  upper,
  type FilmFrame,
  type FilmLine,
  type FilmLook,
  type FilmWord,
  type Ink,
} from "../kit";

const brush = (px: number) => `${px}px Sofia`;
const block = (px: number) => `${px * 0.93}px Caveat`;
const picture = (px: number) =>
  `${px}px "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif`;
const WHITE = "#ffffff";
const BLUE = "#30c4ff";
const RED = "#ff0012";
const PINK = "#f337ff";
const DRY_SLANT = -0.2;
const DRY_EDGE = 0.05;
const ARRIVE = 0.17;
const DEPART = 0.1;
const QUICK = 0.05;
const SHAKE = 0.02;
const ECHOES = 8;
const BURSTS = [1, 3, 2, 1, 1, 3];
const BURST_COLOURS = [WHITE, BLUE, RED];
const PICTURES: [RegExp, string][] = [
  [/amor|coraz|love|heart|quiero/i, "\u{1F496}"],
  [/fuego|quema|fire|burn|caliente/i, "\u{1F525}"],
  [/estrella|star|brilla/i, "\u{2728}"],
  [/luna|noche|moon|night/i, "\u{1F30C}"],
  [/sol|dia|sun|day/i, "\u{1F31E}"],
  [/lluvia|llora|rain|cry|lagrima/i, "\u{1F4A7}"],
  [/baila|dance|fiesta|party/i, "\u{1F483}"],
  [/canta|musica|song|sing|music/i, "\u{1F3A7}"],
  [/dinero|plata|money|cash/i, "\u{1F4B0}"],
  [/carro|calle|road|car|drive/i, "\u{1F3CE}\u{FE0F}"],
  [/mira|ojos|look|eyes/i, "\u{1F440}"],
  [/beso|kiss|boca/i, "\u{1F48B}"],
];
const FALLBACK = ["\u{1F31F}", "\u{1F49C}", "\u{1F680}", "\u{1F308}", "\u{1F3B6}"];

interface Mark {
  text: string;
  x: number;
  y: number;
  font: string;
  color: string;
  rotate: number;
  start: number;
  end: number;
  quick?: boolean;
  dry?: boolean;
}

function pictureFor(text: string, seed: number): string {
  for (const [pattern, glyph] of PICTURES) if (pattern.test(text)) return glyph;
  return FALLBACK[seed % FALLBACK.length]!;
}

function fit(
  frame: FilmFrame,
  text: string,
  face: (px: number) => string,
  px: number,
  share: number,
): number {
  frame.context.font = face(px);
  const width = frame.context.measureText(text).width;
  return width > frame.width * share ? (px * frame.width * share) / width : px;
}

function scuff(frame: FilmFrame, mark: Mark, scale: number, px: number): void {
  const context = frame.context;
  context.font = mark.font;
  const width = context.measureText(mark.text).width;
  context.save();
  context.translate(mark.x, mark.y);
  context.rotate(mark.rotate);
  context.scale(scale, scale);
  context.transform(1, 0, DRY_SLANT, 1, 0, 0);
  context.globalCompositeOperation = "destination-out";
  context.strokeStyle = "#000";
  context.lineCap = "round";
  const strokes = Math.round(mark.text.length * 9);
  for (let at = 0; at < strokes; at++) {
    const seed = `${mark.text}:${at}`;
    const x = (frame.rand(`dx:${seed}`) - 0.5) * width;
    const y = (frame.rand(`dy:${seed}`) - 0.5) * px * 0.8;
    const length = px * (0.04 + frame.rand(`dl:${seed}`) * 0.16);
    context.lineWidth = px * (0.006 + frame.rand(`dw:${seed}`) * 0.014);
    context.beginPath();
    context.moveTo(x, y);
    context.lineTo(x + length, y - length * 0.25);
    context.stroke();
  }
  context.restore();
}

function place(frame: FilmFrame, mark: Mark): void {
  const { time, unit } = frame;
  if (time < mark.start || time >= mark.end) return;
  const enter = easeOutCubic(clamp01((time - mark.start) / (mark.quick ? QUICK : ARRIVE)));
  const leave = clamp01(1 - (mark.end - time) / (mark.quick ? QUICK : DEPART)) ** 2;
  const alpha = enter * (1 - leave);
  const scale = (0.5 + 0.5 * enter) * (1 - 0.5 * leave);
  const shake = (1 - enter + leave) * SHAKE * unit;
  const px = parseFloat(mark.font);
  const extra: Partial<Ink> = mark.dry
    ? { skewX: DRY_SLANT, stroke: { color: mark.color, width: px * DRY_EDGE } }
    : {};
  const ink: Ink = {
    font: mark.font,
    color: mark.color,
    rotate: mark.rotate,
    scaleX: scale,
    scaleY: scale,
    alpha,
    ...extra,
  };
  const context = frame.context;
  if (shake < 0.5) {
    paint(context, mark.text, mark.x, mark.y, ink);
    if (mark.dry) scuff(frame, mark, scale, px);
    return;
  }
  context.save();
  context.globalCompositeOperation = "lighter";
  for (let at = 0; at < ECHOES; at++) {
    const offset = ((at / (ECHOES - 1)) * 2 - 1) * shake;
    paint(context, mark.text, mark.x + offset * 0.3, mark.y + offset, { ...ink, alpha: alpha / ECHOES });
  }
  context.restore();
}

function headline(frame: FilmFrame, line: FilmLine, colour: string): void {
  const { width, height } = frame;
  const unit = frame.unit * frame.size;
  const [first, ...rest] = line.words;
  const text = upper(first!.text);
  place(frame, {
    text,
    x: width * 0.505,
    y: height * 0.5,
    font: brush(fit(frame, text, brush, 0.29 * unit, 0.9)),
    color: colour,
    rotate: 0,
    start: first!.start,
    end: line.end,
  });
  rest.forEach((word, at) => {
    const shown = upper(word.text);
    place(frame, {
      text: shown,
      x: width * 0.5,
      y: height * 0.5,
      font: block(fit(frame, shown, block, 0.15 * unit, 0.7)),
      color: WHITE,
      rotate: -0.04,
      start: word.start,
      end: rest[at + 1]?.start ?? line.end,
      dry: true,
    });
  });
}

function corners(frame: FilmFrame, line: FilmLine): void {
  const { width, height } = frame;
  const unit = frame.unit * frame.size;
  const words = line.words;
  const last = words[words.length - 1]!;
  const lead = words.slice(0, -1);
  const split = Math.max(1, Math.round(lead.length * 0.33));
  const low = lead.slice(0, split);
  const high = lead.slice(split);
  low.forEach((word, at) => {
    const y = height * 0.72 + (at - (low.length - 1) / 2) * 0.105 * unit;
    place(frame, {
      text: upper(word.text),
      x: width * 0.68 + at * -0.025 * unit,
      y: y + (low.length - 1) * 0.01 * unit,
      font: brush(0.102 * unit),
      color: WHITE,
      rotate: 0.21,
      start: word.start,
      end: line.end,
    });
  });
  const sung = line.words.map((word) => word.text).join(" ");
  place(frame, {
    text: pictureFor(sung, line.index),
    x: width * 0.32,
    y: height * 0.815,
    font: picture(0.1 * unit),
    color: WHITE,
    rotate: -0.04,
    start: line.start - 0.1,
    end: line.end,
  });
  const pairs: FilmWord[][] = [];
  high.forEach((word, at) => {
    const open = pairs[pairs.length - 1];
    if (open && open.length < 2 && word.text.length + open[0]!.text.length <= 6 && at < 2) open.push(word);
    else pairs.push([word]);
  });
  pairs.forEach((pair, at) => {
    const text = upper(pair.map((word) => word.text).join(" "));
    const px = Math.min(0.104 * unit, (0.42 * width * 0.092) / Math.max(text.length * 0.052, 0.092));
    place(frame, {
      text,
      x: width * 0.26 + at * 0.006 * frame.unit,
      y: height * 0.15 + at * 0.1 * unit,
      font: block(px),
      color: BLUE,
      rotate: -0.2,
      start: pair[0]!.start,
      end: line.end,
      dry: true,
    });
  });
  const tail = upper(last.text);
  place(frame, {
    text: tail,
    x: width * 0.505,
    y: height * 0.46,
    font: block(fit(frame, tail, block, 0.25 * unit, 0.72)),
    color: RED,
    rotate: -0.08,
    start: last.start,
    end: line.end,
    dry: true,
  });
}

function bursts(frame: FilmFrame, line: FilmLine): void {
  const { width, height } = frame;
  const unit = frame.unit * frame.size;
  let at = 0;
  let turn = 0;
  let paintIndex = 0;
  while (at < line.words.length) {
    const size = BURSTS[turn % BURSTS.length]!;
    const group = line.words.slice(at, at + size);
    const until = line.words[at + size]?.start ?? line.end;
    group.forEach((word, index) => {
      const seed = `${line.index}:${at}:${index}`;
      const alone = group.length === 1;
      const x = alone ? 0 : (frame.rand(`sx:${seed}`) - 0.5) * 0.5 + (index - 1) * 0.12;
      const y = alone ? 0 : (index - (group.length - 1) / 2) * 0.17 + (frame.rand(`sy:${seed}`) - 0.5) * 0.08;
      const tilt = alone ? (frame.rand(`sa:${seed}`) - 0.5) * 0.1 : (frame.rand(`sa:${seed}`) - 0.5) * 0.7;
      const text = upper(word.text);
      place(frame, {
        text,
        x: width * (0.5 + x),
        y: height * (0.5 + y),
        font: block(fit(frame, text, block, (alone ? 0.165 : 0.14) * unit, 0.66)),
        color: BURST_COLOURS[paintIndex++ % BURST_COLOURS.length]!,
        rotate: tilt,
        start: word.start,
        end: index === group.length - 1 ? until : Math.max(until, word.start + 0.2),
        dry: true,
      });
    });
    if (size > 1 && at + size < line.words.length) {
      place(frame, {
        text: pictureFor(group[0]!.text, line.index + turn),
        x: width * 0.44,
        y: height * 0.43,
        font: picture(0.095 * unit),
        color: WHITE,
        rotate: 0,
        start: group[Math.min(group.length - 1, 1)]!.start + 0.1,
        end: until,
      });
    }
    at += size;
    turn++;
  }
}

function columns(frame: FilmFrame, line: FilmLine): void {
  const { width, height } = frame;
  const unit = frame.unit * frame.size;
  const stacks: FilmWord[][] = [];
  for (let at = 0; at < line.words.length; at += 4) stacks.push(line.words.slice(at, at + 4));
  stacks.forEach((stack, at) => {
    const until = stacks[at + 1]?.[0]!.start ?? line.end;
    const top = height * 0.5 + (-(stack.length - 1) / 2 + 0.05) * 0.123 * unit;
    stack.forEach((word, index) => {
      const text = upper(word.text);
      place(frame, {
        text,
        x: width * 0.505,
        y: top + index * 0.123 * unit,
        font: brush(fit(frame, text, brush, 0.135 * unit, 0.85)),
        color: BLUE,
        rotate: 0,
        start: word.start,
        end: until,
      });
    });
    place(frame, {
      text: pictureFor(line.words.map((word) => word.text).join(" "), line.index),
      x: width * 0.5,
      y: top - 0.147 * unit,
      font: picture(0.125 * unit),
      color: WHITE,
      rotate: -0.05,
      start: stack[0]!.start,
      end: until,
    });
  });
}

function ticker(frame: FilmFrame, line: FilmLine): void {
  const { width, height } = frame;
  const unit = frame.unit * frame.size;
  const [first, ...rest] = line.words;
  const pair = [BLUE, RED];
  rest.forEach((word, at) => {
    const text = upper(word.text);
    place(frame, {
      text,
      x: width * 0.505,
      y: height * 0.5,
      font: brush(fit(frame, text, brush, 0.223 * unit, 0.86)),
      color: pair[(line.index + at) % pair.length]!,
      rotate: 0,
      start: word.start,
      end: rest[at + 1]?.start ?? line.end,
      quick: true,
    });
  });
  const lead = upper(first!.text);
  place(frame, {
    text: lead,
    x: width * 0.505,
    y: height * 0.5 - 0.135 * unit,
    font: brush(fit(frame, lead, brush, 0.097 * unit, 0.7)),
    color: WHITE,
    rotate: 0,
    start: first!.start,
    end: line.end,
    quick: true,
  });
}

export const neonScatter: FilmLook = {
  id: "neon-scatter",
  name: "Neon Scatter",
  fonts: [brush(100), block(100)],
  effects: [
    halo([
      [0.05, 0.3],
      [0.1, 0.22],
    ]),
    glow(0.5, 0.15),
    sheen(0.25, 0.1),
  ],
  draw: (frame) => {
    const line = frame.lines.find((one) => frame.time >= one.start - 0.12 && frame.time < one.end);
    if (!line || !line.words.length) return;
    const turn = line.index % 6;
    if (line.words.length === 1) return headline(frame, line, turn % 2 ? PINK : RED);
    if (turn === 0) corners(frame, line);
    else if (turn === 1) bursts(frame, line);
    else if (turn === 2) columns(frame, line);
    else if (turn === 3) headline(frame, line, PINK);
    else if (turn === 4) ticker(frame, line);
    else headline(frame, line, RED);
  },
};
