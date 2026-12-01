import type { Lyrics, Track } from "@shared/contract";

export const OFFSET_LIMIT_MS = 30_000;

const asciiLower = (text: string) => text.trim().replace(/[A-Z]/g, (letter) => letter.toLowerCase());

export function offsetKey(track: Pick<Track, "artist" | "title" | "durationMs">): string {
  return `v8|${asciiLower(track.artist)}|${asciiLower(track.title)}|${Math.floor(track.durationMs / 1000)}`;
}

export function clampOffset(ms: number): number {
  return Math.max(-OFFSET_LIMIT_MS, Math.min(OFFSET_LIMIT_MS, Math.round(ms)));
}

export function shifted(lyrics: Lyrics, delta: number): Lyrics {
  if (delta === 0) return lyrics;
  const move = (ms: number) => Math.max(0, ms + delta);
  return {
    ...lyrics,
    lines: lyrics.lines.map((line) => ({
      ...line,
      startMs: move(line.startMs),
      endMs: move(line.endMs),
      words: line.words?.map((word) => ({ ...word, startMs: move(word.startMs), endMs: move(word.endMs) })),
    })),
  };
}

export function offsetLabel(ms: number): string {
  if (ms === 0) return "0.0 s";
  return `${ms > 0 ? "+" : "-"}${(Math.abs(ms) / 1000).toFixed(1)} s`;
}
