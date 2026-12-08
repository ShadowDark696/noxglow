import { cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

export const slideIn: (node: Element) => TransitionConfig = () => ({
  duration: 520,
  easing: cubicOut,
  css: (t) => `opacity:${t};transform:translateY(${(1 - t) * 18}px);filter:blur(${(1 - t) * 6}px)`,
});

export const slideOut: (node: Element) => TransitionConfig = () => ({
  duration: 260,
  easing: cubicOut,
  css: (t) => `opacity:${t};transform:translateY(${(t - 1) * 12}px)`,
});
