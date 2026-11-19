import { interpolatedPositionMs } from "./nowPlaying.svelte";

export const progress = $state({ ms: 0 });

export function startProgress(): () => void {
  const timer = setInterval(() => {
    progress.ms = interpolatedPositionMs();
  }, 100);
  return () => clearInterval(timer);
}
