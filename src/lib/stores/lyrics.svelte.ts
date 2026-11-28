import type { Lyrics } from "@shared/contract";
import { listen } from "@/lib/ipc/client";
import { toggleLyricsOnly } from "./ui.svelte";

export const lyricsState = $state<{ current: Lyrics | null }>({ current: null });

export function startLyrics() {
  return Promise.all([
    listen("lyrics", (payload) => {
      lyricsState.current = payload;
    }),
    listen("toggle-lyrics", () => toggleLyricsOnly()),
  ]);
}
