import type { Playlist } from "@shared/contract";
import {
  deletePlaylist,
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
