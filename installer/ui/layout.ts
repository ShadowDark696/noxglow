export const FACE = "Gloock";
export const NAME = "Noxglow";

const STOPS = [0, 0.08, 0.8, 0.95, 1];

export interface Spot {
  x: number;
  y: number;
  radius: number;
}

export interface Lockup {
  size: number;
  start: number;
  rest: number;
  baseline: number;
  moon: Spot;
}

export function lockup(width: number, height: number, first: number, rest: number): Lockup {
  const ball = 0.86;
  const gap = 0.035;
  const span = first + rest + ball + gap * 2;
  const size = Math.min((width * 0.74) / span, height * 0.34);
  const start = (width - span * size) / 2;
  const baseline = height * 0.5;
  return {
    size,
    start,
    rest: start + (first + ball + gap * 2) * size,
    baseline,
    moon: {
      x: start + (first + gap + ball / 2) * size,
      y: baseline - 0.35 * size,
      radius: (ball / 2) * size,
    },
  };
}

export function stagePlace(width: number, height: number): Spot {
  return { x: width / 2, y: height * 0.335, radius: Math.min(height * 0.215, width * 0.2) };
}

export function linePlace(width: number, height: number): { baseline: number; size: number } {
  return { baseline: height * 0.735, size: Math.min(width * 0.11, height * 0.165) };
}

export function lineAt(progress: number): { index: number; fill: number } {
  const value = Math.max(0, Math.min(1, progress));
  const next = STOPS.findIndex((stop) => stop > value);
  const index = next === -1 ? STOPS.length - 2 : next - 1;
  const from = STOPS[index] ?? 0;
  const to = STOPS[index + 1] ?? 1;
  return { index, fill: (value - from) / (to - from) };
}

export function swing(t: number): number {
  return t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2;
}

export function follow(from: number, to: number, delta: number, rate: number): number {
  return from + (to - from) * (1 - Math.exp((-delta / 1000) * rate));
}

export function between(from: Spot, to: Spot, t: number): Spot {
  return {
    x: from.x + (to.x - from.x) * t,
    y: from.y + (to.y - from.y) * t,
    radius: from.radius + (to.radius - from.radius) * t,
  };
}
