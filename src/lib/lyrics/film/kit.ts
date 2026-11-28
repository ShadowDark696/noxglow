import type { FilmEffect } from "./fx";
import type { LyricLine } from "@shared/contract";

export interface FilmWord {
  text: string;
  start: number;
  end: number;
}

export interface FilmLine {
  index: number;
  start: number;
  end: number;
  words: FilmWord[];
}

export interface FilmGroup {
  key: string;
  start: number;
  end: number;
  words: FilmWord[];
}

export interface FilmFrame {
  time: number;
  width: number;
  height: number;
  unit: number;
  size: number;
  lines: FilmLine[];
  context: CanvasRenderingContext2D;
  rand: (key: string) => number;
}

export interface FilmLook {
  id: string;
  name: string;
  fonts: string[];
  draw: (frame: FilmFrame) => void;
  effects?: FilmEffect[];
  blend?: "normal" | "screen" | "difference";
}

export interface Ink {
  font: string;
  color?: string;
  align?: CanvasTextAlign;
  baseline?: CanvasTextBaseline;
  alpha?: number;
  rotate?: number;
  skewX?: number;
  scaleX?: number;
  scaleY?: number;
  spacing?: number;
  shadow?: { color: string; blur: number; x?: number; y?: number };
  stroke?: { color: string; width: number };
}

const HOLD_AFTER = 1.2;

export function toFilmLines(lines: LyricLine[]): FilmLine[] {
  const shaped = lines.map((line, index) => {
    const start = line.startMs / 1000;
    const end = line.endMs / 1000;
    const words = line.words?.length
      ? line.words.map((word) => ({
          text: word.text.trim(),
          start: word.startMs / 1000,
          end: word.endMs / 1000,
        }))
      : spread(line.text, start, end);
    return { index, start, end, words: words.filter((word) => word.text.length > 0) };
  });
  return shaped
    .filter((line) => line.words.length > 0)
    .map((line, at, all) => {
      const next = all[at + 1]?.start ?? Infinity;
      return { ...line, end: Math.max(line.end, Math.min(line.end + HOLD_AFTER, next)) };
    });
}

function spread(text: string, start: number, end: number): FilmWord[] {
  const parts = text.split(/\s+/).filter(Boolean);
  const step = (end - start) / Math.max(parts.length, 1);
  return parts.map((part, at) => ({ text: part, start: start + at * step, end: start + (at + 1) * step }));
}

export function groupWords(lines: FilmLine[], perGroup = 5): FilmGroup[] {
  return lines.flatMap((line) => {
    const groups: FilmGroup[] = [];
    for (let at = 0; at < line.words.length; at += perGroup) {
      const words = line.words.slice(at, at + perGroup);
      groups.push({ key: `${line.index}:${at}`, start: words[0]!.start, end: line.end, words });
    }
    groups.forEach((group, at) => {
      const next = groups[at + 1];
      if (next) group.end = next.start;
    });
    return groups;
  });
}

export function groupAt<T extends { start: number; end: number }>(groups: T[], time: number): T | undefined {
  return groups.find((group) => time >= group.start && time < group.end);
}

export function startedCount(words: { start: number }[], time: number): number {
  return words.filter((word) => time >= word.start).length;
}

export function clamp01(value: number): number {
  return Math.min(Math.max(value, 0), 1);
}

export function lerp(from: number, to: number, amount: number): number {
  return from + (to - from) * amount;
}

export function easeOutQuad(value: number): number {
  return 1 - (1 - value) * (1 - value);
}

export function easeInQuad(value: number): number {
  return value * value;
}

export function easeOutCubic(value: number): number {
  return 1 - (1 - value) ** 3;
}

export function tween(
  elapsed: number,
  duration: number,
  from: number,
  to: number,
  ease = (v: number) => v,
): number {
  return lerp(from, to, ease(clamp01(elapsed / duration)));
}

export function cubicBezier(x1: number, y1: number, x2: number, y2: number): (value: number) => number {
  const curve = (a: number, b: number, t: number) =>
    3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
  return (value) => {
    if (value <= 0) return 0;
    if (value >= 1) return 1;
    let low = 0;
    let high = 1;
    for (let step = 0; step < 24; step++) {
      const middle = (low + high) / 2;
      if (curve(x1, x2, middle) < value) low = middle;
      else high = middle;
    }
    return curve(y1, y2, (low + high) / 2);
  };
}

function localeOf(text: string): string {
  return /[ığşİĞŞ]/.test(text) ? "tr" : "en";
}

export function upper(text: string): string {
  return text.toLocaleUpperCase(localeOf(text));
}

export function lower(text: string): string {
  return text.toLocaleLowerCase(localeOf(text));
}

export function fitFont(
  context: CanvasRenderingContext2D,
  text: string,
  font: (px: number) => string,
  px: number,
  maxWidth: number,
): number {
  context.font = font(px);
  const width = context.measureText(text).width;
  return width > maxWidth ? (px * maxWidth) / width : px;
}

export function paint(context: CanvasRenderingContext2D, text: string, x: number, y: number, ink: Ink): void {
  context.save();
  context.translate(x, y);
  if (ink.rotate) context.rotate(ink.rotate);
  if (ink.skewX) context.transform(1, 0, ink.skewX, 1, 0, 0);
  context.scale(ink.scaleX ?? 1, ink.scaleY ?? 1);
  context.font = ink.font;
  context.globalAlpha *= ink.alpha ?? 1;
  context.textAlign = ink.align ?? "center";
  context.textBaseline = ink.baseline ?? "middle";
  context.letterSpacing = `${ink.spacing ?? 0}px`;
  if (ink.shadow) {
    context.shadowColor = ink.shadow.color;
    context.shadowBlur = ink.shadow.blur;
    context.shadowOffsetX = ink.shadow.x ?? 0;
    context.shadowOffsetY = ink.shadow.y ?? 0;
  }
  if (ink.stroke) {
    context.lineJoin = "round";
    context.strokeStyle = ink.stroke.color;
    context.lineWidth = ink.stroke.width;
    context.strokeText(text, 0, 0);
  }
  context.fillStyle = ink.color ?? "#fff";
  context.fillText(text, 0, 0);
  context.restore();
}

export function seeded(seed: string): (key: string) => number {
  return (key) => {
    let hash = 2166136261;
    const text = `${seed}:${key}`;
    for (let at = 0; at < text.length; at++) {
      hash ^= text.charCodeAt(at);
      hash = Math.imul(hash, 16777619);
    }
    hash += hash << 13;
    hash ^= hash >>> 7;
    hash += hash << 3;
    hash ^= hash >>> 17;
    hash += hash << 5;
    return (hash >>> 0) / 4294967296;
  };
}
