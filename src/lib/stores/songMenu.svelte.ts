import type { Track } from "@shared/contract";

export interface SongMenuAction {
  label: string;
  run: () => void | Promise<unknown>;
  danger?: boolean;
}

export const songMenu = $state<{
  track: Track | null;
  x: number;
  y: number;
  extra: SongMenuAction[];
}>({ track: null, x: 0, y: 0, extra: [] });

export function openSongMenu(event: MouseEvent, track: Track, extra: SongMenuAction[] = []): void {
  event.preventDefault();
  event.stopPropagation();
  songMenu.track = track;
  songMenu.x = event.clientX;
  songMenu.y = event.clientY;
  songMenu.extra = extra;
}

export function closeSongMenu(): void {
  songMenu.track = null;
  songMenu.extra = [];
}

export function trackLink(track: Track): string | null {
  const id = track.id.includes(":") ? track.id.slice(track.id.indexOf(":") + 1) : track.id;
  if (id.includes(":")) return null;
  if (track.source === "spotify" || track.source === "spotify-web")
    return `https://open.spotify.com/track/${id}`;
  if (track.source === "ytmusic") return `https://music.youtube.com/watch?v=${id}`;
  if (track.source === "soundcloud") return `https://soundcloud.com/${id}`;
  return null;
}
