import type { HistoryEntry } from "@shared/contract";
import { describe, expect, it } from "vitest";
import { mergeHistoryEntries, normalizeHistoryFilter } from "./historyPage";

function entry(id: string, playedAt: number): HistoryEntry {
  return {
    track: {
      id,
      source: "local",
      title: id,
      artist: "",
      album: "",
      artworkUrl: null,
      durationMs: 0,
      explicit: false,
    },
    playedAt,
  };
}

describe("history page", () => {
  it("keeps the current order when appending a new page", () => {
    const first = [entry("a", 3), entry("b", 2)];
    const second = [entry("c", 1)];
    expect(mergeHistoryEntries(first, second).map((item) => item.track.id)).toEqual(["a", "b", "c"]);
  });

  it("drops entries that repeat after the history shifted between pages", () => {
    const first = [entry("a", 5), entry("b", 4)];
    const second = [entry("b", 4), entry("c", 3), entry("c", 3)];
    expect(mergeHistoryEntries(first, second).map((item) => item.track.id)).toEqual(["a", "b", "c"]);
  });

  it("keeps the same song when it was played at another time", () => {
    const first = [entry("a", 5)];
    const second = [entry("a", 2)];
    expect(mergeHistoryEntries(first, second)).toHaveLength(2);
  });

  it("trims the filter and treats blank text as no filter", () => {
    expect(normalizeHistoryFilter("  queen  ")).toBe("queen");
    expect(normalizeHistoryFilter("   ")).toBeUndefined();
    expect(normalizeHistoryFilter("")).toBeUndefined();
  });
});
