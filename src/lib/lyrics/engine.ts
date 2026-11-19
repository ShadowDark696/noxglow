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
  const span = Math.max(1, word.endMs - word.startMs);
  return Math.min(1, Math.max(0, (positionMs - word.startMs) / span));
}

export function estimateWords(line: LyricLine): LyricWord[] {
  if (line.words && line.words.length > 0) return line.words;
  const tokens = line.text.split(/\s+/).filter(Boolean);
  const totalWeight = tokens.reduce((sum, token) => sum + token.length + 1, 0);
  const span = line.endMs - line.startMs;
  let cursor = line.startMs;
  return tokens.map((text) => {
    const share = ((text.length + 1) / totalWeight) * span;
    const word = { text, startMs: cursor, endMs: cursor + share };
    cursor += share;
    return word;
  });
}
