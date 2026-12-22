import type {
  BridgeBrowser,
  CommandMap,
  ConflictChoice,
  EventMap,
  Lyrics,
  Sticker,
  StickerSpot,
  Track,
} from "@shared/contract";
import { invoke as tauriInvoke, isTauri } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { mockInvoke, mockListen } from "./mock";
import { netInvoke, netListen, tvToken } from "./net";

export type Unlisten = () => void;

type CommandArgs<K extends keyof CommandMap> = CommandMap[K]["args"] extends void
  ? []
  : [args: CommandMap[K]["args"]];

const useNet = tvToken !== null;
const useMock = !useNet && (import.meta.env.VITE_MOCK === "1" || !isTauri());

export function windowLabel(): string {
  if (useNet) return "tv";
  if (useMock) return new URLSearchParams(location.search).get("window") ?? "desktop";
  return getCurrentWindow().label;
}

export async function listen<K extends keyof EventMap>(
  event: K,
  handler: (payload: EventMap[K]) => void,
): Promise<Unlisten> {
  if (useNet) return netListen(event, handler);
  if (useMock) return mockListen(event, handler);
  return tauriListen<EventMap[K]>(event, (message) => handler(message.payload));
}

export async function invoke<K extends keyof CommandMap>(
  command: K,
  ...args: CommandArgs<K>
): Promise<CommandMap[K]["result"]> {
  if (useNet) return netInvoke(command);
  if (useMock) return mockInvoke(command, args[0]);
  return tauriInvoke<CommandMap[K]["result"]>(command, args[0] as Record<string, unknown> | undefined);
}

export const playPause = () => invoke("play_pause");
export const openSettings = () => invoke("open_settings");
export const openLogs = () => invoke("open_logs");
export const wallpaperVideos = () => invoke("wallpaper_videos");
export const addWallpaperVideo = () => invoke("wallpaper_add_video");
export const removeWallpaperVideo = (path: string) => invoke("wallpaper_remove_video", { path });
export const resolveConflict = (keep: ConflictChoice) => invoke("resolve_conflict", { keep });
export const next = () => invoke("next");
export const previous = () => invoke("previous");
export const seek = (positionMs: number) => invoke("seek", { positionMs });
export const setVolume = (volume: number) => invoke("set_volume", { volume });
export const setShuffle = (value: boolean) => invoke("set_shuffle", { value });
export const setRepeat = (value: CommandMap["set_repeat"]["args"]["value"]) =>
  invoke("set_repeat", { value });
export const search = (query: string, source: CommandMap["search"]["args"]["source"]) =>
  invoke("search", { query, source });
export const getSettings = () => invoke("get_settings");
export const setSettings = (patch: CommandMap["set_settings"]["args"]["patch"]) =>
  invoke("set_settings", { patch });
export const getMonitors = () => invoke("monitors");
export const bridgeSetup = (browser: BridgeBrowser) => invoke("bridge_setup", { browser });
export const playTrack = (track: CommandMap["play_track"]["args"]["track"]) =>
  invoke("play_track", { track });
export const playAlbum = (albumId: string, source: CommandMap["play_album"]["args"]["source"]) =>
  invoke("play_album", { albumId, source });
export const queueReorder = (from: number, to: number) => invoke("queue_reorder", { from, to });
export const queueRemove = (index: number) => invoke("queue_remove", { index });
export const queueAdd = (track: Track, next: boolean) => invoke("queue_add", { track, next });
export const setSource = (source: CommandMap["set_source"]["args"]["source"]) =>
  invoke("set_source", { source });
export const like = (track: CommandMap["like"]["args"]["track"]) => invoke("like", { track });
export const likedTracks = () => invoke("liked_tracks");
export const historyList = (args: CommandMap["history_list"]["args"] = {}) => invoke("history_list", args);
export const historyClear = (before: number | null = null) => invoke("history_clear", { before });
export const historyStats = (range: CommandMap["history_stats"]["args"]["range"]) =>
  invoke("history_stats", { range });
export const lyricsOffsetGet = (trackKey: string) => invoke("lyrics_offset_get", { trackKey });
export const lyricsOffsetSet = (trackKey: string, ms: number) =>
  invoke("lyrics_offset_set", { trackKey, ms });
export const sleepTimer = (minutes: number | null) => invoke("sleep_timer", { minutes });
export const listPlaylists = () => invoke("playlists_list");
export const savePlaylist = (playlist: CommandMap["playlist_save"]["args"]["playlist"]) =>
  invoke("playlist_save", { playlist });
export const deletePlaylist = (id: string) => invoke("playlist_delete", { id });
export const importPlaylist = (url: string) => invoke("playlist_import", { url });
export const syncWebPlaylists = () => invoke("playlists_web_sync");
export const smartLists = () => invoke("smart_lists");
export const saveSmartList = (list: CommandMap["smart_list_save"]["args"]["list"]) =>
  invoke("smart_list_save", { list });
export const deleteSmartList = (id: string) => invoke("smart_list_delete", { id });
export const smartListTracks = (id: string) => invoke("smart_list_tracks", { id });
export const importM3u = (path: string) => invoke("import_playlist", { path });
export const exportM3u = (playlistId: string, path: string) =>
  invoke("export_playlist", { playlistId, path, relative: true });
export const cutSticker = (imagePath: string) => invoke("cut_sticker", { imagePath });
export const searchLyrics = (query: string) => invoke("lyrics_search", { query });
export const applyLyrics = (lyrics: Lyrics) => invoke("lyrics_apply", { lyrics });
export const syncLyrics = (lyrics: Lyrics) => invoke("lyrics_sync", { lyrics });
export const lyricSyncReady = () => invoke("lyrics_sync_ready");
export const lyricStudioReady = () => invoke("lyrics_studio_ready");
export const lyricStudioInstall = () => invoke("lyrics_studio_install");
export const answerLyricListen = (accept: boolean) => invoke("lyrics_sync_listen", { accept });
export const listStickers = () => invoke("stickers_list");
export const addSticker = (spot?: StickerSpot) => invoke("sticker_add", spot ? { spot } : {});
export const updateSticker = (sticker: Sticker) => invoke("sticker_update", { sticker });
export const removeSticker = (id: string) => invoke("sticker_remove", { id });
export const clearStickers = () => invoke("stickers_clear");
export const stickerUrl = (id: string) => invoke("sticker_url", { id });
export const artistPage = (name: string) => invoke("artist_page", { name });
export const extensionState = () => invoke("extension_state");
export const openExtensionFolder = () => invoke("extension_open_folder");
export const checkUpdates = () => invoke("update_check");
export const installUpdate = () => invoke("update_install");
export const toggleCurtain = () => invoke("curtain_toggle");
export const localPickFolder = () => invoke("local_pick_folder");
export const localFolders = () => invoke("local_folders");
export const localRemoveFolder = (path: string | null) => invoke("local_remove_folder", { path });
export const remoteInfo = () => invoke("remote_info");
export const tvScan = () => invoke("tv_scan");
export const tvCast = (host: string) => invoke("tv_cast", { host });
export const tvStop = (host: string) => invoke("tv_stop", { host });
export const guestLinkStart = () => invoke("guest_link_start");
export const guestLinkStop = () => invoke("guest_link_stop");
export const guestLinkStatus = () => invoke("guest_link_status");
export const guestRequests = () => invoke("guest_requests");
export const guestResolve = (id: string, accept: boolean) => invoke("guest_resolve", { id, accept });
export const integrationsReady = () => invoke("integrations_ready");
export const integrationSave = (service: string, values: Record<string, string>) =>
  invoke("integration_save", { service, values });
export const integrationForget = (service: string) => invoke("integration_forget", { service });
export const lastfmLoginStart = () => invoke("lastfm_login_start");
export const lastfmLoginFinish = () => invoke("lastfm_login_finish");
export const openWeb = (url: string) => invoke("open_web", { url });
export const lyricsShare = (track: Track, lyrics: Lyrics) => invoke("lyrics_share", { track, lyrics });
export const wallpaperOtherClip = () => invoke("wallpaper_other_clip");
export const wallpaperCacheSize = () => invoke("wallpaper_cache_size");
export const wallpaperCacheClear = () => invoke("wallpaper_cache_clear");
export const storageUsage = () => invoke("storage_usage");
export const revealInFolder = (path: string) => invoke("reveal_in_folder", { path });
export const lyricsTranslateReady = () => invoke("lyrics_translate_ready");
