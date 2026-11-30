import type { LyricLine, LyricWord } from "@shared/contract";

export function findActiveLineIndex(lines: LyricLine[], positionMs: number): number {
  let low = 0;
  let high = lines.length - 1;
  let found = -1;
  while (low <= high) {
    const middle = (low + high) >> 1;
    const line = lines[middle];
    if (line && line.startMs <= positionMs) {
      found = middle;
      low = middle + 1;
    } else high = middle - 1;
  }
  return found;
}

export function lineProgress(line: LyricLine, positionMs: number): number {
  const span = Math.max(1, line.endMs - line.startMs);
  return Math.min(1, Math.max(0, (positionMs - line.startMs) / span));
}

export function wordProgress(word: LyricWord, positionMs: number): number {
  if (!(word.endMs > word.startMs)) return positionMs >= word.startMs ? 1 : 0;
  return clamp01((positionMs - word.startMs) / (word.endMs - word.startMs));
}

const MIN_WORD_MS = 120;
const MAX_MS_PER_WEIGHT = 650;
const LEADING_SHARE = 0.9;
const PHRASE_PACE_SHARE = 0.85;
const PHRASE_HOLD = 1.15;
const FUNCTION_WORDS =
  /^(a|an|the|in|on|at|to|of|for|and|but|or|so|if|is|it|as|my|by|he|she|we|me|i|you|y|o|e|u|el|la|los|las|un|una|de|del|al|en|con|por|que|mi|tu|su|se|te|lo|le|no|ni)$/i;
const VOWEL_RUNS = /[aeiouyáéíóúüäöAEIOUYÁÉÍÓÚÜÄÖ]+/gi;
const PHRASE_END = /[,;:!?…—-]$/;

function wordWeight(word: string): number {
  const letters = Array.from(word.replace(/[^\p{L}\p{N}]/gu, ""));
  const length = letters.length || word.length;
  const syllables = Math.max(1, word.match(VOWEL_RUNS)?.length ?? Math.round(length / 3));
  let weight = syllables + (length > 5 ? (length - 5) * 0.12 : 0);
  if (FUNCTION_WORDS.test(word.replace(/[^\p{L}]/gu, ""))) weight = Math.min(weight, 0.82);
  return weight;
}

function sum(values: number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

function phrasedWords(
  tokens: string[],
  weights: number[],
  breaks: boolean[],
  start: number,
  span: number,
): LyricWord[] {
  const phrases: number[][] = [[]];
  tokens.forEach((_, index) => {
    phrases[phrases.length - 1]!.push(index);
    if (breaks[index]) phrases.push([]);
  });
  const total = sum(weights) || 1;
  const words: LyricWord[] = [];
  let windowStart = start;
  phrases.forEach((phrase, phraseIndex) => {
    const phraseWeight = sum(phrase.map((index) => weights[index]!));
    const isLastPhrase = phraseIndex === phrases.length - 1;
    const windowSpan = isLastPhrase ? start + span - windowStart : (span * phraseWeight) / total;
    const pace = Math.min(MAX_MS_PER_WEIGHT, (windowSpan * PHRASE_PACE_SHARE) / phraseWeight);
    let cursor = windowStart;
    phrase.forEach((index, position) => {
      const isPhraseEnd = position === phrase.length - 1;
      const natural = Math.max(MIN_WORD_MS, weights[index]! * pace);
      const holdEnd = isLastPhrase
        ? windowStart + windowSpan
        : Math.min(windowStart + windowSpan, cursor + natural * PHRASE_HOLD);
      const end = isPhraseEnd ? Math.max(cursor + MIN_WORD_MS, holdEnd) : cursor + natural;
      words.push({ text: tokens[index]!, startMs: Math.round(cursor), endMs: Math.round(end) });
      cursor = end;
    });
    windowStart += windowSpan;
  });
  return words;
}

function evenWords(tokens: string[], weights: number[], start: number, end: number): LyricWord[] {
  const span = end - start;
  const leading = weights.slice(0, -1);
  const sumLeading = sum(leading) || 1;
  let leadingTime = 0;
  if (tokens.length > 1) {
    const sumAll = sumLeading + weights[weights.length - 1]!;
    leadingTime = Math.min((span * LEADING_SHARE * sumLeading) / sumAll, sumLeading * MAX_MS_PER_WEIGHT);
  }
  let cursor = start;
  return tokens.map((text, index) => {
    const isLast = index === tokens.length - 1;
    const from = cursor;
    cursor = isLast
      ? end
      : from + Math.max(MIN_WORD_MS, Math.round((leadingTime * weights[index]!) / sumLeading));
    return { text, startMs: from, endMs: cursor };
  });
}

const HOLD_GAP_MS = 5000;
const SUNG_MIN_MS = 1500;
const SUNG_BASE_MS = 600;
const SUNG_LETTER_MS = 90;
const LONE_LINE_MS = 4500;

export function sungEndMs(line: LyricLine): number {
  if (line.words && line.words.length > 0) {
    const leadEnd = line.words[line.words.length - 1]!.endMs;
    const backgroundEnd = line.background?.[line.background.length - 1]?.endMs ?? 0;
    return Math.min(line.endMs, Math.max(leadEnd, backgroundEnd));
  }
  if (line.endMs - line.startMs < HOLD_GAP_MS) return line.endMs;
  const letters = line.text.replace(/\s+/g, "").length;
  const sung = Math.min(LONE_LINE_MS, Math.max(SUNG_MIN_MS, SUNG_BASE_MS + letters * SUNG_LETTER_MS));
  return Math.min(line.endMs, line.startMs + sung);
}

export function estimateWords(line: LyricLine): LyricWord[] {
  if (line.words && line.words.length > 0) return line.words;
  const tokens = line.text.split(/\s+/).filter(Boolean);
  if (tokens.length === 0) return [];
  const span = Math.max(1, sungEndMs(line) - line.startMs);
  const weights = tokens.map(wordWeight);
  const breaks = tokens.map((token, index) => index < tokens.length - 1 && PHRASE_END.test(token));
  if (breaks.some(Boolean)) return phrasedWords(tokens, weights, breaks, line.startMs, span);
  return evenWords(tokens, weights, line.startMs, line.startMs + span);
}

export interface VocalSplit {
  lead: LyricLine;
  background: LyricLine | null;
}

const PAREN_GROUP = /\(([^()]*)\)/g;

export function splitVocals(line: LyricLine): VocalSplit {
  if (line.background && line.background.length > 0) {
    const text = line.background.map((word) => word.text).join(" ");
    return { lead: line, background: { ...line, text, words: line.background, background: undefined } };
  }
  if (!line.text.includes("(")) return { lead: line, background: null };
  const parts: string[] = [];
  const lead = line.text
    .replace(PAREN_GROUP, (_, inner: string) => {
      if (inner.trim()) parts.push(inner.trim());
      return " ";
    })
    .replace(/\s+/g, " ")
    .trim();
  if (parts.length === 0) return { lead: line, background: null };
  const backgroundText = parts.join(" ");
  if (!lead) return { lead: { ...line, text: backgroundText, words: undefined }, background: null };
  const inside = new Set<number>();
  if (line.words) {
    let depth = 0;
    line.words.forEach((word, index) => {
      if (word.text.includes("(")) depth += 1;
      if (depth > 0) inside.add(index);
      if (word.text.includes(")")) depth = Math.max(0, depth - 1);
    });
  }
  const clean = (word: LyricWord) => ({ ...word, text: word.text.replace(/[()]/g, "") });
  const leadWords = line.words?.filter((_, index) => !inside.has(index)).map(clean);
  const backgroundWords = line.words?.filter((_, index) => inside.has(index)).map(clean);
  return {
    lead: { ...line, text: lead, words: leadWords && leadWords.length > 0 ? leadWords : undefined },
    background: {
      ...line,
      text: backgroundText,
      words: backgroundWords && backgroundWords.length > 0 ? backgroundWords : undefined,
    },
  };
}

export const INTERLUDE_MIN_MS = 4000;
const OUTRO_GUESS_MS = 12000;
export const WORD_INTERLUDE_MIN_MS = 3000;
export const LINE_INTERLUDE_MIN_MS = 9000;
export const INTRO_MIN_MS = 3000;

export interface Interlude {
  kind: "none" | "intro" | "gap";
  progress: number;
}

interface InterludeOptions {
  synced: boolean;
  paused: boolean;
  durationMs?: number;
}

export function clamp01(value: number): number {
  return Math.min(1, Math.max(0, value));
}

export function interludeAt(
  lines: LyricLine[],
  activeIndex: number,
  positionMs: number,
  { synced, paused, durationMs = 0 }: InterludeOptions,
): Interlude {
  if (!synced || lines.length === 0) return { kind: "none", progress: 0 };
  const firstStart = lines[0]!.startMs;
  if (activeIndex < 0) {
    if (firstStart < INTRO_MIN_MS) return { kind: "none", progress: 0 };
    return { kind: "intro", progress: clamp01(positionMs / firstStart) };
  }
  const active = lines[activeIndex];
  const next = lines[activeIndex + 1];
  if (!active) return { kind: "none", progress: 0 };
  if (!next) {
    const outroStart = sungEndMs(active);
    const outroEnd = durationMs > outroStart ? durationMs : outroStart + OUTRO_GUESS_MS;
    if (outroEnd - outroStart < INTERLUDE_MIN_MS || positionMs < outroStart)
      return { kind: "none", progress: 0 };
    return { kind: "gap", progress: clamp01((positionMs - outroStart) / (outroEnd - outroStart)) };
  }
  const gapStart = sungEndMs(active);
  const gap = next.startMs - gapStart;
  const minimum = active.words && active.words.length > 0 ? WORD_INTERLUDE_MIN_MS : LINE_INTERLUDE_MIN_MS;
  const isOpen = gap >= minimum || (paused && gap > 0);
  if (!isOpen || positionMs < gapStart) return { kind: "none", progress: 0 };
  return { kind: "gap", progress: clamp01((positionMs - gapStart) / Math.max(1, gap)) };
}
