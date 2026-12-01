import type { Lyrics } from "@shared/contract";
import { describe, expect, it } from "vitest";
import { clampOffset, offsetKey, offsetLabel, shifted } from "./offset";

const lyrics: Lyrics = {
  synced: true,
  source: "lrclib",
  lines: [
    { text: "uno", startMs: 300, endMs: 1200, words: [{ text: "uno", startMs: 300, endMs: 1200 }] },
    { text: "dos", startMs: 1500, endMs: 2600 },
  ],
};

describe("lyric offset", () => {
  it("builds the same key as the backend, lowering only ascii", () => {
    expect(offsetKey({ artist: " Aurora ", title: "Runaway", durationMs: 123_900 })).toBe(
      "v8|aurora|runaway|123",
    );
    expect(offsetKey({ artist: "ÁLVARO Soler", title: "Sofía", durationMs: 200_000 })).toBe(
      "v8|Álvaro soler|sofía|200",
    );
  });

  it("moves lines and words by the difference and never below zero", () => {
    const later = shifted(lyrics, 500);
    expect(later.lines[0]!.startMs).toBe(800);
    expect(later.lines[0]!.words![0]!.endMs).toBe(1700);
    const sooner = shifted(lyrics, -1000);
    expect(sooner.lines[0]!.startMs).toBe(0);
    expect(sooner.lines[1]!.startMs).toBe(500);
    expect(shifted(lyrics, 0)).toBe(lyrics);
  });

  it("clamps to the backend range and labels the value", () => {
    expect(clampOffset(45_000)).toBe(30_000);
    expect(clampOffset(-31_000)).toBe(-30_000);
    expect(offsetLabel(300)).toBe("+0.3 s");
    expect(offsetLabel(-1500)).toBe("-1.5 s");
    expect(offsetLabel(0)).toBe("0.0 s");
  });
});
