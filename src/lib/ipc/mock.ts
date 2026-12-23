import type {
  BeatFrame,
  CommandMap,
  EventMap,
  HistoryEntry,
  IntegrationsReady,
  Lyrics,
  NowPlaying,
  Playlist,
  RepeatMode,
  SmartList,
  Settings,
  SourceId,
  Sticker,
  Track,
  LocalFolderAdded,
  LocalFolders,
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
const isIdle = new URLSearchParams(location.search).has("idle");
let nowPlaying: NowPlaying = isIdle
  ? { ...initialNowPlaying(), track: null, isPlaying: false }
  : initialNowPlaying();
let settings: Settings = structuredClone(mockSettings);
let playlists: Playlist[] = [];
let smartLists: SmartList[] = [];
let likedMock: Track[] = [];
let mockIntegrations: IntegrationsReady = {
  lastfm: false,
  listenbrainz: false,
  discord: false,
  lastfmUser: "",
  listenbrainzUser: "",
  discordAppId: "",
};
let upNextMock: Track[] = mockTracks.slice(1);
let mockOffset = 0;
let mockHistoryEntries: HistoryEntry[] | null = null;

const stickerArt = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240"><circle cx="120" cy="120" r="112" fill="#ffcf6b"/><circle cx="86" cy="98" r="13" fill="#231f20"/><circle cx="154" cy="98" r="13" fill="#231f20"/><path d="M74 154c28 28 64 28 92 0" stroke="#231f20" stroke-width="12" fill="none" stroke-linecap="round"/></svg>',
)}`;

let mockStickers: Sticker[] = new URLSearchParams(location.search).has("stickers")
  ? [
      {
        id: "mock-player",
        file: "mock-player.png",
        aspect: 1,
        spot: "player",
        x: 0.82,
        y: 0.8,
        size: 0.11,
        angle: 0,
      },
      {
        id: "mock-playlist",
        file: "mock-playlist.png",
        aspect: 1,
        spot: "playlist",
        x: 0.28,
        y: 0.34,
        size: 0.1,
        angle: -12,
      },
    ]
  : [];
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

let wasKicking = false;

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
  if (frame.onset && !wasKicking) emit("kick", frame);
  wasKicking = frame.onset;
}

function publishSnapshot(): void {
  const query = new URLSearchParams(location.search);
  emit("now-playing", nowPlaying);
  emit("palette", mockPalette);
  emit("lyrics", mockLyrics);
  emit("artist-albums", mockAlbums);
  emit("up-next", upNextMock);
  if (isIdle) emit("wallpaper-media", null);
  else if (query.has("clip")) emit("wallpaper-media", { kind: "video", url: "about:blank?/embed?v=slow" });
  else emit("wallpaper-media", { kind: "image", url: mockWallpaperUrl });
  emit("settings", settings);
  emit("power", {
    onBattery: false,
    fullscreenApp: false,
    energySaver: false,
    away: false,
    desktopFront: true,
    wallpaperEngine: query.has("engine"),
  });
  if (query.has("conflict")) {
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

let mockFolders: LocalFolders = {
  folders: [
    { path: "C:\\Users\\you\\Music", tracks: 412, available: true },
    { path: "E:\\Backup\\Discografias", tracks: 1, available: false },
  ],
  loose: 38,
};

function addMockFolder(path: string): LocalFolderAdded {
  const known = mockFolders.folders.some((entry) => entry.path === path);
  if (!known) {
    mockFolders = {
      ...mockFolders,
      folders: [...mockFolders.folders, { path, tracks: 24, available: true }],
    };
  }
  return { path, tracks: 24, added: known ? 0 : 24, known };
}

function shiftTrack(step: number): void {
  const index = mockTracks.findIndex((track) => track.id === nowPlaying.track?.id);
  const target = mockTracks[(index + step + mockTracks.length) % mockTracks.length] ?? null;
  publishNowPlaying({ track: target, positionMs: 0, isPlaying: true });
  upNextMock = mockTracks.filter((track) => track.id !== target?.id);
  emit("up-next", upNextMock);
}

function mergeSettings(patch: Partial<Settings>): Settings {
  settings = { ...settings, ...patch };
  emit("settings", settings);
  return settings;
}

function mockHistoryRows(): HistoryEntry[] {
  mockHistoryEntries ??= mockTracks.map((track, index) => ({
    track,
    playedAt: Date.now() - index * 240_000,
  }));
  return mockHistoryEntries;
}

export async function mockInvoke<K extends keyof CommandMap>(
  command: K,
  args: CommandMap[K]["args"] | undefined,
): Promise<CommandMap[K]["result"]> {
  const input: MockInput = args ?? {};
  const byCommand: Record<string, () => unknown> = {
    open_settings: () => undefined,
    open_logs: () => undefined,
    replay_events: () => undefined,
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
    queue_reorder: () => {
      const from = Number(input.from);
      const to = Number(input.to);
      const track = upNextMock[from];
      if (!track || to < 0 || to >= upNextMock.length || from === to) return upNextMock;
      upNextMock = upNextMock.filter((_, index) => index !== from);
      upNextMock.splice(to, 0, track);
      emit("up-next", upNextMock);
      return upNextMock;
    },
    queue_add: () => {
      const added = input.track as Track;
      upNextMock = input.next ? [added, ...upNextMock] : [...upNextMock, added];
      emit("up-next", upNextMock);
      return upNextMock;
    },
    queue_remove: () => {
      upNextMock = upNextMock.filter((_, index) => index !== Number(input.index));
      emit("up-next", upNextMock);
      return upNextMock;
    },
    history_list: () => {
      const filter = String(input.filter ?? "")
        .trim()
        .toLowerCase();
      const page = Math.max(0, Number(input.page ?? 0));
      const limit = Math.max(1, Math.min(500, Number(input.limit ?? 100)));
      const rows = mockHistoryRows().filter(
        (row) => !filter || `${row.track.title} ${row.track.artist}`.toLowerCase().includes(filter),
      );
      return rows.slice(page * limit, (page + 1) * limit);
    },
    history_clear: () => {
      const rows = mockHistoryRows();
      const before = Number(input.before ?? 0);
      if (!before) {
        mockHistoryEntries = [];
        return rows.length;
      }
      const kept = rows.filter((row) => row.playedAt >= before);
      mockHistoryEntries = kept;
      return rows.length - kept.length;
    },
    history_stats: () => ({
      listens: 42,
      minutes: 151,
      topTracks: mockTracks.slice(0, 5).map((track, index) => ({
        id: track.id,
        title: track.title,
        artist: track.artist,
        listens: 12 - index * 2,
        minutes: 40 - index * 6,
      })),
      topArtists: mockTracks.slice(0, 4).map((track, index) => ({
        id: track.artist,
        title: track.artist,
        artist: track.artist,
        listens: 15 - index * 3,
        minutes: 52 - index * 9,
      })),
      topSources: [
        { source: "ytmusic", listens: 30, minutes: 104 },
        { source: "spotify", listens: 9, minutes: 35 },
        { source: "local", listens: 3, minutes: 12 },
      ],
    }),
    lyrics_offset_get: () => mockOffset,
    lyrics_offset_set: () => {
      mockOffset = Number(input.ms ?? 0);
    },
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
    lyrics_studio_ready: () => false,
    lyrics_studio_install: () => undefined,
    lyrics_sync_listen: () => undefined,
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
    playlists_web_sync: () => playlists,
    smart_lists: () => smartLists,
    smart_list_save: () => {
      const list = input.list as SmartList;
      smartLists = [
        ...smartLists.filter((entry) => entry.id !== list.id),
        { ...list, count: mockTracks.length },
      ];
      return smartLists;
    },
    smart_list_delete: () => {
      smartLists = smartLists.filter((entry) => entry.id !== input.id);
      return smartLists;
    },
    smart_list_tracks: () => mockTracks.slice(0, 12),
    import_playlist: () => playlists,
    export_playlist: () => playlists.find((entry) => entry.id === input.playlistId)?.tracks.length ?? 0,
    monitors: () => [
      { id: "primary", name: "Primary", primary: true },
      { id: "side", name: "DELL U2419H", primary: false },
    ],
    wallpaper_cache_size: () => 183_500_000,
    wallpaper_cache_clear: () => undefined,
    storage_usage: () => ({
      database: 8_400_000,
      artwork: 86_000_000,
      lyrics: 7_500_000,
      logs: 1_200_000,
      clips: 183_500_000,
    }),
    bridge_setup: () => ({ path: "C:/Users/you/AppData/Local/app.noxglow.desktop/bridge", opened: true }),
    local_folders: () => mockFolders,
    local_add_folder: () => addMockFolder(String(input.path)),
    local_pick_folder: () => addMockFolder("D:\\Discos\\Vinilos"),
    local_remove_folder: () => {
      mockFolders =
        input.path === null
          ? { ...mockFolders, loose: 0 }
          : { ...mockFolders, folders: mockFolders.folders.filter((entry) => entry.path !== input.path) };
      return mockFolders;
    },
    stickers_list: () => mockStickers,
    sticker_add: () => null,
    sticker_update: () => {
      const sticker = input.sticker as Sticker;
      mockStickers = mockStickers.map((entry) => (entry.id === sticker.id ? sticker : entry));
      return mockStickers;
    },
    sticker_remove: () => {
      mockStickers = mockStickers.filter((entry) => entry.id !== input.id);
      return mockStickers;
    },
    stickers_clear: () => {
      mockStickers = [];
      return mockStickers;
    },
    sticker_url: () => stickerArt,
    cut_sticker: () => String(input.imagePath ?? "").replace(/\.\w+$/, "-cut.png"),
    artist_page: () => ({
      name: String(input.name ?? ""),
      bio: "Mock artist biography used while the backend is not running.",
      imageUrl: mockAlbums[0]?.artworkUrl ?? null,
      topSongs: mockTracks,
      albums: mockAlbums,
    }),
    extension_state: () => ({
      connected: false,
      copied: false,
      version: "0.4.5",
      browser: "Brave",
      page: "brave://extensions",
      folder: null,
    }),
    extension_open_folder: () => undefined,
    integrations_ready: () => mockIntegrations,
    integration_save: () => {
      const service = String(input.service ?? "");
      const values = (input.values ?? {}) as Record<string, string>;
      if (service === "discord") {
        mockIntegrations = { ...mockIntegrations, discord: !!values.appId, discordAppId: values.appId ?? "" };
      }
      if (service === "listenbrainz") {
        mockIntegrations = { ...mockIntegrations, listenbrainz: true, listenbrainzUser: "demo" };
      }
      return mockIntegrations;
    },
    integration_forget: () => mockIntegrations,
    lastfm_login_start: () => undefined,
    lastfm_login_finish: () => {
      mockIntegrations = { ...mockIntegrations, lastfm: true, lastfmUser: "demo" };
      return mockIntegrations;
    },
    open_web: () => undefined,
    remote_info: () => ({
      url: "http://192.168.0.10:47832/?token=mock-token",
      qr: `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240"><rect width="240" height="240" fill="#fff"/><rect x="20" y="20" width="60" height="60" fill="#000"/><rect x="160" y="20" width="60" height="60" fill="#000"/><rect x="20" y="160" width="60" height="60" fill="#000"/></svg>')}`,
      online: true,
    }),
    guest_link_start: () => ({
      state: "online",
      url: "https://example.trycloudflare.com/party?key=mock",
      message: null,
    }),
    guest_link_stop: () => ({ state: "off", url: null, message: null }),
    guest_link_status: () => ({ state: "off", url: null, message: null }),
    tv_scan: () => [{ name: "Aguelito", host: "192.168.0.21", hasDebugging: true }],
    tv_cast: () => "playing",
    tv_stop: () => undefined,
    guest_requests: () => [],
    guest_resolve: () => [],
    lyrics_translate_ready: () => false,
    update_install: () => false,
    curtain_toggle: () => false,
    update_check: () => ({
      current: "0.1.0",
      latest: "0.1.0",
      available: false,
      notes: null,
      url: null,
    }),
  };
  return byCommand[command]?.() as CommandMap[K]["result"];
}
