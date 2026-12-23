export type FrameCap = 30 | 60 | 120;

export interface FrameStep {
  draw: boolean;
  due: number;
}

const SLACK_MS = 0.5;
const TIMER_FROM_MS = 25;
const TIMER_LEAD_MS = 12;

export function frameCapValue(value: unknown): FrameCap {
  return value === 30 || value === 120 ? value : 60;
}

export function frameIntervalMs(value: unknown): number {
  return 1000 / frameCapValue(value);
}

export function takeFrame(due: number, now: number, intervalMs: number): FrameStep {
  if (due <= 0) return { draw: true, due: now + intervalMs };
  if (now + SLACK_MS < due) return { draw: false, due };
  const steps = Math.floor((now + SLACK_MS - due) / intervalMs) + 1;
  return { draw: true, due: due + steps * intervalMs };
}

export function timerDelayMs(waitMs: number): number {
  return waitMs < TIMER_FROM_MS ? 0 : waitMs - TIMER_LEAD_MS;
}

export function laterFrame(waitMs: number, run: (now: number) => void): () => void {
  let frame = 0;
  const delay = timerDelayMs(waitMs);
  if (delay === 0) {
    frame = requestAnimationFrame(run);
    return () => cancelAnimationFrame(frame);
  }
  const timer = setTimeout(() => {
    frame = requestAnimationFrame(run);
  }, delay);
  return () => {
    clearTimeout(timer);
    cancelAnimationFrame(frame);
  };
}
