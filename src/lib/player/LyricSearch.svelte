<script lang="ts">
  import { originOf, providerName } from "@/lib/lyrics/providers";
  import type { LyricSyncStatus, Lyrics } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import {
    applyLyrics,
    listen,
    lyricStudioInstall,
    lyricStudioReady,
    lyricSyncReady,
    answerLyricListen,
    lyricsShare,
    searchLyrics,
    syncLyrics,
  } from "@/lib/ipc/client";
  import { autoSync } from "@/lib/stores/autoSync.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import OffsetNudge from "./OffsetNudge.svelte";

  let query = $state("");
  let results = $state<Lyrics[]>([]);
  let loading = $state(false);
  let searched = $state(false);
  let field = $state<HTMLInputElement>();
  let ticket = 0;
  let asking = $state<Lyrics | null>(null);
  let status = $state<LyricSyncStatus | null>(null);
  let working = $state(false);
  let sharing = $state<"idle" | "busy" | "sent" | "failed">("idle");
  let shareNote = $state("");
  let studioReady = $state(true);

  const origin = $derived(lyricsState.current?.source ? originOf(lyricsState.current.source) : null);
  const shareable = $derived(
    Boolean(nowPlaying.track && lyricsState.current?.synced && lyricsState.current.source.includes(" + ")),
  );

  async function share() {
    const track = nowPlaying.track;
    const lyrics = lyricsState.current;
    if (!track || !lyrics || sharing === "busy") return;
    sharing = "busy";
    try {
      await lyricsShare($state.snapshot(track), $state.snapshot(lyrics));
      sharing = "sent";
      shareNote = t("lyricShareSent");
    } catch (error) {
      sharing = "failed";
      const message =
        error && typeof error === "object" && "message" in error ? String(error.message) : String(error);
      shareNote = t("lyricShareFailed", { message });
    }
  }

  onMount(() => {
    const track = nowPlaying.track;
    query = track ? `${track.artist} ${track.title}`.trim() : "";
    field?.focus();
    if (query) run();
    lyricStudioReady()
      .then((value) => (studioReady = value))
      .catch(() => undefined);
    const stop = listen("lyric-sync", (value) => (status = value));
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });

  function statusText(value: LyricSyncStatus): string {
    if (value.stage === "download")
      return t(value.message === "studio" ? "lyricStudioDownload" : "lyricSyncDownload", {
        percent: value.percent,
      });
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

  async function installStudio(lyrics: Lyrics) {
    asking = null;
    working = true;
    status = { stage: "download", percent: 0, message: "studio" };
    try {
      await lyricStudioInstall();
      studioReady = true;
    } catch (error) {
      const message =
        error && typeof error === "object" && "message" in error ? String(error.message) : String(error);
      status = { stage: "error", percent: 0, message };
      working = false;
      return;
    }
    working = false;
    await startSync(lyrics);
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
      status = message === "Cancelada" ? null : { stage: "error", percent: 0, message };
    } finally {
      working = false;
    }
  }

  const SAME_TIMING_MS = 1500;
  const SPOT_KEY = "noxglow.lyricFinder";
  const EDGE_PX = 24;
  let drag = $state(savedSpot());

  function savedSpot(): { x: number; y: number } {
    const limitX = Math.max(0, window.innerWidth / 2 - 300 - EDGE_PX);
    const limitY = window.innerHeight / 2 - 120;
    try {
      const spot = JSON.parse(localStorage.getItem(SPOT_KEY) ?? "null") as { x: number; y: number } | null;
      if (spot && Number.isFinite(spot.x) && Number.isFinite(spot.y)) {
        return {
          x: Math.max(-limitX, Math.min(limitX, spot.x)),
          y: Math.max(-limitY, Math.min(limitY, spot.y)),
        };
      }
    } catch {
      localStorage.removeItem(SPOT_KEY);
    }
    return { x: limitX, y: 0 };
  }

  function unique(found: Lyrics[]): Lyrics[] {
    const kept: Lyrics[] = [];
    const textOf = (lyrics: Lyrics) =>
      `${lyrics.synced}|${lyrics.lines.map((line) => line.text.trim().toLowerCase()).join("|")}`;
    const lastOf = (lyrics: Lyrics) =>
      [...lyrics.lines].reverse().find((line) => line.text.trim())?.startMs ?? 0;
    for (const lyrics of found) {
      const twin = kept.some(
        (other) =>
          textOf(other) === textOf(lyrics) && Math.abs(lastOf(other) - lastOf(lyrics)) < SAME_TIMING_MS,
      );
      if (!twin) kept.push(lyrics);
    }
    return kept;
  }

  function endsAt(lyrics: Lyrics): string {
    const last = [...lyrics.lines].reverse().find((line) => line.text.trim());
    if (!lyrics.synced || !last) return "";
    const seconds = Math.round(last.startMs / 1000);
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }

  function startDrag(event: PointerEvent): void {
    if ((event.target as HTMLElement).closest("button")) return;
    const target = event.currentTarget as HTMLElement;
    const from = { x: event.clientX - drag.x, y: event.clientY - drag.y };
    target.setPointerCapture(event.pointerId);
    const move = (next: PointerEvent) => {
      drag = { x: next.clientX - from.x, y: next.clientY - from.y };
    };
    const stop = () => {
      localStorage.setItem(SPOT_KEY, JSON.stringify(drag));
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", stop);
      target.removeEventListener("pointercancel", stop);
    };
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", stop);
    target.addEventListener("pointercancel", stop);
  }

  async function run() {
    const current = ++ticket;
    loading = true;
    const found = await searchLyrics(query).catch(() => []);
    if (current !== ticket) return;
    results = unique(found);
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

<div class="finder" style:translate="{drag.x}px {drag.y}px" use:glass={{ radius: 24, variant: "panel" }}>
  <header role="toolbar" tabindex="-1" aria-label={t("lyricSearch")} onpointerdown={startDrag}>
    <div class="title">
      <strong>{t("lyricSearch")}</strong>
      {#if origin}
        <span class="origin">
          {t("lyricOriginNow", { name: origin.name })}{origin.synced ? ` · ${t("lyricOriginSynced")}` : ""}
        </span>
      {/if}
    </div>
    <button type="button" class="close" aria-label={t("lyricClose")} onclick={closePanel}>
      <Icon name="close" size={14} />
    </button>
  </header>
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
      {#if !studioReady}
        <p>{t("lyricStudioAsk")}</p>
      {/if}
      <div class="row">
        <button type="button" class="primary" onclick={() => startSync(pending)}>{t("lyricSyncYes")}</button>
        {#if !studioReady}
          <button type="button" onclick={() => installStudio(pending)}>{t("lyricStudioYes")}</button>
        {/if}
        <button type="button" onclick={() => (asking = null)}>{t("lyricSyncNo")}</button>
      </div>
    </div>
  {:else if status && working && status.stage === "confirm"}
    <div class="ask">
      <p>{t("lyricSyncConfirm")}</p>
      <div class="row">
        <button type="button" class="primary" onclick={() => answerLyricListen(true)}>
          {t("lyricSyncConfirmYes")}
        </button>
        <button type="button" onclick={() => answerLyricListen(false)}>{t("lyricSyncNo")}</button>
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
  {#if shareable}
    <div class="share">
      <p>{sharing === "idle" || sharing === "busy" ? t("lyricShareHint") : shareNote}</p>
      <button
        type="button"
        class="primary"
        disabled={sharing === "busy" || sharing === "sent"}
        onclick={share}
      >
        {sharing === "busy" ? t("lyricShareBusy") : t("lyricShare")}
      </button>
    </div>
  {/if}
  {#if lyricsState.current?.timingDoubtful && !working && !asking}
    {@const doubtful = lyricsState.current}
    <div class="share">
      <p>{autoSync.busy ? t("lyricAutoSyncBusy") : t("lyricDoubtful")}</p>
      {#if !autoSync.busy}
        <button type="button" class="primary" onclick={() => requestSync($state.snapshot(doubtful))}>
          {t("lyricDoubtfulSync")}
        </button>
        {#if !studioReady}
          <button type="button" onclick={() => installStudio($state.snapshot(doubtful))}>
            {t("lyricStudioYes")}
          </button>
        {/if}
      {/if}
    </div>
  {/if}
  {#if nowPlaying.track && lyricsState.current?.synced}
    <OffsetNudge />
  {/if}
  <ul>
    {#if loading}
      <li class="state">…</li>
    {:else if searched && results.length === 0}
      <li class="state">{t("lyricSearchEmpty")}</li>
    {/if}
    {#each results as lyrics, index (index)}
      <li style:--i={index}>
        <button type="button" onclick={() => use(lyrics)}>
          <span class="meta">
            <span class="badge" class:synced={lyrics.synced}>
              {lyrics.synced ? t("lyricSynced") : t("lyricPlain")}
            </span>
            <span class="source">
              {providerName(lyrics.source.split(":")[0] ?? lyrics.source)}{endsAt(lyrics)
                ? ` · ${t("lyricEndsAt", { time: endsAt(lyrics) })}`
                : ""}
            </span>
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
  header {
    cursor: grab;
    touch-action: none;
    user-select: none;
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px 0 6px;
  }

  .title {
    display: grid;
    gap: 2px;
    min-width: 0;
  }

  .title strong {
    font-size: 15px;
    letter-spacing: -0.01em;
  }

  .origin {
    overflow: hidden;
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.55;
  }

  .close {
    display: grid;
    flex: none;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    cursor: pointer;
    transition:
      background 160ms ease,
      transform 220ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.2);
    transform: rotate(90deg);
  }

  .share {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    padding: 10px 14px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.06);
    font-size: 12px;
  }

  .share p {
    margin: 0;
    opacity: 0.8;
  }

  .share button {
    flex: none;
    padding: 7px 14px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.16);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .share button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .finder {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: min(560px, 92vw);
    max-height: min(520px, 80vh);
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
    flex: 1 1 auto;
    align-content: start;
    gap: 4px;
    min-height: 0;
    margin: 0;
    padding: 4px 6px 10px 0;
    overflow-y: auto;
    list-style: none;
    mask-image: linear-gradient(to bottom, transparent, #000 10px, #000 calc(100% - 18px), transparent);
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.22) transparent;
  }

  ul::-webkit-scrollbar {
    width: 6px;
  }

  ul::-webkit-scrollbar-track {
    background: transparent;
  }

  ul::-webkit-scrollbar-thumb {
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.2);
  }

  ul::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.35);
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
    animation: row-in 360ms cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: calc(min(var(--i, 0), 10) * 35ms);
  }

  @keyframes row-in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }

  li > button:first-child {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 10px;
    align-items: center;
    width: 100%;
    padding: 10px 12px;
    border: 0;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.04);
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

  .source {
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
