<script lang="ts">
  import type { ArtistPage } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { artistPage, playAlbum, playTrack } from "@/lib/ipc/client";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel, ui } from "@/lib/stores/ui.svelte";
  import Cover from "@/lib/ui/Cover.svelte";

  let detail = $state<ArtistPage | null>(null);
  let loaded = $state(false);

  const source = $derived(settingsState.current?.source ?? "auto");

  onMount(async () => {
    if (!ui.artist) {
      loaded = true;
      return;
    }
    detail = await artistPage(ui.artist).catch(() => null);
    loaded = true;
  });

  function play(id: string): void {
    playAlbum(id, source);
    closePanel();
  }
</script>

<div class="artist" use:glass={{ radius: 24, variant: "panel" }}>
  <header>
    {#if detail?.imageUrl}
      <Cover url={detail.imageUrl} title={detail.name} radius={999} size={54} />
    {:else}
      <Cover url={null} title={ui.artist} radius={999} size={54} />
    {/if}
    <span class="name">{detail?.name ?? ui.artist}</span>
    <button type="button" class="close" aria-label="Close" onclick={closePanel}>×</button>
  </header>
  <div class="scroll">
    {#if loaded && !detail}
      <p class="empty">{t("artistEmpty")}</p>
    {:else if detail}
      {#if detail.bio}
        <section class="bio">
          <h4>{t("artistBio")}</h4>
          <p>{detail.bio}</p>
        </section>
      {/if}
      {#if detail.topSongs.length > 0}
        <h4>{t("artistTopSongs")}</h4>
        <ul>
          {#each detail.topSongs as track (track.id)}
            <li>
              <button type="button" onclick={() => playTrack(track).then(closePanel)}>
                <Cover url={track.artworkUrl} title={track.title} size={32} radius={6} />
                <span class="text">
                  <span class="title">{track.title}</span>
                  <span class="meta">{track.album}</span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if detail.albums.length > 0}
        <h4>{t("artistAlbums")}</h4>
        <div class="albums">
          {#each detail.albums as album (album.id)}
            <button type="button" class="album" onclick={() => play(album.id)}>
              <Cover url={album.artworkUrl || null} title={album.title} radius={10} size={86} />
              <span class="title">{album.title}</span>
            </button>
          {/each}
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .artist {
    display: grid;
    grid-template-rows: auto 1fr;
    gap: 6px;
    width: min(560px, 92vw);
    max-height: 340px;
    padding: 12px 12px 10px;
    color: #fff;
  }

  header {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 12px;
    align-items: center;
    padding: 2px 8px;
  }

  .name {
    overflow: hidden;
    font-size: 16px;
    font-weight: 750;
    letter-spacing: -0.02em;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .close {
    width: 26px;
    height: 26px;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
  }

  .scroll {
    min-height: 0;
    overflow-y: auto;
    padding: 0 8px 6px;
  }

  h4 {
    margin: 12px 0 6px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .bio p {
    margin: 0;
    font-size: 12px;
    line-height: 1.55;
    color: rgba(255, 255, 255, 0.7);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li button {
    display: grid;
    grid-template-columns: 32px 1fr;
    gap: 10px;
    align-items: center;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-radius: 12px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  li button:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .title {
    overflow: hidden;
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .meta {
    font-size: 11px;
    opacity: 0.6;
  }

  .albums {
    display: grid;
    grid-auto-columns: 86px;
    grid-auto-flow: column;
    gap: 12px;
    overflow-x: auto;
    padding-bottom: 4px;
    scrollbar-width: none;
  }

  .album {
    display: grid;
    gap: 4px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .empty {
    padding: 8px;
    font-size: 13px;
    opacity: 0.6;
  }
</style>
