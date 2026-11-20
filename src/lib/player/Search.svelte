<script lang="ts">
  import type { SearchResult } from "@shared/contract";
  import { glass } from "@/lib/glass/glassAction";
  import { playAlbum, playTrack, search } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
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
  <label class="field" use:glass={{ radius: 999, variant: "menu" }}>
    <Icon name="search" size={scaled(18)} />
    <input bind:value={query} oninput={onInput} placeholder={t("search")} />
  </label>
  {#if result}
    <div class="results" use:glass={{ radius: 22, variant: "menu" }}>
      {#if result.top.length > 0}
        <h4>{t("topResults")}</h4>
        <div class="row">
          {#each result.top.slice(0, 6) as track (track.id)}
            <button class="card" onclick={() => playTrack(track)}>
              <Cover url={track.artworkUrl} title={track.title} radius={scaled(10)} />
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
              <Cover url={album.artworkUrl || null} title={album.title} radius={scaled(10)} />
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
    position: relative;
  }

  .field {
    display: flex;
    align-items: center;
    gap: calc(9 * var(--u, 1px));
    height: calc(46 * var(--u, 1px));
    padding: 0 calc(18 * var(--u, 1px));
    transition: box-shadow var(--duration-base) var(--ease-out);
    color: var(--np-light);
  }

  .field:focus-within {
    box-shadow:
      var(--nx-ring),
      0 0 20px rgba(255, 255, 255, 0.18);
  }

  input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: calc(15 * var(--u, 1px));
  }

  input::placeholder {
    color: var(--nx-lavender);
    opacity: 0.85;
  }

  .results {
    position: absolute;
    right: 0;
    bottom: calc(100% + 8 * var(--u, 1px));
    left: 0;
    display: grid;
    gap: calc(6 * var(--u, 1px));
    max-height: calc(360 * var(--u, 1px));
    padding: calc(14 * var(--u, 1px));
    overflow-y: auto;
    z-index: 30;
  }

  h4 {
    margin: calc(4 * var(--u, 1px)) 0 0;
    font-size: calc(11 * var(--u, 1px));
    letter-spacing: 0.1em;
    text-transform: uppercase;
    opacity: 0.7;
  }

  .row {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(80 * var(--u, 1px)), 1fr));
    gap: calc(10 * var(--u, 1px));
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
    font-size: calc(11 * var(--u, 1px));
  }

  i {
    font-style: normal;
    opacity: 0.6;
  }
</style>
