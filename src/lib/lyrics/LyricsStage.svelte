<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { estimateWords, findActiveLineIndex, wordProgress } from "./engine";
  import { findLook } from "./looks/catalog";
  import { createClock, resetClock, stepClock } from "./clock";
  import LiquidLyrics from "./LiquidLyrics.svelte";
  import "./looks.css";
  import "./looks-video.css";

  const LEAD_MS = 220;

  let positionMs = $state(0);

  const lines = $derived(lyricsState.current?.lines ?? []);
  const look = $derived(findLook(settingsState.current?.lyrics.look ?? "karaoke"));
  const size = $derived(settingsState.current?.lyrics.size ?? 1);
  const activeIndex = $derived(findActiveLineIndex(lines, positionMs));
  const activeLine = $derived(activeIndex >= 0 ? lines[activeIndex] : undefined);
  const words = $derived(activeLine ? estimateWords(activeLine) : []);
  const isSingleWord = $derived(look.id === "word-pop");
  const isLiquid = $derived(look.id === "liquid" || look.id === "karaoke");
  const currentWord = $derived([...words].reverse().find((word) => word.startMs <= positionMs) ?? words[0]);
  const shownWords = $derived(isSingleWord ? (currentWord ? [currentWord] : []) : words);

  function wordState(startMs: number, endMs: number): string {
    if (positionMs >= endMs) return "past";
    if (positionMs >= startMs) return "now";
    return "future";
  }

  const WORD_GAP = " ";
  const QUICK_EXIT_MS = 140;

  function playIn(element: HTMLElement) {
    if (look.id === "reveal") return;
    look.enter(element);
  }

  function playOut(element: HTMLElement) {
    const duration = Math.min(QUICK_EXIT_MS, look.durationMs * 0.6);
    element.animate([{ opacity: 1 }, { opacity: 0 }], { duration, fill: "forwards" });
    return { duration };
  }

  onMount(() => {
    const clock = createClock();
    let trackId: string | null = null;
    let frame = requestAnimationFrame(function tick(now) {
      const id = nowPlaying.track?.id ?? null;
      if (id !== trackId) {
        trackId = id;
        resetClock(clock);
      }
      clock.durationMs = nowPlaying.track?.durationMs ?? 0;
      const playing = nowPlaying.isPlaying;
      const ms = stepClock(clock, interpolatedPositionMs(), !playing, now);
      positionMs = ms + (playing ? LEAD_MS : 0);
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<section class="stage" class:paused={!nowPlaying.isPlaying} style:--size={size}>
  {#if lines.length === 0}
    <p class="empty">{t("noLyrics")}</p>
  {:else if isLiquid}
    <LiquidLyrics {lines} {activeIndex} {positionMs} synced={lyricsState.current?.synced ?? true} />
  {:else}
    {#key isSingleWord ? `${activeIndex}:${currentWord?.startMs}` : activeIndex}
      <div class="lyric-line look-{look.id}" style:--n={shownWords.length} use:playIn out:playOut>
        {#each shownWords as word, index (word.startMs)}
          <span
            class="lyric-word"
            data-state={wordState(word.startMs, word.endMs)}
            style:--p={wordProgress(word, positionMs)}
            style:--i={index}
          >
            {word.text}
          </span>{WORD_GAP}
        {/each}
      </div>
    {/key}
  {/if}
</section>

<style>
  .stage {
    position: relative;
    container-type: inline-size;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: var(--space-4);
    height: 100%;
    min-height: 160px;
    padding: var(--space-5) var(--space-3);
    overflow: visible;
  }

  .paused :global(*) {
    animation-play-state: paused !important;
  }

  .lyric-line {
    grid-area: 1 / 1;
    font-size: calc(clamp(20px, 7cqi, 60px) * var(--size) * var(--fit, 1));
    max-width: 100%;
    padding: 0.2em 0.3em;
    overflow-wrap: anywhere;
  }

  .empty {
    opacity: 0.55;
  }
</style>
