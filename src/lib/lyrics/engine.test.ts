import { describe, expect, it } from "vitest";
import {
  estimateWords,
  findActiveLineIndex,
  interludeAt,
  lineProgress,
  splitVocals,
  sungEndMs,
  wordProgress,
} from "./engine";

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

const gapLines = [
  { startMs: 4000, endMs: 6000, text: "first line", words: [{ text: "first", startMs: 4000, endMs: 4500 }] },
  { startMs: 6000, endMs: 20000, text: "second", words: [{ text: "second", startMs: 6000, endMs: 7000 }] },
  { startMs: 20000, endMs: 22000, text: "third" },
];

describe("interludeAt", () => {
  const playing = { synced: true, paused: false };

  it("shows the intro only when the song starts late enough", () => {
    expect(interludeAt(gapLines, -1, 2000, playing)).toEqual({ kind: "intro", progress: 0.5 });
    expect(interludeAt([{ ...gapLines[0]!, startMs: 1000 }], -1, 500, playing).kind).toBe("none");
  });

  it("opens a long gap after the sung end of the line", () => {
    expect(interludeAt(gapLines, 1, 6500, playing).kind).toBe("none");
    const gap = interludeAt(gapLines, 1, 13500, playing);
    expect(gap.kind).toBe("gap");
    expect(gap.progress).toBeCloseTo(0.5, 2);
  });

  it("opens a shorter silence when the line has sung word times", () => {
    const sung = [
      { startMs: 0, endMs: 5000, text: "a b", words: [{ text: "a", startMs: 0, endMs: 1000 }] },
      { startMs: 5000, endMs: 7000, text: "c" },
    ];
    expect(interludeAt(sung, 0, 2000, playing).kind).toBe("gap");
    expect(
      interludeAt([{ ...sung[0]!, words: undefined, endMs: 2000 }, sung[1]!], 0, 2000, playing).kind,
    ).toBe("none");
  });

  it("keeps a held line-synced line open for backing vocals", () => {
    const lines = [
      { startMs: 54730, endMs: 63710, text: "Ay cariño ay mi vida" },
      { startMs: 63710, endMs: 67530, text: "Nunca pero nunca" },
    ];
    expect(interludeAt(lines, 0, 61000, playing).kind).toBe("none");
  });

  it("opens a long instrumental after a line-synced line", () => {
    const lines = [
      { startMs: 84250, endMs: 118310, text: "Suéltala pa' que baile sola" },
      { startMs: 118310, endMs: 122360, text: "Lloro por quererte" },
    ];
    expect(interludeAt(lines, 0, 100000, playing).kind).toBe("gap");
  });

  it("keeps short gaps closed while playing and open while paused", () => {
    expect(interludeAt(gapLines, 0, 5000, playing).kind).toBe("none");
    expect(interludeAt(gapLines, 0, 5000, { synced: true, paused: true }).kind).toBe("gap");
  });

  it("opens the outro after the last line until the song ends", () => {
    const last = gapLines[gapLines.length - 1]!;
    const end = sungEndMs(last);
    const outro = interludeAt(gapLines, 2, end + 10000, { ...playing, durationMs: end + 20000 });
    expect(outro.kind).toBe("gap");
    expect(outro.progress).toBeCloseTo(0.5, 2);
    expect(interludeAt(gapLines, 2, end + 500, { ...playing, durationMs: end + 2000 }).kind).toBe("none");
  });

  it("never opens for unsynced lyrics", () => {
    expect(interludeAt(gapLines, 1, 13500, { synced: false, paused: false }).kind).toBe("none");
    expect(interludeAt([], -1, 0, playing).kind).toBe("none");
  });
});

describe("estimateWords", () => {
  const line = { startMs: 1000, endMs: 5000, text: "I will wait for you, under the burning sky" };

  it("keeps words ordered, inside the line and never shorter than a blink", () => {
    const words = estimateWords(line);
    expect(words.map((word) => word.text).join(" ")).toBe(line.text);
    words.forEach((word, index) => {
      expect(word.startMs).toBeGreaterThanOrEqual(line.startMs);
      expect(word.endMs).toBeLessThanOrEqual(line.endMs);
      expect(word.endMs - word.startMs).toBeGreaterThanOrEqual(120);
      if (index > 0) expect(word.startMs).toBeGreaterThan(words[index - 1]!.startMs);
    });
  });

  it("gives long words more time than short ones", () => {
    const words = estimateWords({ startMs: 0, endMs: 3000, text: "a beautiful day" });
    const length = (index: number) => words[index]!.endMs - words[index]!.startMs;
    expect(length(1)).toBeGreaterThan(length(0));
  });

  it("returns nothing for an empty line and keeps provider words", () => {
    expect(estimateWords({ startMs: 0, endMs: 1000, text: "   " })).toEqual([]);
    const timed = [{ text: "hey", startMs: 0, endMs: 300 }];
    expect(estimateWords({ startMs: 0, endMs: 1000, text: "hey", words: timed })).toBe(timed);
  });

  it("does not stretch a lone line across a long instrumental", () => {
    const words = estimateWords({ startMs: 0, endMs: 30000, text: "oh" });
    expect(words[0]!.endMs).toBeLessThanOrEqual(4500);
  });
});

describe("sweep timing", () => {
  it("never sweeps a word faster than the minimum", () => {
    const word = { text: "go", startMs: 1000, endMs: 1020 };
    expect(wordProgress(word, 1080)).toBeCloseTo(0.5, 2);
    expect(wordProgress(word, 1200)).toBe(1);
  });

  it("ends the sung part at the last word, not at the next line", () => {
    expect(sungEndMs(gapLines[1]!)).toBe(7000);
    expect(sungEndMs({ startMs: 0, endMs: 3000, text: "x" })).toBe(3000);
  });
});
