import type { NowPlaying } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const nowPlaying = $state<NowPlaying>({
  track: null,
  isPlaying: false,
  positionMs: 0,
  updatedAt: 0,
  shuffle: false,
  repeat: "off",
  volume: 1,
});

export function startNowPlaying() {
  return listen("now-playing", (payload) => Object.assign(nowPlaying, payload));
}

export function interpolatedPositionMs(now: number = Date.now()): number {
  if (!nowPlaying.isPlaying) return nowPlaying.positionMs;
  const duration = nowPlaying.track?.durationMs ?? Infinity;
  return Math.min(duration, nowPlaying.positionMs + (now - nowPlaying.updatedAt));
}
