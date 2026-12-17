<script lang="ts">
  import { openSongMenu } from "@/lib/stores/songMenu.svelte";
  import type { HistoryEntry, HistoryRange, HistoryStats, Track } from "@shared/contract";
  import { onDestroy, onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { historyClear, historyList, historyStats, playTrack } from "@/lib/ipc/client";
  import Cover from "@/lib/ui/Cover.svelte";
  import { HISTORY_PAGE_SIZE, mergeHistoryEntries, normalizeHistoryFilter } from "./historyPage";
  import { sourceName } from "./sources";

  type Bar = { label: string; detail: string; listens: number; minutes: number };

  const RANGES: { id: HistoryRange; label: () => string }[] = [
    { id: "week", label: () => t("historyWeek") },
    { id: "month", label: () => t("historyMonth") },
    { id: "all", label: () => t("historyAll") },
  ];

  let entries = $state<HistoryEntry[]>([]);
  let loaded = $state(false);
  let loading = $state(false);
  let hasMore = $state(false);
  let filter = $state("");
  let page = $state(0);
  let view = $state<"recent" | "stats">("recent");
  let range = $state<HistoryRange>("month");
  let stats = $state<HistoryStats | null>(null);
  let ticket = 0;
  let browseTicket = 0;
  let filterTimer: ReturnType<typeof setTimeout> | undefined;

  const groups = $derived(
    stats
      ? [
          {
            title: t("historyTopTracks"),
            bars: stats.topTracks.map((item): Bar => ({
              label: item.title,
              detail: item.artist,
              ...item,
            })),
          },
          {
            title: t("historyTopArtists"),
            bars: stats.topArtists.map((item): Bar => ({
              label: item.artist || item.title,
              detail: "",
              ...item,
            })),
          },
          {
            title: t("historyTopSources"),
            bars: stats.topSources.map((item): Bar => ({
              label: sourceName(item.source as Track["source"]) ?? item.source,
              detail: "",
              ...item,
            })),
          },
        ].filter((group) => group.bars.length > 0)
      : [],
  );

  onMount(() => {
    void loadPage(true);
  });

  onDestroy(() => {
    if (filterTimer !== undefined) clearTimeout(filterTimer);
  });

  $effect(() => {
    if (view !== "stats") return;
    const wanted = range;
    const mine = ++ticket;
    historyStats(wanted)
      .then((value) => {
        if (mine === ticket) stats = value;
      })
      .catch(() => {
        if (mine === ticket) stats = null;
      });
  });

  function ago(at: number): string {
    const minutes = Math.floor((Date.now() - at) / 60_000);
    if (minutes < 1) return t("justNow");
    if (minutes < 60) return t("minutesAgo", { n: minutes });
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return t("hoursAgo", { n: hours });
    return t("daysAgo", { n: Math.floor(hours / 24) });
  }

  async function loadPage(reset: boolean) {
    if (loading && !reset) return;
    const mine = ++browseTicket;
    const wantedPage = reset ? 0 : page + 1;
    loading = true;
    try {
      const rows = await historyList({
        limit: HISTORY_PAGE_SIZE,
        page: wantedPage,
        filter: normalizeHistoryFilter(filter),
      });
      if (mine !== browseTicket) return;
      entries = reset ? rows : mergeHistoryEntries(entries, rows);
      page = wantedPage;
      hasMore = rows.length === HISTORY_PAGE_SIZE;
    } catch {
      if (mine !== browseTicket) return;
      if (reset) entries = [];
      hasMore = false;
    } finally {
      if (mine === browseTicket) {
        loaded = true;
        loading = false;
      }
    }
  }

  function cancelFilterTimer() {
    if (filterTimer === undefined) return;
    clearTimeout(filterTimer);
    filterTimer = undefined;
  }

  function showTab(next: "recent" | "stats") {
    cancelFilterTimer();
    view = next;
  }

  function onFilter(event: Event) {
    filter = (event.currentTarget as HTMLInputElement).value;
    cancelFilterTimer();
    filterTimer = setTimeout(() => {
      filterTimer = undefined;
      void loadPage(true);
    }, 250);
  }

  async function clear() {
    cancelFilterTimer();
    await historyClear().catch(() => 0);
    entries = [];
    stats = null;
    hasMore = false;
    filter = "";
    page = 0;
    browseTicket += 1;
    loading = false;
    loaded = true;
  }

  function share(bar: Bar, bars: Bar[]): number {
    const top = Math.max(1, ...bars.map((item) => item.listens));
    return Math.max(4, (bar.listens / top) * 100);
  }
</script>

<div class="history" class:wide={view === "stats"} use:glass={{ radius: 24, variant: "panel" }}>
  <header>
    <div class="tabs" role="tablist">
      <button
        type="button"
        role="tab"
        aria-selected={view === "recent"}
        class:on={view === "recent"}
        onclick={() => showTab("recent")}
      >
        {t("historyRecent")}
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={view === "stats"}
        class:on={view === "stats"}
        onclick={() => showTab("stats")}
      >
        {t("historyStats")}
      </button>
    </div>
    {#if view === "recent"}
      <div class="tools">
        <input
          class="search"
          type="search"
          placeholder={t("historyFilter")}
          aria-label={t("historyFilter")}
          value={filter}
          oninput={onFilter}
        />
        {#if loaded}
          <button type="button" class="clear" onclick={clear}>{t("historyClear")}</button>
        {/if}
      </div>
    {:else if view === "stats"}
      <div class="ranges">
        {#each RANGES as item (item.id)}
          <button type="button" class:on={range === item.id} onclick={() => (range = item.id)}>
            {item.label()}
          </button>
        {/each}
      </div>
    {/if}
  </header>
  {#if view === "recent"}
    <div class="list">
      <ul>
        {#if loaded && entries.length === 0}
          <li class="empty">
            {normalizeHistoryFilter(filter) ? t("historyNoMatches") : t("historyEmpty")}
          </li>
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
      {#if hasMore}
        <div class="more">
          <button type="button" disabled={loading} onclick={() => loadPage(false)}>
            {loading ? t("historyLoading") : t("historyMore")}
          </button>
        </div>
      {/if}
    </div>
  {:else}
    <div class="stats">
      {#if stats && stats.listens > 0}
        <div class="totals">
          <div>
            <strong>{stats.listens}</strong>
            <span>{t("historyListens")}</span>
          </div>
          <div>
            <strong>{Math.round(stats.minutes)}</strong>
            <span>{t("historyMinutes")}</span>
          </div>
        </div>
        {#each groups as group (group.title)}
          <section>
            <h4>{group.title}</h4>
            <ol>
              {#each group.bars as bar, index (index)}
                <li style:--i={index}>
                  <span class="rank">{index + 1}</span>
                  <span class="name">
                    <span class="title">{bar.label}</span>
                    {#if bar.detail}
                      <span class="artist">{bar.detail}</span>
                    {/if}
                    <span class="bar" style:--fill="{share(bar, group.bars)}%"></span>
                  </span>
                  <span class="count">{bar.listens}</span>
                </li>
              {/each}
            </ol>
          </section>
        {/each}
      {:else if stats}
        <p class="empty">{t("historyNoStats")}</p>
      {/if}
    </div>
  {/if}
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
    transition: max-height 320ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .history.wide {
    max-height: min(420px, 70vh);
  }

  header {
    display: flex;
    gap: 8px;
    justify-content: space-between;
    align-items: center;
    padding: 0 4px;
    font-size: 12px;
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    margin-left: auto;
  }

  .search {
    width: 128px;
    min-width: 0;
    padding: 4px 10px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    font: inherit;
    font-size: 11px;
    outline: none;
  }

  .search::placeholder {
    color: #fff;
    opacity: 0.45;
  }

  .search:focus-visible {
    border-color: rgba(255, 255, 255, 0.4);
  }

  .tabs,
  .ranges {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
  }

  .tabs button,
  .ranges button {
    padding: 3px 10px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-weight: 700;
    opacity: 0.6;
    cursor: pointer;
    transition:
      background 180ms ease,
      opacity 180ms ease;
  }

  .ranges button {
    font-size: 11px;
    font-weight: 600;
  }

  .tabs button.on,
  .ranges button.on {
    background: rgba(255, 255, 255, 0.18);
    opacity: 1;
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

  .list {
    display: grid;
    grid-template-rows: 1fr auto;
    min-height: 0;
  }

  .more {
    padding-top: 4px;
    text-align: center;
  }

  .more button {
    padding: 3px 12px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }

  .more button:disabled {
    cursor: default;
    opacity: 0.55;
  }

  ul,
  .stats {
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.22) transparent;
  }

  .empty {
    margin: 0;
    padding: 8px;
    font-size: 13px;
    opacity: 0.6;
  }

  ul li button {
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

  ul li button:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .text,
  .meta,
  .name {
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

  .stats {
    display: grid;
    align-content: start;
    gap: 12px;
    padding: 2px 6px 6px;
  }

  .totals {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .totals div {
    display: grid;
    gap: 2px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.07);
  }

  .totals strong {
    font-size: 22px;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }

  .totals span {
    font-size: 11px;
    opacity: 0.6;
  }

  section {
    display: grid;
    gap: 6px;
  }

  h4 {
    margin: 0;
    padding: 0 2px;
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.55;
  }

  ol {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ol li {
    display: grid;
    grid-template-columns: 18px 1fr auto;
    gap: 8px;
    align-items: center;
    animation: bar-in 420ms cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: calc(min(var(--i, 0), 8) * 40ms);
  }

  .rank {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    opacity: 0.45;
  }

  .bar {
    width: var(--fill);
    height: 3px;
    margin-top: 4px;
    border-radius: 999px;
    background: linear-gradient(90deg, var(--accent, #ff7ab8), var(--accent-2, #7ad0ff));
    transform-origin: left;
    animation: grow 620ms cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: inherit;
  }

  .count {
    font-size: 12px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    opacity: 0.8;
  }

  @keyframes bar-in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }

  @keyframes grow {
    from {
      transform: scaleX(0);
    }
  }
</style>
