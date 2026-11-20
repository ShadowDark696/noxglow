<script lang="ts">
  import type { Track } from "@shared/contract";
  import { onMount } from "svelte";
  import { likedTracks, playTrack } from "@/lib/ipc/client";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import {
    createPlaylist,
    importPlaylistFromUrl,
    loadPlaylists,
    playlistsState,
    removePlaylist,
    updatePlaylist,
  } from "@/lib/stores/playlists.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  let name = $state("");
  let url = $state("");

  async function submitName(): Promise<void> {
    if (!name.trim()) return;
    await createPlaylist(name.trim());
    name = "";
  }

  async function submitUrl(): Promise<void> {
    if (!url.trim()) return;
    await importPlaylistFromUrl(url.trim());
    url = "";
  }

  async function addCurrent(id: string): Promise<void> {
    const track = nowPlaying.track;
    const playlist = playlistsState.items.find((entry) => entry.id === id);
    if (!track || !playlist) return;
    await updatePlaylist({ ...playlist, tracks: [...playlist.tracks, track] });
  }

  let favorites = $state<Track[]>([]);

  $effect(() => {
    void nowPlaying.liked;
    void nowPlaying.track?.id;
    likedTracks()
      .then((tracks) => (favorites = tracks))
      .catch(() => {});
  });

  onMount(loadPlaylists);
</script>

<div class="panel" use:glass={{ radius: 24, variant: "menu" }}>
  <form onsubmit={(event) => (event.preventDefault(), submitName())}>
    <input bind:value={name} placeholder={t("newPlaylist")} />
    <button type="submit" aria-label={t("save")}><Icon name="plus" size={18} /></button>
  </form>
  <form onsubmit={(event) => (event.preventDefault(), submitUrl())}>
    <input bind:value={url} placeholder={t("importPlaylist")} />
    <button type="submit">{t("import")}</button>
  </form>
  {#if favorites.length > 0}
    <h3><Icon name="heart" size={14} /> {t("favorites")} <i>{favorites.length}</i></h3>
    <ul class="favorites">
      {#each favorites as track (track.id)}
        <li>
          <button
            class="song"
            class:active={track.id === nowPlaying.track?.id}
            onclick={() => playTrack(track)}
          >
            <strong>{track.title}</strong>
            <small>{track.artist}</small>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if playlistsState.items.length === 0}
    <p>{t("empty")}</p>
  {/if}
  <ul>
    {#each playlistsState.items as playlist (playlist.id)}
      <li>
        <span>{playlist.name} <i>{playlist.tracks.length}</i></span>
        <button onclick={() => addCurrent(playlist.id)} aria-label={t("addToPlaylist")}>
          <Icon name="plus" size={16} />
        </button>
        <button onclick={() => removePlaylist(playlist.id)} aria-label={t("delete")}>
          <Icon name="close" size={16} />
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .panel {
    display: grid;
    gap: var(--space-3);
    width: 360px;
    padding: var(--space-4);
  }

  form {
    display: flex;
    gap: var(--space-2);
  }

  input {
    flex: 1;
    min-width: 0;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    outline: none;
  }

  button {
    display: grid;
    place-items: center;
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  ul {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  li span {
    flex: 1;
  }

  i {
    font-size: 12px;
    font-style: normal;
    opacity: 0.6;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: 13px;
    font-weight: 600;
  }

  .favorites {
    max-height: 220px;
    overflow-y: auto;
  }

  .song {
    display: grid;
    flex: 1;
    justify-items: start;
    gap: 2px;
    min-width: 0;
    background: transparent;
    text-align: left;
  }

  .song.active strong {
    color: var(--np-accent, inherit);
  }

  .song strong,
  .song small {
    overflow: hidden;
    max-width: 100%;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .song small {
    opacity: 0.6;
  }

  p {
    margin: 0;
    opacity: 0.6;
  }
</style>
