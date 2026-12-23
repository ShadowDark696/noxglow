import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HOLD_MS, MAX_ATTEMPTS, RETRY_MS, heldArtwork, holdArtwork } from "./heldArtwork.svelte";

class FakeImage {
  static requests: FakeImage[] = [];
  src = "";
  onload: (() => void) | null = null;
  onerror: (() => void) | null = null;

  constructor() {
    FakeImage.requests.push(this);
  }
}

function requestsFor(url: string): FakeImage[] {
  return FakeImage.requests.filter((image) => image.src === url);
}

function arrive(url: string): void {
  requestsFor(url).at(-1)?.onload?.();
}

function fail(url: string): void {
  requestsFor(url).at(-1)?.onerror?.();
}

describe("heldArtwork", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal("Image", FakeImage);
    FakeImage.requests = [];
  });

  afterEach(() => {
    holdArtwork(null);
    vi.runAllTimers();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("keeps the last cover while the next one is on its way", () => {
    holdArtwork("a");
    arrive("a");
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS - 1);
    expect(heldArtwork.url).toBe("a");
    holdArtwork("b");
    arrive("b");
    vi.advanceTimersByTime(HOLD_MS * 2);
    expect(heldArtwork.url).toBe("b");
  });

  it("lets go once nothing plays, even if the empty state repeats", () => {
    holdArtwork("a");
    arrive("a");
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS / 2);
    holdArtwork(null);
    vi.advanceTimersByTime(HOLD_MS / 2);
    expect(heldArtwork.url).toBeNull();
  });

  it("never offers a cover that has not loaded", () => {
    holdArtwork("a");
    expect(heldArtwork.url).toBeNull();
    arrive("a");
    expect(heldArtwork.url).toBe("a");
  });

  it("drops the old cover when the next one is broken", () => {
    holdArtwork("a");
    arrive("a");
    holdArtwork("broken");
    for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt += 1) {
      fail("broken");
      vi.advanceTimersByTime(RETRY_MS);
    }
    vi.advanceTimersByTime(HOLD_MS);
    holdArtwork("broken");
    expect(requestsFor("broken")).toHaveLength(MAX_ATTEMPTS);
    expect(heldArtwork.url).toBeNull();
  });

  it("takes a cover that only loads on the second try", () => {
    holdArtwork("a");
    fail("a");
    vi.advanceTimersByTime(RETRY_MS);
    arrive("a");
    expect(heldArtwork.url).toBe("a");
  });

  it("ignores a late cover from a song already skipped", () => {
    holdArtwork("a");
    holdArtwork("b");
    arrive("b");
    arrive("a");
    expect(heldArtwork.url).toBe("b");
  });

  it("keeps the cover when the same song comes back", () => {
    holdArtwork("a");
    arrive("a");
    holdArtwork(null);
    holdArtwork("a");
    vi.advanceTimersByTime(HOLD_MS * 2);
    expect(heldArtwork.url).toBe("a");
    expect(requestsFor("a")).toHaveLength(1);
  });
});
