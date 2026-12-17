export type FrameCap = 30 | 60 | 120;

export interface FrameStep {
  draw: boolean;
  due: number;
}

const SLACK_MS = 0.5;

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
