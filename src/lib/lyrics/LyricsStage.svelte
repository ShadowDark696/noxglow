<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { estimateWords, findActiveLineIndex, wordProgress } from "./engine";
  import { findLook } from "./looks/catalog";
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
  const upcoming = $derived(activeIndex >= 0 ? lines[activeIndex + 1] : lines[0]);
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

  function playIn(element: HTMLElement) {
    look.enter(element);
  }

  function playOut(element: HTMLElement) {
    look.exit(element);
    return { duration: look.durationMs * 0.6 };
  }

  onMount(() => {
    let frame = requestAnimationFrame(function tick() {
      positionMs = interpolatedPositionMs() + (nowPlaying.isPlaying ? LEAD_MS : 0);
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<section class="stage" class:paused={!nowPlaying.isPlaying} style:--size={size}>
  {#if lines.length === 0}
    <p class="empty">{t("noLyrics")}</p>
  {:else if isLiquid}
    <LiquidLyrics {lines} {activeIndex} {positionMs} />
  {:else}
    {#key isSingleWord ? `${activeIndex}:${currentWord?.startMs}` : activeIndex}
      <div class="lyric-line look-{look.id}" use:playIn out:playOut>
        {#each shownWords as word, index (word.startMs)}
          <span
            class="lyric-word"
            data-state={wordState(word.startMs, word.endMs)}
            style:--p={wordProgress(word, positionMs)}
            style:--i={index}
          >
            {word.text}
          </span>
        {/each}
      </div>
    {/key}
    {#if upcoming}
      <p class="next">{upcoming.text}</p>
    {/if}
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
    min-height: 220px;
    padding: var(--space-5);
    overflow: visible;
  }

  .paused :global(*) {
    animation-play-state: paused !important;
  }

  .lyric-line {
    grid-area: 1 / 1;
    font-size: calc(clamp(20px, 8cqi, 64px) * var(--size));
    max-width: 100%;
    overflow-wrap: anywhere;
  }

  .next {
    grid-area: 2 / 1;
    align-self: start;
    font-size: calc(clamp(12px, 3.2cqi, 22px) * var(--size));
    opacity: 0.45;
    text-align: center;
  }

  .empty {
    opacity: 0.55;
  }
</style>
