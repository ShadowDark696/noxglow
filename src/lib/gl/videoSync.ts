import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";

const TOLERANCE_MS = 5000;
const DRIFT_SECONDS = 0.6;
const INTERVAL_MS = 500;

function isSameLength(video: HTMLVideoElement): boolean {
  const trackMs = nowPlaying.track?.durationMs ?? 0;
  if (!Number.isFinite(video.duration) || trackMs <= 0) return false;
  return Math.abs(video.duration * 1000 - trackMs) <= TOLERANCE_MS;
}

const MAX_RETRIES = 4;

export function syncVideo(video: HTMLVideoElement): () => void {
  let retries = 0;
  const recover = () => {
    if (retries >= MAX_RETRIES) return;
    retries += 1;
    const resumeAt = video.currentTime;
    video.load();
    video.addEventListener(
      "loadedmetadata",
      () => {
        video.currentTime = resumeAt;
        video.play().catch(() => undefined);
      },
      { once: true },
    );
  };
  const reset = () => {
    retries = 0;
  };
  video.addEventListener("error", recover);
  video.addEventListener("playing", reset);
  const timer = setInterval(() => {
    if (!isSameLength(video)) return;
    const target = interpolatedPositionMs() / 1000;
    if (Math.abs(video.currentTime - target) > DRIFT_SECONDS) video.currentTime = target;
  }, INTERVAL_MS);
  return () => {
    clearInterval(timer);
    video.removeEventListener("error", recover);
    video.removeEventListener("playing", reset);
  };
}
