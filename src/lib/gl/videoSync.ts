import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";

const TOLERANCE_MS = 5000;
const DRIFT_SECONDS = 0.6;
const INTERVAL_MS = 500;

function isSameLength(video: HTMLVideoElement): boolean {
  const trackMs = nowPlaying.track?.durationMs ?? 0;
  if (!Number.isFinite(video.duration) || trackMs <= 0) return false;
  return Math.abs(video.duration * 1000 - trackMs) <= TOLERANCE_MS;
}

export function syncVideo(video: HTMLVideoElement): () => void {
  const timer = setInterval(() => {
    if (!isSameLength(video)) return;
    const target = interpolatedPositionMs() / 1000;
    if (Math.abs(video.currentTime - target) > DRIFT_SECONDS) video.currentTime = target;
  }, INTERVAL_MS);
  return () => clearInterval(timer);
}
