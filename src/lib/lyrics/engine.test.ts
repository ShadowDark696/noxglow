import { describe, expect, it } from "vitest";
import { estimateWords, findActiveLineIndex, lineProgress, splitVocals, wordProgress } from "./engine";

const lines = [
  { startMs: 0, endMs: 1000, text: "one" },
  { startMs: 1000, endMs: 2000, text: "two words" },
  { startMs: 3000, endMs: 4000, text: "three" },
];

describe("lyrics engine", () => {
  it("finds the active line", () => {
    expect(findActiveLineIndex(lines, -5)).toBe(-1);
    expect(findActiveLineIndex(lines, 0)).toBe(0);
    expect(findActiveLineIndex(lines, 1500)).toBe(1);
    expect(findActiveLineIndex(lines, 2500)).toBe(1);
    expect(findActiveLineIndex(lines, 9000)).toBe(2);
  });

  it("clamps line progress", () => {
    const line = lines[1]!;
    expect(lineProgress(line, 0)).toBe(0);
    expect(lineProgress(line, 1500)).toBeCloseTo(0.5);
    expect(lineProgress(line, 5000)).toBe(1);
  });

  it("splits a line into timed words", () => {
    const words = estimateWords(lines[1]!);
    expect(words).toHaveLength(2);
    expect(words[0]!.startMs).toBe(1000);
    expect(words[1]!.endMs).toBeCloseTo(2000);
  });
});

describe("splitVocals", () => {
  it("moves parenthesized text to a background vocal", () => {
    const split = splitVocals({ startMs: 0, endMs: 4000, text: "I can see it (see it now)" });
    expect(split.lead.text).toBe("I can see it");
    expect(split.background?.text).toBe("see it now");
  });

  it("keeps a line that is all background as the lead", () => {
    const split = splitVocals({ startMs: 0, endMs: 4000, text: "(ooh, ooh)" });
    expect(split.lead.text).toBe("ooh, ooh");
    expect(split.background).toBeNull();
  });
});

describe("syllables and backing vocals", () => {
  const word = {
    startMs: 0,
    endMs: 1000,
    text: "hello",
    syllables: [
      { startMs: 0, endMs: 200, text: "hel" },
      { startMs: 600, endMs: 1000, text: "lo" },
    ],
  };

  it("follows syllable timing instead of a straight line", () => {
    expect(wordProgress(word, 200)).toBeCloseTo(0.6);
    expect(wordProgress(word, 400)).toBeCloseTo(0.6);
    expect(wordProgress(word, 800)).toBeCloseTo(0.8);
    expect(wordProgress(word, 1000)).toBe(1);
  });

  it("uses the backing words from the provider", () => {
    const split = splitVocals({
      startMs: 0,
      endMs: 2000,
      text: "hello",
      words: [word],
      background: [{ startMs: 1200, endMs: 1800, text: "ooh" }],
    });
    expect(split.lead.text).toBe("hello");
    expect(split.background?.text).toBe("ooh");
    expect(split.background?.words?.[0]?.startMs).toBe(1200);
  });
});
