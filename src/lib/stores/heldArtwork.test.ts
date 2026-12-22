import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HOLD_MS, heldArtwork, holdArtwork } from "./heldArtwork.svelte";

describe("heldArtwork", () => {
  beforeEach(() => vi.useFakeTimers());

  afterEach(() => {
    vi.runAllTimers();
    holdArtwork(null);
    vi.runAllTimers();
    vi.useRealTimers();
  });

  it("keeps the last cover while the next one is on its way", () => {
    holdArtwork("a");
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS - 1);
    expect(heldArtwork.url).toBe("a");
    holdArtwork("b");
    vi.advanceTimersByTime(HOLD_MS * 2);
    expect(heldArtwork.url).toBe("b");
  });

  it("lets go once nothing plays, even if the empty state repeats", () => {
    holdArtwork("a");
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS / 2);
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS / 2);
    expect(heldArtwork.url).toBeNull();
  });
});
