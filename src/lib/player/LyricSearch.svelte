<script lang="ts">
  import type { Lyrics } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { applyLyrics, searchLyrics } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";

  let query = $state("");
  let results = $state<Lyrics[]>([]);
  let loading = $state(false);
  let searched = $state(false);
  let field = $state<HTMLInputElement>();
  let ticket = 0;

  onMount(() => {
    const track = nowPlaying.track;
    query = track ? `${track.artist} ${track.title}`.trim() : "";
    field?.focus();
    if (query) run();
  });

  async function run() {
    const current = ++ticket;
    loading = true;
    const found = await searchLyrics(query).catch(() => []);
    if (current !== ticket) return;
    results = found;
    loading = false;
    searched = true;
  }

  function preview(lyrics: Lyrics): string {
    return lyrics.lines
      .map((line) => line.text.trim())
      .filter(Boolean)
      .slice(0, 3)
      .join(" / ");
  }

  async function use(lyrics: Lyrics) {
    await applyLyrics(lyrics);
    closePanel();
  }
</script>

<div class="finder" use:glass={{ radius: 24, variant: "panel" }}>
  <form
    onsubmit={(event) => {
      event.preventDefault();
      run();
    }}
  >
    <input bind:this={field} bind:value={query} placeholder={t("lyricSearchHint")} spellcheck="false" />
  </form>
  <ul>
    {#if loading}
      <li class="state">…</li>
    {:else if searched && results.length === 0}
      <li class="state">{t("lyricSearchEmpty")}</li>
    {/if}
    {#each results as lyrics, index (index)}
      <li>
        <button type="button" onclick={() => use(lyrics)}>
          <span class="meta">
            <span class="badge" class:synced={lyrics.synced}>
              {lyrics.synced ? t("lyricSynced") : t("lyricPlain")}
            </span>
            <span class="source">{lyrics.source}</span>
            <span class="count">{lyrics.lines.length}</span>
          </span>
          <span class="preview">{preview(lyrics)}</span>
          <span class="use">{t("lyricUse")}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .finder {
    display: grid;
    gap: 10px;
    width: min(560px, 92vw);
    max-height: 190px;
    padding: 14px;
    color: #fff;
  }

  input {
    width: 100%;
    padding: 9px 14px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    font-size: 14px;
    outline: none;
  }

  input:focus {
    background: rgba(255, 255, 255, 0.18);
  }

  ul {
    display: grid;
    gap: 4px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .state {
    padding: 6px 10px;
    font-size: 13px;
    opacity: 0.6;
  }

  li button {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 10px;
    align-items: center;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-radius: 14px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  li button:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .meta {
    display: grid;
    gap: 2px;
    justify-items: start;
    font-size: 11px;
  }

  .badge {
    padding: 1px 7px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    font-weight: 700;
  }

  .badge.synced {
    background: #fff;
    color: #111;
  }

  .source,
  .count {
    opacity: 0.6;
  }

  .preview {
    overflow: hidden;
    font-size: 13px;
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.85;
  }

  .use {
    font-size: 12px;
    font-weight: 700;
    opacity: 0;
    transition: opacity 160ms ease;
  }

  li button:hover .use {
    opacity: 1;
  }
</style>
