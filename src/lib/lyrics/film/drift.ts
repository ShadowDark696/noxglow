import { clamp01, lerp, paint, type FilmFrame, type FilmLine, type FilmWord, type Ink } from "./kit";

export interface Sway {
  across: number;
  down: number;
  turn: number;
  periodAcross: number;
  periodDown: number;
  peakAcross: number;
  peakDown: number;
  peakTurn: number;
  x?: number;
  y?: number;
}

export interface Beat extends FilmWord {
  key: string;
  line: number;
  group: FilmWord[];
  place: number;
  last: boolean;
  gap: number;
}

export function scaled(frame: FilmFrame, value: number): number {
  return (value * frame.unit * frame.size) / 512;
}

export function ramp(
  elapsed: number,
  length: number,
  from: number,
  to: number,
  ease = (v: number) => v,
): number {
  return lerp(from, to, ease(clamp01(elapsed / length)));
}

export function since(time: number, start: number, length: number): number {
  return clamp01((time - start) / Math.max(length, 1e-4));
}

export function pick<T>(list: T[], coin: number): T {
  return list[Math.min(Math.floor(coin * list.length), list.length - 1)]!;
}

export function remember<T>(build: (lines: FilmLine[]) => T): (frame: FilmFrame) => T {
  let seen: FilmLine[] | null = null;
  let value: T;
  return (frame) => {
    if (seen !== frame.lines) {
      seen = frame.lines;
      value = build(frame.lines);
    }
    return value;
  };
}

export function beats(lines: FilmLine[], perGroup: number): Beat[] {
  const out: Beat[] = [];
  for (const line of lines) {
    for (let at = 0; at < line.words.length; at += perGroup) {
      const group = line.words.slice(at, at + perGroup);
      group.forEach((word, place) => {
        out.push({
          ...word,
          key: `${line.index}:${at + place}`,
          line: line.index,
          group,
          place,
          last: place === group.length - 1,
          gap: 0,
        });
      });
    }
  }
  out.forEach((beat, at) => {
    const next = out[at + 1];
    beat.gap = next ? Math.max(next.start - beat.end, 0) : 1000;
  });
  return out;
}

export function current<T extends { start: number; end: number }>(list: T[], time: number): T | undefined {
  let found: T | undefined;
  for (const item of list) {
    if (item.start > time) break;
    if (time < item.end) found = item;
  }
  return found;
}

function wave(beat: number, period: number, peak: number): number {
  return Math.cos((2 * Math.PI * (beat - peak)) / period);
}

export function swayed(frame: FilmFrame, sway: Sway, draw: () => void): void {
  const context = frame.context;
  const beat = frame.time * 30;
  const x =
    frame.width / 2 +
    scaled(frame, (sway.x ?? 0) + sway.across * wave(beat, sway.periodAcross, sway.peakAcross));
  const y =
    frame.height / 2 + scaled(frame, (sway.y ?? 0) + sway.down * wave(beat, sway.periodDown, sway.peakDown));
  const turn = (sway.turn * Math.PI * wave(beat, sway.periodDown, sway.peakTurn)) / 180;
  context.save();
  context.translate(x, y);
  context.rotate(turn);
  draw();
  context.restore();
}

export function smear(
  context: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  ink: Ink,
  dx: number,
  dy = 0,
  copies?: number,
): void {
  const length = Math.hypot(dx, dy);
  if (length < 0.5) return paint(context, text, x, y, ink);
  const count = copies ?? Math.min(Math.max(Math.ceil(length / 1.5), 3), 15);
  context.save();
  context.globalCompositeOperation = "lighter";
  for (let at = 0; at < count; at++) {
    const share = (at + 0.5) / count - 0.5;
    paint(context, text, x + dx * share, y + dy * share, { ...ink, alpha: (ink.alpha ?? 1) / count });
  }
  context.restore();
}

const sheets = new Map<string, OffscreenCanvas>();

function scratches(frame: FilmFrame): OffscreenCanvas {
  const key = `${frame.rand("sheet")}:${frame.width}x${frame.height}`;
  const known = sheets.get(key);
  if (known) return known;
  const sheet = new OffscreenCanvas(frame.width, frame.height);
  const pen = sheet.getContext("2d")!;
  pen.lineCap = "round";
  const unit = frame.unit;
  for (let at = 0; at < 900; at++) {
    const x = frame.rand(`s${at}x`) * frame.width;
    const y = frame.rand(`s${at}y`) * frame.height;
    const length = (0.012 + 0.05 * frame.rand(`s${at}l`) ** 2) * unit;
    pen.globalAlpha = 0.45 + 0.5 * frame.rand(`s${at}a`);
    pen.lineWidth = (0.0008 + 0.0024 * frame.rand(`s${at}w`)) * unit;
    pen.strokeStyle = "#000";
    pen.beginPath();
    pen.moveTo(x, y);
    pen.lineTo(x + length, y - length * 0.14);
    pen.stroke();
  }
  sheets.set(key, sheet);
  return sheet;
}

let scratchPad: OffscreenCanvas | null = null;

export function scratched(
  context: CanvasRenderingContext2D,
  frame: FilmFrame,
  draw: (pen: OffscreenCanvasRenderingContext2D) => void,
): void {
  if (!scratchPad || scratchPad.width !== frame.width || scratchPad.height !== frame.height) {
    scratchPad = new OffscreenCanvas(frame.width, frame.height);
  }
  const pen = scratchPad.getContext("2d")!;
  pen.setTransform(1, 0, 0, 1, 0, 0);
  pen.clearRect(0, 0, frame.width, frame.height);
  pen.setTransform(context.getTransform());
  draw(pen);
  pen.globalCompositeOperation = "destination-out";
  pen.drawImage(scratches(frame), -frame.width / 2, -frame.height / 2);
  pen.globalCompositeOperation = "source-over";
  pen.setTransform(1, 0, 0, 1, 0, 0);
  context.save();
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.drawImage(scratchPad, 0, 0);
  context.restore();
}

export const marker = (px: number) => `300 ${px}px Oswald`;
export const MARKER_WIDE = 1.22;
const MARKER_SLANT = -0.26;
export const VOWEL = /[AEIOUÖÜİIaeiouöüıi]/;
export const HOLD_STEP = 0.088;

export function held(text: string, elapsed: number): string {
  const at = text.search(VOWEL);
  if (at < 0) return text;
  return (
    text.slice(0, at + 1) +
    text[at]!.repeat(Math.min(Math.floor(elapsed / HOLD_STEP), 6)) +
    text.slice(at + 1)
  );
}

export interface Stroke {
  key: string;
  text: string;
  size: number;
  x: number;
  y: number;
  colour: string;
  alpha: number;
  blur: number;
  leaving?: number;
  growing?: { index: number; share: number };
  thick?: number;
}

export function markerWord(
  pen: CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D,
  frame: FilmFrame,
  stroke: Stroke,
): void {
  const leaving = stroke.leaving ?? 0;
  const context = pen as CanvasRenderingContext2D;
  context.font = marker(stroke.size);
  const letters = Array.from(stroke.text);
  const grow = (at: number) => (stroke.growing?.index === at ? stroke.growing.share : 1);
  const widths = letters.map(
    (letter, at) => context.measureText(letter).width * 0.92 * MARKER_WIDE * grow(at),
  );
  let left = -widths.reduce((sum, width) => sum + width, 0) / 2 + stroke.x;
  letters.forEach((letter, at) => {
    const along = letters.length > 1 ? at / (letters.length - 1) : 0;
    const seed = `${stroke.key}:${letter}:${at < 2 ? at : 9}`;
    const lift = (frame.rand(`y${seed}`) - 0.5) * stroke.size * 0.1;
    const tilt = (frame.rand(`r${seed}`) - 0.5) * 0.14;
    const tall = 0.93 + frame.rand(`s${seed}`) * 0.22;
    const gone = Math.min(Math.max(leaving * 1.5 - (1 - along) * 0.6, 0), 1);
    const ink: Ink = {
      font: marker(stroke.size),
      color: stroke.colour,
      skewX: MARKER_SLANT,
      rotate: tilt,
      scaleX: MARKER_WIDE * grow(at),
      scaleY: tall,
      alpha: stroke.alpha * (1 - gone),
      stroke: { color: stroke.colour, width: (stroke.thick ?? 0.012) * stroke.size },
    };
    const blur = stroke.blur + gone * stroke.size * 0.8;
    smear(
      context,
      letter,
      left + widths[at]! / 2 + blur * 0.4,
      stroke.y + lift + stroke.size * 0.03,
      ink,
      blur,
    );
    left += widths[at]!;
  });
}

export function zoomed(
  context: CanvasRenderingContext2D,
  grow: number,
  slide: number,
  draw: () => void,
): void {
  if (grow <= 0.002 && slide <= 0.5) return draw();
  const copies = 9;
  context.save();
  context.globalCompositeOperation = "lighter";
  const alpha = context.globalAlpha;
  for (let at = 0; at < copies; at++) {
    const share = at / (copies - 1);
    context.save();
    context.globalAlpha = alpha / copies;
    context.translate((share - 0.5) * slide, 0);
    context.scale(1 + grow * share, 1 + grow * share);
    draw();
    context.restore();
  }
  context.restore();
}

export interface TextRow {
  text: string;
  start: number;
  words: FilmWord[];
}

export function textRows(words: FilmWord[], longest: number): TextRow[] {
  const rows: TextRow[] = [];
  for (const word of words) {
    const last = rows[rows.length - 1];
    if (last && last.text.length + 1 + word.text.length < longest) {
      last.text += ` ${word.text}`;
      last.words.push(word);
    } else rows.push({ text: word.text, start: word.start, words: [word] });
  }
  return rows;
}

export interface Spoken {
  word: FilmWord;
  line: FilmLine;
  index: number;
  order: number;
}

export function spoken(lines: FilmLine[], time: number): Spoken | undefined {
  let before = 0;
  for (const line of lines) {
    if (time >= line.start && time < line.end) {
      for (let index = line.words.length - 1; index >= 0; index--) {
        const word = line.words[index]!;
        if (time >= word.start) return { word, line, index, order: before + index };
      }
    }
    before += line.words.length;
  }
  return undefined;
}
