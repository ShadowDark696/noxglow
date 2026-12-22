import type { NowPlaying } from "@shared/contract";
import { listen } from "@/lib/ipc/client";
import { lyricsState } from "./lyrics.svelte";
import { holdArtwork } from "./heldArtwork.svelte";
import { leaveClip } from "./wallpaper.svelte";

export const nowPlaying = $state<NowPlaying>({
  track: null,
  isPlaying: false,
  positionMs: 0,
  updatedAt: 0,
  shuffle: false,
  repeat: "off",
  volume: 1,
  trackGain: 0,
  liked: false,
});

export function startNowPlaying() {
  return listen("now-playing", (payload) => {
    const previous = nowPlaying.track;
    const incoming = payload.track;
    const isNewSong = incoming?.title !== previous?.title || incoming?.artist !== previous?.artist;
    if (isNewSong && previous) {
      lyricsState.current = null;
      leaveClip();
    }
    if (isNewSong && incoming) {
      lyricsState.loading = true;
    }
    if (incoming && previous && !incoming.artworkUrl && incoming.title === previous.title) {
      payload = { ...payload, track: { ...incoming, artworkUrl: previous.artworkUrl } };
    }
    Object.assign(nowPlaying, payload);
    holdArtwork(payload.track?.artworkUrl ?? null);
  });
}

export function interpolatedPositionMs(now: number = Date.now()): number {
  if (!nowPlaying.isPlaying) return nowPlaying.positionMs;
  const duration = nowPlaying.track?.durationMs ?? Infinity;
  return Math.min(duration, nowPlaying.positionMs + (now - nowPlaying.updatedAt));
}
