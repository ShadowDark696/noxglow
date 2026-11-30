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
  showSongMenu(event.clientX, event.clientY, track, extra);
}

function showSongMenu(x: number, y: number, track: Track, extra: SongMenuAction[]): void {
  songMenu.track = track;
  songMenu.x = x;
  songMenu.y = y;
  songMenu.extra = extra;
}

const HOLD_MS = 480;

export function holdMenu(node: HTMLElement, track: Track) {
  let current = track;
  let timer = 0;
  let isHeld = false;
  const cancel = () => clearTimeout(timer);
  const start = (event: PointerEvent) => {
    if (event.button !== 0) return;
    cancel();
    const { clientX, clientY } = event;
    timer = window.setTimeout(() => {
      isHeld = true;
      showSongMenu(clientX, clientY, current, []);
    }, HOLD_MS);
  };
  const swallow = (event: MouseEvent) => {
    if (!isHeld) return;
    isHeld = false;
    event.preventDefault();
    event.stopPropagation();
  };
  node.addEventListener("pointerdown", start);
  node.addEventListener("pointerup", cancel);
  node.addEventListener("pointerleave", cancel);
  node.addEventListener("pointercancel", cancel);
  node.addEventListener("click", swallow, true);
  return {
    update(next: Track) {
      current = next;
    },
    destroy() {
      cancel();
      node.removeEventListener("pointerdown", start);
      node.removeEventListener("pointerup", cancel);
      node.removeEventListener("pointerleave", cancel);
      node.removeEventListener("pointercancel", cancel);
      node.removeEventListener("click", swallow, true);
    },
  };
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
