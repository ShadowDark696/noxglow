import type { Sticker } from "@shared/contract";

export interface SpinQueue {
  push(sticker: Sticker, delta: number): Sticker;
  flush(): void;
  pending(id: string): Sticker | undefined;
}

export function createSpinQueue(save: (sticker: Sticker) => void, delayMs = 400): SpinQueue {
  let items: Record<string, Sticker> = {};
  let timer: ReturnType<typeof setTimeout> | undefined;

  function flush(): void {
    clearTimeout(timer);
    const batch = Object.values(items);
    items = {};
    for (const item of batch) save(item);
  }

  return {
    push(sticker, delta) {
      const base = items[sticker.id] ?? sticker;
      const next = { ...base, angle: Math.round(base.angle + delta) };
      items[sticker.id] = next;
      clearTimeout(timer);
      timer = setTimeout(flush, delayMs);
      return next;
    },
    flush,
    pending: (id) => items[id],
  };
}
