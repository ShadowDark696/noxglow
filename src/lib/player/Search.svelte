<script lang="ts">
  import { holdMenu, openSongMenu } from "@/lib/stores/songMenu.svelte";
  import { closePanel, openArtist } from "@/lib/stores/ui.svelte";
  import type { SearchResult } from "@shared/contract";
  import { popIn, popOut } from "@/lib/ui/motion";
  import { glass } from "@/lib/glass/glassAction";
  import { playAlbum, playTrack, search } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import ScrollRow from "@/lib/ui/ScrollRow.svelte";
  import { albumSubtitle } from "./coverFlowLayout";
  import { sourceName } from "./sources";

  interface Props {
    shouldFocus?: boolean;
  }

  let { shouldFocus = false }: Props = $props();

  let query = $state("");
  let result = $state<SearchResult | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let loading = $state(false);
  let ticket = 0;
  let filter = $state<"all" | "songs" | "artists" | "albums">("all");
  const filters = ["all", "songs", "artists", "albums"] as const;
  const filterNames = $derived({
    all: t("filterAll"),
    songs: t("songs"),
    artists: t("artists"),
    albums: t("albums"),
  });
  const topMix = $derived(
    result
      ? [
          ...result.artists.slice(0, 1).map((artist) => ({ kind: "artist" as const, artist })),
          ...result.albums.slice(0, 2).map((album) => ({ kind: "album" as const, album })),
          ...result.top.slice(0, 7).map((track) => ({ kind: "song" as const, track })),
        ]
      : [],
  );

  const source = $derived(settingsState.current?.source ?? "auto");
  const shownSource = $derived(source === "auto" ? (nowPlaying.track?.source ?? "ytmusic") : source);
  const sourceLabel = $derived(sourceName(shownSource));
  const placeholder = $derived(sourceLabel ? t("searchIn", { name: sourceLabel }) : t("search"));

  function onInput(): void {
    clearTimeout(timer);
    const current = ++ticket;
    if (query.trim().length < 2) {
      result = null;
      loading = false;
      return;
    }
    loading = true;
    timer = setTimeout(async () => {
      try {
        const found = await search(query.trim(), source);
        if (current === ticket) result = found;
      } finally {
        if (current === ticket) loading = false;
      }
    }, 220);
  }

  function focusOnMount(element: HTMLInputElement): void {
    if (shouldFocus) element.focus();
  }

  function pick(play: () => unknown): void {
    play();
    clearTimeout(timer);
    ticket += 1;
    query = "";
    result = null;
    loading = false;
    closePanel();
  }
</script>

<div class="search">
  <label class="field" use:glass={{ radius: 999, variant: "menu" }}>
    <Icon name="search" size={scaled(15)} />
    <input bind:value={query} oninput={onInput} {placeholder} use:focusOnMount />
    {#if loading}
      <span class="spinner nx-alive" aria-label={t("search")}></span>
    {/if}
  </label>
  {#if loading && !result}
    <div
      class="results"
      use:glass={{ radius: scaled(26), variant: "menu" }}
      in:popIn={{ origin: "bottom center" }}
      out:popOut
    >
      {#each [0, 1] as row (row)}
        <span class="skeleton-title nx-alive"></span>
        <div class="row">
          {#each [0, 1, 2, 3, 4] as cell (cell)}
            <div class="card">
              <span class="skeleton-art nx-alive" class:round={row === 1}></span>
              <span class="skeleton-line nx-alive"></span>
              <span class="skeleton-line short nx-alive"></span>
            </div>
          {/each}
        </div>
      {/each}
    </div>
  {:else if result}
    <div
      class="results"
      use:glass={{ radius: scaled(26), variant: "menu" }}
      in:popIn={{ origin: "bottom center" }}
      out:popOut
    >
      <div class="chips">
        {#each filters as option (option)}
          <button type="button" class="chip" class:on={filter === option} onclick={() => (filter = option)}>
            {filterNames[option]}
          </button>
        {/each}
      </div>
      {#if filter === "all" && topMix.length > 0}
        <h4>{t("topResults")}</h4>
        <ScrollRow>
          {#each topMix as entry, index (index)}
            {#if entry.kind === "artist"}
              <button
                class="card artist nx-item"
                style:--k={index}
                title={entry.artist.name}
                onclick={() => openArtist(entry.artist.name)}
              >
                <Cover url={entry.artist.imageUrl || null} title={entry.artist.name} radius={999} />
                <b>{entry.artist.name}</b>
                <i>{t("artistLabel")}</i>
              </button>
            {:else if entry.kind === "album"}
              <button
                class="card nx-item"
                style:--k={index}
                onclick={() => pick(() => playAlbum(entry.album.id, source))}
              >
                <Cover url={entry.album.artworkUrl || null} title={entry.album.title} radius={scaled(12)} />
                <b>{entry.album.title}</b>
                <i>{albumSubtitle(entry.album.year, entry.album.kind)}</i>
              </button>
            {:else}
              <button
                class="card nx-item"
                style:--k={index}
                onclick={() => pick(() => playTrack(entry.track))}
                oncontextmenu={(event) => openSongMenu(event, entry.track)}
                use:holdMenu={entry.track}
              >
                <span class="art">
                  <Cover url={entry.track.artworkUrl} title={entry.track.title} radius={scaled(12)} />
                  <span class="play"><Icon name="play" size={scaled(16)} filled /></span>
                </span>
                <b>{entry.track.title}</b>
                <i>{t("songLabel")} · {entry.track.artist}</i>
              </button>
            {/if}
          {/each}
        </ScrollRow>
      {/if}
      {#if (filter === "all" || filter === "artists") && result.artists.length > 0}
        <h4>{t("artists")}</h4>
        <ScrollRow>
          {#each result.artists.slice(0, filter === "artists" ? 12 : 8) as artist, index (artist.id)}
            <button
              class="card artist nx-item"
              style:--k={index + 2}
              title={artist.name}
              onclick={() => openArtist(artist.name)}
            >
              <Cover url={artist.imageUrl || null} title={artist.name} radius={999} />
              <b>{artist.name}</b>
            </button>
          {/each}
        </ScrollRow>
      {/if}
      {#if (filter === "all" || filter === "songs") && result.top.length > 0}
        <h4>{t("songs")}</h4>
        <div class="songs">
          {#each result.top.slice(0, filter === "songs" ? 25 : 6) as track (track.id)}
            <button
              class="song nx-item"
              onclick={() => pick(() => playTrack(track))}
              oncontextmenu={(event) => openSongMenu(event, track)}
              use:holdMenu={track}
            >
              <Cover url={track.artworkUrl} title={track.title} radius={scaled(8)} />
              <span><b>{track.title}</b><small>{track.artist}</small></span>
              <small>
                {track.durationMs > 0
                  ? `${Math.floor(track.durationMs / 60000)}:${String(Math.floor(track.durationMs / 1000) % 60).padStart(2, "0")}`
                  : ""}
              </small>
            </button>
          {/each}
        </div>
      {/if}
      {#if (filter === "all" || filter === "albums") && result.albums.length > 0}
        <h4>{t("albums")}</h4>
        <ScrollRow>
          {#each result.albums.slice(0, 12) as album, index (album.id)}
            <button
              class="card nx-item"
              style:--k={index + 4}
              onclick={() => pick(() => playAlbum(album.id, source))}
            >
              <Cover url={album.artworkUrl || null} title={album.title} radius={scaled(12)} />
              <b>{album.title}</b>
              <i>{albumSubtitle(album.year, album.kind)}</i>
            </button>
          {/each}
        </ScrollRow>
      {/if}
    </div>
  {/if}
</div>

<style>
  .chips {
    display: flex;
    gap: calc(6 * var(--u, 1px));
  }

  .chip {
    padding: calc(5 * var(--u, 1px)) calc(12 * var(--u, 1px));
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    color: rgba(255, 255, 255, 0.8);
    font: inherit;
    font-size: calc(12 * var(--u, 1px));
    font-weight: 700;
    cursor: pointer;
  }

  .chip.on {
    background: #fff;
    color: #111;
  }

  .songs {
    display: grid;
    gap: calc(2 * var(--u, 1px));
  }

  .song {
    display: grid;
    grid-template-columns: calc(40 * var(--u, 1px)) 1fr auto;
    align-items: center;
    gap: calc(10 * var(--u, 1px));
    padding: calc(5 * var(--u, 1px));
    border: 0;
    border-radius: calc(10 * var(--u, 1px));
    background: transparent;
    color: #fff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .song:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .song span {
    display: grid;
    min-width: 0;
  }

  .song small {
    color: rgba(255, 255, 255, 0.5);
    font-size: calc(11.5 * var(--u, 1px));
  }

  .search {
    position: relative;
  }

  .field {
    display: flex;
    align-items: center;
    gap: calc(9 * var(--u, 1px));
    height: calc(34 * var(--u, 1px));
    padding: 0 calc(14 * var(--u, 1px));
    color: rgba(255, 255, 255, 0.85);
  }

  input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: #fff;
    font: inherit;
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 500;
  }

  .spinner {
    width: calc(14 * var(--u, 1px));
    height: calc(14 * var(--u, 1px));
    border: calc(2 * var(--u, 1px)) solid rgba(255, 255, 255, 0.25);
    border-top-color: #fff;
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  input::placeholder {
    color: rgba(255, 255, 255, 0.6);
  }

  .results {
    position: absolute;
    right: 0;
    bottom: calc(100% + 12 * var(--u, 1px));
    left: 0;
    z-index: 30;
    display: grid;
    gap: calc(8 * var(--u, 1px));
    max-height: calc(420 * var(--u, 1px));
    padding: calc(16 * var(--u, 1px)) calc(18 * var(--u, 1px)) calc(18 * var(--u, 1px));
    overflow-y: auto;
    scrollbar-width: none;
  }

  h4 {
    font-size: calc(15 * var(--u, 1px));
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  .row {
    display: grid;
    grid-auto-columns: calc(118 * var(--u, 1px));
    grid-auto-flow: column;
    gap: calc(14 * var(--u, 1px));
    overflow-x: auto;
    scrollbar-width: none;
  }

  .card {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    gap: calc(3 * var(--u, 1px));
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: transform 420ms var(--spring);
  }

  .card:hover {
    transform: translateY(calc(-3 * var(--u, 1px)));
  }

  .card :global(.cover) {
    transition:
      transform 520ms var(--spring),
      box-shadow 320ms var(--ease-out);
  }

  .card:hover :global(.cover) {
    transform: scale(1.04) rotate(-1deg);
    box-shadow: 0 calc(10 * var(--u, 1px)) calc(22 * var(--u, 1px)) rgba(0, 0, 0, 0.5);
  }

  .art {
    position: relative;
    margin-bottom: calc(4 * var(--u, 1px));
  }

  .play {
    position: absolute;
    right: calc(8 * var(--u, 1px));
    bottom: calc(8 * var(--u, 1px));
    display: grid;
    place-items: center;
    width: calc(32 * var(--u, 1px));
    height: calc(32 * var(--u, 1px));
    border-radius: 50%;
    background: var(--tint);
    color: #111116;
    box-shadow: 0 0 16px var(--tint-glow);
    opacity: 0;
    transform: translateY(calc(8 * var(--u, 1px))) scale(0.6);
    transition:
      opacity 220ms var(--ease-out),
      transform 420ms var(--spring);
  }

  .card:hover .play {
    opacity: 1;
    transform: none;
  }

  .skeleton-title,
  .skeleton-art,
  .skeleton-line {
    display: block;
    border-radius: calc(8 * var(--u, 1px));
    background: linear-gradient(
      90deg,
      rgba(255, 255, 255, 0.06) 0%,
      rgba(255, 255, 255, 0.16) 50%,
      rgba(255, 255, 255, 0.06) 100%
    );
    background-size: 200% 100%;
    animation: shimmer 1.2s linear infinite;
  }

  .skeleton-title {
    width: calc(110 * var(--u, 1px));
    height: calc(15 * var(--u, 1px));
  }

  .skeleton-art {
    aspect-ratio: 1;
    margin-bottom: calc(6 * var(--u, 1px));
    border-radius: calc(12 * var(--u, 1px));
  }

  .skeleton-art.round {
    border-radius: 50%;
  }

  .skeleton-line {
    height: calc(10 * var(--u, 1px));
    margin-top: calc(4 * var(--u, 1px));
  }

  .skeleton-line.short {
    width: 60%;
  }

  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }

  .artist {
    justify-items: center;
    text-align: center;
  }

  .artist b,
  .artist i {
    justify-self: stretch;
  }

  b,
  i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  b {
    font-size: calc(12.5 * var(--u, 1px));
    font-weight: 650;
  }

  i {
    font-size: calc(11.5 * var(--u, 1px));
    font-style: normal;
    color: rgba(255, 255, 255, 0.62);
  }
</style>
