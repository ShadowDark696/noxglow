import type { Lyrics } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const lyricsState = $state<{ current: Lyrics | null }>({ current: null });

export function startLyrics() {
  return listen("lyrics", (payload) => {
    lyricsState.current = payload;
  });
}
