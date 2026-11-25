<script lang="ts">
  import type { LyricSyncStatus, Lyrics } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { applyLyrics, listen, lyricSyncReady, searchLyrics, syncLyrics } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";

  let query = $state("");
  let results = $state<Lyrics[]>([]);
  let loading = $state(false);
  let searched = $state(false);
  let field = $state<HTMLInputElement>();
  let ticket = 0;
  let asking = $state<Lyrics | null>(null);
  let status = $state<LyricSyncStatus | null>(null);
  let working = $state(false);

  onMount(() => {
    const track = nowPlaying.track;
    query = track ? `${track.artist} ${track.title}`.trim() : "";
    field?.focus();
    if (query) run();
    const stop = listen("lyric-sync", (value) => (status = value));
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });

  function statusText(value: LyricSyncStatus): string {
    if (value.stage === "download") return t("lyricSyncDownload", { percent: value.percent });
    if (value.stage === "listen" && value.percent > 0)
      return t("lyricSyncRecording", { percent: value.percent });
    if (value.stage === "listen") return t("lyricSyncListen");
    if (value.stage === "transcribe") return t("lyricSyncTranscribe");
    if (value.stage === "align") return t("lyricSyncAlign");
    if (value.stage === "done") return t("lyricSyncDone");
    return t("lyricSyncFailed", { message: value.message ?? "" });
  }

  async function requestSync(lyrics: Lyrics) {
    if (working) return;
    if (await lyricSyncReady().catch(() => false)) {
      startSync(lyrics);
      return;
    }
    asking = lyrics;
  }

  async function startSync(lyrics: Lyrics) {
    asking = null;
    working = true;
    status = { stage: "listen", percent: 0 };
    try {
      await syncLyrics(lyrics);
      closePanel();
    } catch (error) {
      const message =
        error && typeof error === "object" && "message" in error ? String(error.message) : String(error);
      status = { stage: "error", percent: 0, message };
    } finally {
      working = false;
    }
  }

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
  {#if asking}
    {@const pending = asking}
    <div class="ask">
      <p>{t("lyricSyncAsk")}</p>
      <div class="row">
        <button type="button" class="primary" onclick={() => startSync(pending)}>{t("lyricSyncYes")}</button>
        <button type="button" onclick={() => (asking = null)}>{t("lyricSyncNo")}</button>
      </div>
    </div>
  {:else if status && (working || status.stage === "error")}
    <div class="progress" class:failed={status.stage === "error"}>
      <span>{statusText(status)}</span>
      {#if status.stage === "download" || (status.stage === "listen" && status.percent > 0)}
        <span class="bar" style:--fill="{status.percent}%"></span>
      {/if}
    </div>
  {/if}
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
        {#if !lyrics.synced}
          <button type="button" class="sync" disabled={working} onclick={() => requestSync(lyrics)}>
            {t("lyricSyncAction")}
          </button>
        {/if}
      </li>
    {/each}
  </ul>
</div>

<style>
  .finder {
    display: grid;
    gap: 10px;
    width: min(560px, 92vw);
    max-height: 260px;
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

  li {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 6px;
  }

  li > button:first-child {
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

  li > button:first-child:hover {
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

  li > button:first-child:hover .use {
    opacity: 1;
  }

  .sync,
  .row button {
    padding: 6px 12px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font: inherit;
    font-size: 12px;
    font-weight: 700;
    white-space: nowrap;
    cursor: pointer;
  }

  .sync:hover,
  .row button:hover {
    background: rgba(255, 255, 255, 0.24);
  }

  .sync:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .row .primary {
    background: #fff;
    color: #111;
  }

  .ask {
    display: grid;
    gap: 8px;
    padding: 4px 6px;
    font-size: 13px;
  }

  .ask p {
    margin: 0;
    opacity: 0.85;
  }

  .row {
    display: flex;
    gap: 6px;
  }

  .progress {
    display: grid;
    gap: 6px;
    padding: 2px 8px;
    font-size: 13px;
  }

  .progress.failed {
    color: #ffb4b4;
  }

  .bar {
    height: 4px;
    border-radius: 999px;
    background: linear-gradient(to right, #fff var(--fill), rgba(255, 255, 255, 0.16) var(--fill));
  }
</style>
