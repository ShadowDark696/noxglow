import type { LyricLine, LyricWord } from "@shared/contract";
import { estimateWords } from "./engine";

export interface KaraokeWord extends LyricWord {
  letters: boolean;
}

const GROUP_MS = 12;
const GROUP_WORD_MS = 80;
const MIN_WINDOW_MS = 250;
const LINE_FALLBACK_MS = 4000;
const HOLD_LINE_MS = 7500;
const LONE_LINE_MS = 4500;
const MIN_SUNG_MS = 120;
const LETTER_MS = 120;
const SUNG_SHARE = 0.78;
const ELONGATED_MS = 500;
const LETTERS_MIN_MS = 180;
const LETTERS_MS_PER_CHAR = 40;
const ELONGATED = /(.)\1{2,}/iu;
const ALPHANUMERIC = /[\p{L}\p{N}]/u;

function letterCount(text: string): number {
  return Math.max(1, Array.from(text.replace(/\s/g, "")).length);
}

export function shouldAnimateLetters(text: string, startMs: number, endMs: number): boolean {
  const chars = Array.from(text.trim());
  if (chars.length === 0) return false;
  const duration = endMs - startMs;
  if (ELONGATED.test(text) && duration >= ELONGATED_MS) return true;
  if (chars.length < 3) return false;
  return (
    duration >= LETTERS_MIN_MS && duration / chars.length >= LETTERS_MS_PER_CHAR && ALPHANUMERIC.test(text)
  );
}

export function clipWordEnds(words: LyricWord[]): LyricWord[] {
  return words.map((word, index) => {
    const start = word.startMs;
    const nextStart = words[index + 1]?.startMs;
    const slotEnd = nextStart !== undefined && nextStart > start ? nextStart : word.endMs;
    let end = word.endMs;
    if (!(end > start)) {
      if (slotEnd > start) {
        const maxSung = Math.max(MIN_SUNG_MS, (slotEnd - start) * SUNG_SHARE);
        end = Math.min(slotEnd, start + Math.max(100, Math.min(letterCount(word.text) * LETTER_MS, maxSung)));
      } else end = start + Math.max(MIN_SUNG_MS, letterCount(word.text) * LETTER_MS);
    } else end = Math.min(end, Math.max(start + 1, slotEnd));
    return end > start ? { ...word, endMs: end } : word;
  });
}

export function sungLineEndMs(
  startMs: number,
  listedEndMs: number,
  nextStartMs: number | undefined,
  words: LyricWord[],
): number {
  let lastEnd = Number.NaN;
  for (const word of words) {
    if (word.endMs > word.startMs)
      lastEnd = Number.isNaN(lastEnd) ? word.endMs : Math.max(lastEnd, word.endMs);
  }
  const hasNext = nextStartMs !== undefined && nextStartMs > startMs;
  if (Number.isFinite(lastEnd) && lastEnd > startMs + 40)
    return hasNext ? Math.min(lastEnd, nextStartMs) : lastEnd;
  if (hasNext) {
    return nextStartMs - startMs <= HOLD_LINE_MS
      ? nextStartMs
      : Math.min(nextStartMs, startMs + LONE_LINE_MS);
  }
  if (listedEndMs > startMs + 80) return listedEndMs;
  return startMs + LONE_LINE_MS;
}

function spreadGroup(group: LyricWord[], groupStart: number, slotEnd: number): LyricWord[] {
  if (group.length === 1) {
    const word = group[0]!;
    const end = word.endMs > groupStart ? Math.min(word.endMs, slotEnd) : slotEnd;
    return [{ ...word, startMs: groupStart, endMs: end }];
  }
  const total = group.reduce((sum, word) => sum + letterCount(word.text), 0) || group.length;
  const reach = Math.max(slotEnd, groupStart + group.length * GROUP_WORD_MS);
  let cursor = groupStart;
  return group.map((word, index) => {
    const isLast = index === group.length - 1;
    const left = group.length - index;
    const remain = Math.max(1, reach - cursor);
    const share = ((reach - groupStart) * letterCount(word.text)) / total;
    const maxTake = Math.max(1, remain - (left - 1));
    const from = cursor;
    cursor = isLast ? reach : cursor + Math.min(Math.max(share, 1), maxTake);
    return { ...word, startMs: from, endMs: cursor };
  });
}

export function finalizeTimeline(words: LyricWord[], lineStartMs: number, lineEndMs: number): LyricWord[] {
  const start = lineStartMs;
  const end = lineEndMs > start ? lineEndMs : start + LINE_FALLBACK_MS;
  const windowEnd = Math.max(end, start + MIN_WINDOW_MS);
  const clampTime = (value: number) => Math.max(start, Math.min(windowEnd, value));
  let cursor = start;
  const list = words
    .filter((word) => word.text.trim().length > 0)
    .map((word) => {
      const from = Math.max(cursor, Number.isFinite(word.startMs) ? clampTime(word.startMs) : start);
      cursor = from;
      return { ...word, startMs: from, endMs: Number.isFinite(word.endMs) ? clampTime(word.endMs) : from };
    });
  const groups: LyricWord[][] = [];
  for (const word of list) {
    const group = groups[groups.length - 1];
    if (group && Math.abs(word.startMs - group[0]!.startMs) <= GROUP_MS) {
      group.push({ ...word, startMs: group[0]!.startMs });
    } else groups.push([word]);
  }
  const spread = groups.flatMap((group, index) => {
    const groupStart = group[0]!.startMs;
    const nextStart = groups[index + 1]?.[0]?.startMs ?? windowEnd;
    return spreadGroup(group, groupStart, Math.max(groupStart + 1, nextStart));
  });
  return spread.map((word, index) => {
    const nextStart = spread[index + 1]?.startMs ?? windowEnd;
    const slotEnd = Math.max(word.startMs + 1, nextStart);
    return { ...word, endMs: Math.min(Math.max(word.endMs, word.startMs + 1), slotEnd) };
  });
}

function withLetters(words: LyricWord[]): KaraokeWord[] {
  return words.map((word) => ({
    ...word,
    letters: shouldAnimateLetters(word.text, word.startMs, word.endMs),
  }));
}

export function karaokeWords(line: LyricLine, nextStartMs?: number): KaraokeWord[] {
  const raw = estimateWords(line);
  if (raw.length === 0) return [];
  const lineEnd = sungLineEndMs(line.startMs, line.endMs, nextStartMs, raw);
  return withLetters(finalizeTimeline(clipWordEnds(raw), line.startMs, lineEnd));
}

export function backingWords(line: LyricLine): KaraokeWord[] {
  return withLetters(estimateWords(line));
}

export function stableLineIndex(
  lines: LyricLine[],
  found: number,
  previous: number,
  positionMs: number,
  holdMs: number,
): number {
  if (previous < 0 || found < 0 || found === previous || previous >= lines.length) return found;
  const boundary = found > previous ? lines[found]?.startMs : lines[previous]?.startMs;
  if (boundary !== undefined && Math.abs(positionMs - boundary) < holdMs) return previous;
  return found;
}
