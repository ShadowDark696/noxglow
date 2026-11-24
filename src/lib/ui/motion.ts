import { backOut, cubicIn, quintOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

interface PopOptions {
  y?: number;
  delay?: number;
  duration?: number;
  origin?: string;
}

export function popIn(node: HTMLElement, { y = 18, delay = 0, duration = 460, origin }: PopOptions = {}) {
  if (origin) node.style.transformOrigin = origin;
  return {
    delay,
    duration,
    easing: backOut,
    css: (t: number) => {
      const shown = Math.min(1, Math.max(0, t));
      const hidden = 1 - shown;
      return `opacity:${Math.min(1, shown * 1.8)};transform:translate3d(0,${(1 - t) * y}px,0) scale(${0.86 + 0.14 * t});filter:blur(${hidden * 10}px);clip-path:inset(${hidden * 30}% ${hidden * 14}% 0 ${hidden * 14}% round 28px)`;
    },
  } satisfies TransitionConfig;
}

export function popOut(node: HTMLElement, { y = 10, duration = 170 }: PopOptions = {}) {
  void node;
  return {
    duration,
    easing: cubicIn,
    css: (t: number) =>
      `opacity:${t};transform:translate3d(0,${(1 - t) * y}px,0) scale(${0.94 + 0.06 * t});filter:blur(${(1 - t) * 6}px)`,
  } satisfies TransitionConfig;
}

export function slideSection(node: HTMLElement, { delay = 0, duration = 420 }: PopOptions = {}) {
  void node;
  return {
    delay,
    duration,
    easing: quintOut,
    css: (t: number) =>
      `opacity:${t};transform:translate3d(${(1 - t) * 22}px,0,0);filter:blur(${(1 - t) * 8}px)`,
  } satisfies TransitionConfig;
}
