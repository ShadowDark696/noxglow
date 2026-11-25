import type {
  BeatFrame,
  CommandMap,
  EventMap,
  Lyrics,
  NowPlaying,
  Playlist,
  RepeatMode,
  Settings,
  SourceId,
  Track,
} from "@shared/contract";
import {
  initialNowPlaying,
  mockAlbums,
  mockLyrics,
  mockPalette,
  mockSettings,
  mockTracks,
  mockWallpaperUrl,
} from "./mockData";

type Handler = (payload: never) => void;

interface MockInput {
  positionMs?: number;
  volume?: number;
  value?: boolean | RepeatMode;
  patch?: Partial<Settings>;
  source?: SourceId;
  playlist?: Playlist;
  id?: string;
  track?: Track;
  lyrics?: Lyrics;
  [key: string]: unknown;
}

const handlers = new Map<keyof EventMap, Set<Handler>>();
let nowPlaying: NowPlaying = initialNowPlaying();
let settings: Settings = structuredClone(mockSettings);
let playlists: Playlist[] = [];
let likedMock: Track[] = [];
let isRunning = false;
let startedAt = 0;

function emit<K extends keyof EventMap>(event: K, payload: EventMap[K]): void {
  handlers.get(event)?.forEach((handler) => handler(payload as never));
}

function currentPosition(): number {
  if (!nowPlaying.isPlaying) return nowPlaying.positionMs;
  return nowPlaying.positionMs + (Date.now() - nowPlaying.updatedAt);
}

function publishNowPlaying(patch: Partial<NowPlaying>): void {
  nowPlaying = { ...nowPlaying, positionMs: currentPosition(), updatedAt: Date.now(), ...patch };
  emit("now-playing", nowPlaying);
}

function emitBeat(): void {
  if (!nowPlaying.isPlaying) {
    emit("beat", { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null });
    return;
  }
  const seconds = (Date.now() - startedAt) / 1000;
  const pulse = Math.max(0, Math.sin(seconds * Math.PI * 4)) ** 3;
  const frame: BeatFrame = {
    energy: 0.35 + pulse * 0.5,
    bass: pulse,
    mid: 0.4 + Math.sin(seconds * 3) * 0.2,
    high: 0.3 + Math.sin(seconds * 7) * 0.15,
    onset: pulse > 0.97,
    bpm: 120,
  };
  emit("beat", frame);
}

function publishSnapshot(): void {
  emit("now-playing", nowPlaying);
  emit("palette", mockPalette);
  emit("lyrics", mockLyrics);
  emit("artist-albums", mockAlbums);
  emit("up-next", mockTracks.slice(1));
  emit("wallpaper-media", { kind: "image", url: mockWallpaperUrl });
  emit("settings", settings);
  emit("power", { onBattery: false, fullscreenApp: false });
  if (new URLSearchParams(location.search).has("conflict")) {
    setTimeout(
      () => emit("conflict", { here: nowPlaying.track?.source ?? "ytmusic", there: "Spotify" }),
      1200,
    );
  }
}

function ensureRunning(): void {
  if (isRunning) return;
  isRunning = true;
  startedAt = Date.now();
  setInterval(emitBeat, 16);
  setInterval(() => publishNowPlaying({}), 1000);
  setTimeout(publishSnapshot, 0);
}

export function mockListen<K extends keyof EventMap>(event: K, handler: (payload: EventMap[K]) => void) {
  ensureRunning();
  const set = handlers.get(event) ?? new Set<Handler>();
  set.add(handler as Handler);
  handlers.set(event, set);
  return () => {
    set.delete(handler as Handler);
  };
}

function shiftTrack(step: number): void {
  const index = mockTracks.findIndex((track) => track.id === nowPlaying.track?.id);
  const target = mockTracks[(index + step + mockTracks.length) % mockTracks.length] ?? null;
  publishNowPlaying({ track: target, positionMs: 0, isPlaying: true });
  emit(
    "up-next",
    mockTracks.filter((track) => track.id !== target?.id),
  );
}

function mergeSettings(patch: Partial<Settings>): Settings {
  settings = { ...settings, ...patch };
  emit("settings", settings);
  return settings;
}

export async function mockInvoke<K extends keyof CommandMap>(
  command: K,
  args: CommandMap[K]["args"] | undefined,
): Promise<CommandMap[K]["result"]> {
  const input: MockInput = args ?? {};
  const byCommand: Record<string, () => unknown> = {
    open_settings: () => undefined,
    open_logs: () => undefined,
    wallpaper_videos: () => [],
    wallpaper_add_video: () => null,
    wallpaper_remove_video: () => undefined,
    resolve_conflict: () => undefined,
    play_pause: () => publishNowPlaying({ isPlaying: !nowPlaying.isPlaying }),
    next: () => shiftTrack(1),
    previous: () => shiftTrack(-1),
    seek: () => publishNowPlaying({ positionMs: input.positionMs ?? 0 }),
    set_volume: () => publishNowPlaying({ volume: input.volume ?? 1 }),
    set_shuffle: () => publishNowPlaying({ shuffle: input.value === true }),
    set_repeat: () => publishNowPlaying({ repeat: typeof input.value === "string" ? input.value : "off" }),
    like: () => {
      const track = input.track;
      if (!track) return false;
      const liked = !likedMock.some((entry) => entry.id === track.id);
      likedMock = liked ? [track, ...likedMock] : likedMock.filter((entry) => entry.id !== track.id);
      if (nowPlaying.track?.id === track.id) publishNowPlaying({ liked });
      return liked;
    },
    liked_tracks: () => likedMock,
    search: () => ({ top: mockTracks, artists: [], albums: mockAlbums }),
    get_settings: () => settings,
    set_settings: () => mergeSettings(input.patch ?? {}),
    set_source: () => mergeSettings(input.source ? { source: input.source } : {}),
    history_list: () => mockTracks.map((track, index) => ({ track, playedAt: Date.now() - index * 240_000 })),
    history_clear: () => undefined,
    lyrics_search: () => [mockLyrics, { ...mockLyrics, synced: false, source: "genius" }],
    lyrics_apply: () => emit("lyrics", input.lyrics ?? null),
    lyrics_sync: async () => {
      for (const stage of ["listen", "transcribe", "align"] as const) {
        emit("lyric-sync", { stage, percent: 0 });
        await new Promise((resolve) => setTimeout(resolve, 500));
      }
      const timed = { ...mockLyrics, source: `${input.lyrics?.source ?? "mock"} + voz` };
      emit("lyric-sync", { stage: "done", percent: 100 });
      emit("lyrics", timed);
      return timed;
    },
    lyrics_sync_ready: () => false,
    playlists_list: () => playlists,
    playlist_save: () => {
      const playlist = input.playlist;
      if (playlist) playlists = [...playlists.filter((entry) => entry.id !== playlist.id), playlist];
      return playlists;
    },
    playlist_delete: () => {
      playlists = playlists.filter((entry) => entry.id !== input.id);
      return playlists;
    },
    playlist_import: () => playlists,
    monitors: () => [{ id: "primary", name: "Primary", primary: true }],
  };
  return byCommand[command]?.() as CommandMap[K]["result"];
}
