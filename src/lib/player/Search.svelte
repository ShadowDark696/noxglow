<script lang="ts">
  import type { SearchResult } from "@shared/contract";
  import { glass } from "@/lib/glass/glassAction";
  import { playAlbum, playTrack, search } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  let query = $state("");
  let result = $state<SearchResult | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const source = $derived(settingsState.current?.source ?? "auto");

  function onInput(): void {
    clearTimeout(timer);
    if (query.trim().length < 2) {
      result = null;
      return;
    }
    timer = setTimeout(async () => {
      result = await search(query.trim(), source);
    }, 260);
  }
</script>

<div class="search">
  <label class="field" use:glass={{ radius: 999, variant: "pill" }}>
    <Icon name="search" size={18} />
    <input bind:value={query} oninput={onInput} placeholder={t("search")} />
  </label>
  {#if result}
    <div class="results" use:glass={{ radius: 24, variant: "menu" }}>
      {#if result.top.length > 0}
        <h4>{t("topResults")}</h4>
        <div class="row">
          {#each result.top.slice(0, 6) as track (track.id)}
            <button class="card" onclick={() => playTrack(track)}>
              <Cover url={track.artworkUrl} title={track.title} radius={14} />
              <b>{track.title}</b>
              <i>{track.artist}</i>
            </button>
          {/each}
        </div>
      {/if}
      {#if result.artists.length > 0}
        <h4>{t("artists")}</h4>
        <div class="row">
          {#each result.artists.slice(0, 6) as artist (artist.id)}
            <div class="card">
              <Cover url={artist.imageUrl || null} title={artist.name} radius={999} />
              <b>{artist.name}</b>
            </div>
          {/each}
        </div>
      {/if}
      {#if result.albums.length > 0}
        <h4>{t("albums")}</h4>
        <div class="row">
          {#each result.albums.slice(0, 6) as album (album.id)}
            <button class="card" onclick={() => playAlbum(album.id, source)}>
              <Cover url={album.artworkUrl || null} title={album.title} radius={14} />
              <b>{album.title}</b>
              <i>{album.year ?? ""}</i>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .search {
    display: grid;
    gap: var(--space-3);
    width: min(640px, 90vw);
  }

  .field {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-5);
  }

  input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: inherit;
    font: inherit;
  }

  input::placeholder {
    color: rgba(255, 255, 255, 0.55);
  }

  .results {
    display: grid;
    gap: var(--space-2);
    max-height: 420px;
    padding: var(--space-4);
    overflow-y: auto;
  }

  h4 {
    margin: var(--space-2) 0 0;
    font-size: 12px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    opacity: 0.7;
  }

  .row {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: var(--space-3);
  }

  .card {
    display: grid;
    gap: 2px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  b,
  i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 12px;
  }

  i {
    font-style: normal;
    opacity: 0.6;
  }
</style>
