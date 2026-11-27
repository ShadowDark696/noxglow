import type { Sticker } from "@shared/contract";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createSpinQueue } from "./stickerSpin";

function sticker(id: string, angle = 0): Sticker {
  return { id, file: `${id}.png`, aspect: 1, spot: "player", x: 0.5, y: 0.5, size: 0.1, angle };
}

afterEach(() => {
  vi.useRealTimers();
});

describe("spin queue", () => {
  it("writes once for a burst of wheel steps", () => {
    vi.useFakeTimers();
    const save = vi.fn();
    const queue = createSpinQueue(save);
    let last = sticker("a");
    for (let step = 0; step < 12; step += 1) last = queue.push(last, 4);
    expect(save).not.toHaveBeenCalled();
    vi.advanceTimersByTime(400);
    expect(save).toHaveBeenCalledTimes(1);
    expect(save).toHaveBeenCalledWith({ ...sticker("a"), angle: 48 });
  });

  it("writes one per sticker spun in the same burst", () => {
    vi.useFakeTimers();
    const save = vi.fn();
    const queue = createSpinQueue(save);
    queue.push(sticker("a"), 4);
    queue.push(sticker("b"), -4);
    vi.advanceTimersByTime(400);
    expect(save).toHaveBeenCalledTimes(2);
    expect(save).toHaveBeenCalledWith({ ...sticker("a"), angle: 4 });
    expect(save).toHaveBeenCalledWith({ ...sticker("b"), angle: -4 });
  });

  it("waits again after each burst and keeps the running angle", () => {
    vi.useFakeTimers();
    const saved: Sticker[] = [];
    const queue = createSpinQueue((item) => saved.push(item));
    const first = queue.push(sticker("a"), 4);
    vi.advanceTimersByTime(400);
    expect(saved).toHaveLength(1);
    const second = queue.push({ ...first }, -4);
    vi.advanceTimersByTime(399);
    expect(saved).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(saved).toHaveLength(2);
    expect(second.angle).toBe(0);
    expect(saved[1]?.angle).toBe(0);
  });

  it("flushes immediately when asked", () => {
    vi.useFakeTimers();
    const save = vi.fn();
    const queue = createSpinQueue(save);
    queue.push(sticker("a"), 4);
    queue.flush();
    expect(save).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(400);
    expect(save).toHaveBeenCalledTimes(1);
  });
});
