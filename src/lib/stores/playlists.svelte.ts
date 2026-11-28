import type { Playlist } from "@shared/contract";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  deletePlaylist,
  exportM3u,
  importM3u,
  importPlaylist,
  listPlaylists,
  savePlaylist,
  syncWebPlaylists,
} from "@/lib/ipc/client";

export const playlistsState = $state<{ items: Playlist[] }>({ items: [] });

export async function loadPlaylists(): Promise<void> {
  playlistsState.items = await listPlaylists();
}

export async function createPlaylist(name: string): Promise<void> {
  const playlist: Playlist = { id: crypto.randomUUID(), name, tracks: [], coverUrl: null };
  playlistsState.items = await savePlaylist(playlist);
}

export async function updatePlaylist(playlist: Playlist): Promise<void> {
  playlistsState.items = await savePlaylist(playlist);
}

export async function removePlaylist(id: string): Promise<void> {
  playlistsState.items = await deletePlaylist(id);
}

export async function importPlaylistFromUrl(url: string): Promise<void> {
  playlistsState.items = await importPlaylist(url);
}

export async function pullWebPlaylists(): Promise<void> {
  playlistsState.items = await syncWebPlaylists();
}

const M3U = [{ name: "M3U", extensions: ["m3u", "m3u8"] }];

export async function importPlaylistFile(): Promise<boolean> {
  const path = await open({ multiple: false, directory: false, filters: M3U });
  if (typeof path !== "string") return false;
  playlistsState.items = await importM3u(path);
  return true;
}

export async function exportPlaylistFile(playlist: Playlist): Promise<number | null> {
  const path = await save({ defaultPath: `${playlist.name}.m3u8`, filters: M3U });
  if (!path) return null;
  return exportM3u(playlist.id, path);
}
