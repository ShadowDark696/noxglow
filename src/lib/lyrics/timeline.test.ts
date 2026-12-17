import { describe, expect, it } from "vitest";
import {
  clipWordEnds,
  finalizeTimeline,
  karaokeWords,
  shouldAnimateLetters,
  stableLineIndex,
  sungLineEndMs,
} from "./timeline";

describe("karaoke timeline", () => {
  it("animates letters on every sung word that is not rushed", () => {
    expect(shouldAnimateLetters("love", 0, 120)).toBe(false);
    expect(shouldAnimateLetters("love", 0, 300)).toBe(true);
    expect(shouldAnimateLetters("love", 0, 1200)).toBe(true);
    expect(shouldAnimateLetters("nooo", 0, 600)).toBe(true);
    expect(shouldAnimateLetters("oh", 0, 2000)).toBe(false);
  });

  it("holds the line until the next one when the gap is short", () => {
    expect(sungLineEndMs(1000, 0, 6000, [])).toBe(6000);
    expect(sungLineEndMs(1000, 0, 20_000, [])).toBe(5500);
    expect(sungLineEndMs(1000, 0, 6000, [{ text: "a", startMs: 1000, endMs: 3000 }])).toBe(3000);
  });

  it("caps each word at the next word start", () => {
    const words = clipWordEnds([
      { text: "one", startMs: 0, endMs: 900 },
      { text: "two", startMs: 500, endMs: 800 },
    ]);
    expect(words[0]!.endMs).toBe(500);
  });

  it("splits words that share a start by their letters", () => {
    const words = finalizeTimeline(
      [
        { text: "ab", startMs: 1000, endMs: 1000 },
        { text: "abcd", startMs: 1005, endMs: 1005 },
        { text: "x", startMs: 1600, endMs: 1800 },
      ],
      1000,
      2000,
    );
    expect(words[0]).toMatchObject({ startMs: 1000, endMs: 1200 });
    expect(words[1]).toMatchObject({ startMs: 1200, endMs: 1600 });
    expect(words[2]).toMatchObject({ startMs: 1600, endMs: 1800 });
  });

  it("keeps estimated words inside the sung line", () => {
    const words = karaokeWords({ startMs: 0, endMs: 3000, text: "hello there my friend" }, 3000);
    expect(words).toHaveLength(4);
    expect(words[0]!.startMs).toBe(0);
    expect(words[words.length - 1]!.endMs).toBe(3000);
    for (const [index, word] of words.entries()) {
      expect(word.endMs).toBeGreaterThan(word.startMs);
      if (index > 0) expect(word.startMs).toBeGreaterThanOrEqual(words[index - 1]!.endMs);
    }
  });

  it("waits 100 ms before leaving a line at its boundary", () => {
    const lines = [
      { startMs: 0, endMs: 1000, text: "a" },
      { startMs: 1000, endMs: 2000, text: "b" },
    ];
    expect(stableLineIndex(lines, 1, 0, 1050, 100)).toBe(0);
    expect(stableLineIndex(lines, 1, 0, 1150, 100)).toBe(1);
  });
});
