<script lang="ts">
  import type { LyricWord } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { estimateWords, findActiveLineIndex, splitVocals, sungEndMs, wordProgress } from "./engine";
  import { findLook, letterLooks } from "./looks/catalog";
  import { createClock, resetClock, stepClock } from "./clock";
  import LiquidLyrics from "./LiquidLyrics.svelte";
  import InterludeDots from "./InterludeDots.svelte";
  import "./looks.css";
  import "./looks-video.css";

  const LEAD_MS = 220;
  const INTERLUDE_MIN_MS = 7500;
  const INTRO_MIN_MS = 3000;

  let positionMs = $state(0);

  const lines = $derived(lyricsState.current?.lines ?? []);
  const look = $derived(findLook(settingsState.current?.lyrics.look ?? "liquid"));
  const size = $derived(settingsState.current?.lyrics.size ?? 1);
  const activeIndex = $derived(findActiveLineIndex(lines, positionMs));
  const activeLine = $derived(activeIndex >= 0 ? lines[activeIndex] : undefined);
  const vocal = $derived(activeLine ? splitVocals(activeLine) : null);
  const words = $derived(vocal ? estimateWords(vocal.lead) : []);
  const backing = $derived(vocal?.background ? estimateWords(vocal.background) : []);
  const isSingleWord = $derived(look.id === "word-pop");
  const isLiquid = $derived(look.id === "liquid");
  const currentWord = $derived([...words].reverse().find((word) => word.startMs <= positionMs) ?? words[0]);
  const shownWords = $derived(isSingleWord ? (currentWord ? [currentWord] : []) : words);
  const byLetter = $derived(letterLooks.has(look.id));
  const synced = $derived(lyricsState.current?.synced ?? true);
  const leadAgent = $derived(lines.find((line) => line.agent)?.agent ?? null);
  const hasDuet = $derived(lines.some((line) => line.agent && line.agent !== leadAgent));
  const side = $derived(
    !hasDuet || !activeLine
      ? "center"
      : activeLine.agent && activeLine.agent !== leadAgent
        ? "right"
        : "left",
  );
  const gapStart = $derived(activeLine ? sungEndMs(activeLine) : 0);
  const gapEnd = $derived(lines[activeIndex + 1]?.startMs ?? 0);
  const firstStart = $derived(lines[0]?.startMs ?? 0);
  const isIntro = $derived(synced && activeIndex < 0 && firstStart >= INTRO_MIN_MS);
  const isPaused = $derived(!nowPlaying.isPlaying);
  const isHeld = $derived(isPaused && gapEnd > gapStart);
  const hasInterlude = $derived(
    synced && activeIndex >= 0 && positionMs >= gapStart && (gapEnd - gapStart >= INTERLUDE_MIN_MS || isHeld),
  );
  const interlude = $derived(
    isIntro
      ? clamp01(positionMs / Math.max(1, firstStart))
      : hasInterlude
        ? clamp01((positionMs - gapStart) / Math.max(1, gapEnd - gapStart))
        : 0,
  );

  function clamp01(value: number): number {
    return Math.min(1, Math.max(0, value));
  }

  function letterProgress(progress: number, index: number, count: number): number {
    return clamp01(progress * count - index);
  }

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

{#snippet sung(items: LyricWord[])}
  {#each items as word, index (word.startMs)}
    {@const progress = wordProgress(word, positionMs)}
    <span
      class="lyric-word"
      data-state={wordState(word.startMs, word.endMs)}
      style:--p={progress}
      style:--i={index}
    >
      {#if byLetter}
        {@const letters = Array.from(word.text)}
        {#each letters as letter, letterIndex (letterIndex)}
          {@const charProgress = letterProgress(progress, letterIndex, letters.length)}
          <span
            class="lyric-char"
            data-c={charProgress >= 1 ? "done" : charProgress > 0 ? "now" : "todo"}
            style:--cp={charProgress}
            style:--ci={letterIndex}
          >
            {letter}
          </span>
        {/each}
      {:else}
        {word.text}
      {/if}
    </span>{WORD_GAP}
  {/each}
{/snippet}

<section class="stage" class:paused={!nowPlaying.isPlaying} style:--size={size}>
  {#if lines.length === 0}
    <p class="empty">{t("noLyrics")}</p>
  {:else if isLiquid}
    <LiquidLyrics
      {lines}
      {activeIndex}
      {positionMs}
      paused={isPaused}
      synced={lyricsState.current?.synced ?? true}
    />
  {:else}
    {#if isIntro || hasInterlude}
      <div class="pause">
        <InterludeDots active progress={interlude} {positionMs} hold={isPaused} />
      </div>
    {:else}
      {#key isSingleWord ? `${activeIndex}:${currentWord?.startMs}` : activeIndex}
        <div
          class="lyric-line look-{look.id} side-{side}"
          class:letters={byLetter}
          style:--n={shownWords.length}
          use:playIn
          out:playOut
        >
          {@render sung(shownWords)}
          {#if backing.length > 0 && !isSingleWord}
            <span class="backing">{@render sung(backing)}</span>
          {/if}
        </div>
      {/key}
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

  .side-left {
    justify-self: start;
    text-align: left;
  }

  .side-right {
    justify-self: end;
    text-align: right;
  }

  .backing {
    display: block;
    margin-top: 0.25em;
    font-size: 0.5em;
    opacity: 0.72;
  }

  .pause {
    grid-area: 1 / 1;
  }

  .empty {
    opacity: 0.55;
  }
</style>
