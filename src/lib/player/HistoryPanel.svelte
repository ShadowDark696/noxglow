<script lang="ts">
  import { openSongMenu } from "@/lib/stores/songMenu.svelte";
  import type { HistoryEntry } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { historyClear, historyList, playTrack } from "@/lib/ipc/client";
  import Cover from "@/lib/ui/Cover.svelte";
  import { sourceName } from "./sources";

  let entries = $state<HistoryEntry[]>([]);
  let loaded = $state(false);

  onMount(async () => {
    entries = await historyList(150).catch(() => []);
    loaded = true;
  });

  function ago(at: number): string {
    const minutes = Math.floor((Date.now() - at) / 60_000);
    if (minutes < 1) return t("justNow");
    if (minutes < 60) return t("minutesAgo", { n: minutes });
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return t("hoursAgo", { n: hours });
    return t("daysAgo", { n: Math.floor(hours / 24) });
  }

  async function clear() {
    await historyClear();
    entries = [];
  }
</script>

<div class="history" use:glass={{ radius: 24, variant: "panel" }}>
  <header>
    <span>{t("history")}</span>
    {#if entries.length > 0}
      <button type="button" class="clear" onclick={clear}>{t("historyClear")}</button>
    {/if}
  </header>
  <ul>
    {#if loaded && entries.length === 0}
      <li class="empty">{t("historyEmpty")}</li>
    {/if}
    {#each entries as entry, index (index)}
      <li>
        <button
          type="button"
          onclick={() => playTrack(entry.track)}
          oncontextmenu={(event) => openSongMenu(event, entry.track)}
        >
          <Cover url={entry.track.artworkUrl} title={entry.track.title} size={36} radius={7} />
          <span class="text">
            <span class="title">{entry.track.title}</span>
            <span class="artist">{entry.track.artist}</span>
          </span>
          <span class="meta">
            <span>{ago(entry.playedAt)}</span>
            <span class="source">{sourceName(entry.track.source) ?? ""}</span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .history {
    display: grid;
    grid-template-rows: auto 1fr;
    gap: 6px;
    width: min(520px, 92vw);
    max-height: 200px;
    padding: 12px 10px 10px;
    color: #fff;
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 8px;
    font-size: 13px;
    font-weight: 700;
  }

  .clear {
    padding: 3px 10px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }

  ul {
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .empty {
    padding: 8px;
    font-size: 13px;
    opacity: 0.6;
  }

  li button {
    display: grid;
    grid-template-columns: 36px 1fr auto;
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

  .text,
  .meta {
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

  .artist,
  .meta {
    font-size: 11px;
    opacity: 0.6;
  }

  .meta {
    justify-items: end;
  }

  .source {
    opacity: 0.8;
  }
</style>
