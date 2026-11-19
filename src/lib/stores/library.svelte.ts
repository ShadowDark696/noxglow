import type { Album, Track } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const library = $state<{ albums: Album[]; upNext: Track[] }>({ albums: [], upNext: [] });

export function startLibrary() {
  const stops = [
    listen("artist-albums", (payload) => {
      library.albums = payload;
    }),
    listen("up-next", (payload) => {
      library.upNext = payload;
    }),
  ];
  return Promise.all(stops);
}
