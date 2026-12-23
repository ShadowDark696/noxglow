<script lang="ts">
  import FilmStage from "./film/FilmStage.svelte";
  import { findFilm } from "./film/registry";
  import type { LyricWord } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { laterFrame, takeFrame } from "@/lib/perf/frameCap";
  import { paceMs } from "@/lib/perf/pace";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { beat } from "@/lib/stores/beat";
  import { palette } from "@/lib/stores/palette.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import {
    clamp01,
    estimateWords,
    findActiveLineIndex,
    interludeAt,
    splitVocals,
    wordProgress,
  } from "./engine";
  import { pickAutoLook, readMood } from "./looks/autoLook";
  import { AUTO_LOOK, findLook, letterLooks } from "./looks/catalog";
  import { createClock, resetClock, stepClock } from "./clock";
  import { backingWords, karaokeWords, stableLineIndex } from "./timeline";
  import LiquidLyrics from "./LiquidLyrics.svelte";
  import LyricFxLayer from "./LyricFxLayer.svelte";
  import type { LyricFxMode } from "@/lib/gl/lyricFx";
  import "./looks.css";
  import "./looks-video.css";

  const LEAD_MS = 200;
  const HOLD_LINE_MS = 100;
  const STALE_START_MS = 3000;
  const TV_TICK_MS = 120;
  const IS_TV = location.pathname === "/tv";

  let positionMs = $state(0);

  const lines = $derived(lyricsState.current?.lines ?? []);
  const chosenLook = $derived(settingsState.current?.lyrics.look ?? "liquid");
  const autoLook = $derived(
    chosenLook === AUTO_LOOK
      ? pickAutoLook(nowPlaying.track?.id ?? "", readMood(nowPlaying.track, palette, lines, beat.bpm))
      : null,
  );
  const look = $derived(findLook(autoLook ?? chosenLook));
  const size = $derived(settingsState.current?.lyrics.size ?? 1);
  const font = $derived(settingsState.current?.lyrics.font ?? "auto");
  const film = $derived(findFilm(chosenLook));
  let activeIndex = $state(-1);
  const activeLine = $derived(activeIndex >= 0 ? lines[activeIndex] : undefined);
  const vocal = $derived(activeLine ? splitVocals(activeLine) : null);
  const words = $derived(vocal ? karaokeWords(vocal.lead, lines[activeIndex + 1]?.startMs) : []);
  const backing = $derived(vocal?.background ? backingWords(vocal.background) : []);
  const isSingleWord = $derived(look.id === "word-pop");
  const isLiquid = $derived(look.id === "liquid");
  const fxMode = $derived(look.renderer === "webgl" ? (look.id as LyricFxMode) : undefined);
  const previousWords = $derived.by(() => {
    const previous = activeIndex > 0 ? lines[activeIndex - 1] : undefined;
    return isSingleWord && previous ? estimateWords(splitVocals(previous).lead) : [];
  });
  const currentWord = $derived(lastStarted(words) ?? previousWords[previousWords.length - 1] ?? words[0]);
  const shownWords = $derived(isSingleWord ? (currentWord ? [currentWord] : []) : words);
  const backingWord = $derived(lastStarted(backing));
  const shownBacking = $derived(isSingleWord ? (backingWord ? [backingWord] : []) : backing);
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
  const isPaused = $derived(!nowPlaying.isPlaying);
  const pause = $derived(
    interludeAt(lines, activeIndex, positionMs, {
      synced,
      paused: isPaused,
      durationMs: nowPlaying.track?.durationMs ?? 0,
    }),
  );
  const isIntro = $derived(pause.kind === "intro");
  const hasInterlude = $derived(pause.kind === "gap");
  const interlude = $derived(pause.progress);

  function lastStarted(items: LyricWord[]): LyricWord | undefined {
    return [...items].reverse().find((word) => word.startMs <= positionMs);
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

  const HANDOFF_MS = 300;
  let leaving: Element[] = [];

  function playIn(element: HTMLElement) {
    element.style.opacity = "0";
    requestAnimationFrame(() => {
      try {
        handOff(element);
      } catch {
        element.style.opacity = "";
      }
    });
  }

  function handOff(element: HTMLElement) {
    leaving = leaving.filter((item) => item.isConnected);
    const running = leaving.flatMap((item) => item.getAnimations({ subtree: true }));
    let wait = 0;
    for (const animation of running) {
      if (animation instanceof CSSAnimation || animation instanceof CSSTransition) continue;
      const timing = animation.effect?.getComputedTiming();
      const left = Number(timing?.endTime ?? 0) - Number(animation.currentTime ?? 0);
      if (!Number.isFinite(left) || left <= 0) continue;
      if (left <= HANDOFF_MS) {
        wait = Math.max(wait, left);
        continue;
      }
      animation.updatePlaybackRate(left / HANDOFF_MS);
      wait = HANDOFF_MS;
    }
    if (wait <= 0) {
      show(element);
      return;
    }
    setTimeout(() => show(element), wait);
  }

  function show(element: HTMLElement) {
    if (leaving.includes(element)) return;
    element.style.opacity = "";
    if (element.isConnected && look.id !== "reveal") look.enter(element);
  }

  function fitRoom(element: HTMLElement) {
    const stage = element.parentElement;
    if (!stage) return;
    const measure = () => {
      element.style.setProperty("--room", "1");
      const box = getComputedStyle(stage);
      const height = stage.clientHeight - parseFloat(box.paddingTop) - parseFloat(box.paddingBottom);
      const width = stage.clientWidth - parseFloat(box.paddingLeft) - parseFloat(box.paddingRight);
      const ratio = Math.min(
        1,
        height / Math.max(1, element.offsetHeight),
        width / Math.max(1, element.scrollWidth),
      );
      if (ratio < 1) element.style.setProperty("--room", (ratio * 0.94).toFixed(3));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(stage);
    observer.observe(element);
    return { destroy: () => observer.disconnect() };
  }

  function playOut(element: HTMLElement) {
    if (element.style.opacity === "0") return { duration: 0 };
    const timing = look.exit(element).effect?.getComputedTiming();
    leaving.push(element);
    const end = Number(timing?.endTime ?? 0);
    const duration = Math.max(QUICK_EXIT_MS, Math.round(end || look.durationMs * 0.6));
    return { duration };
  }

  function dotLift(index: number): string {
    const from = index / 3;
    const to = (index + 1) / 3;
    const lift =
      interlude >= from && interlude < to ? Math.sin(((interlude - from) / (to - from)) * Math.PI) : 0;
    return `0 ${(-0.18 * lift).toFixed(3)}em`;
  }

  let wake = () => {};

  onMount(() => {
    const clock = createClock();
    let trackId: string | null = null;
    let staleUpdate = -1;
    let lastTick = 0;
    let lastMs = -1;
    let due = 0;
    let cancel: (() => void) | null = null;
    function tick(now: number) {
      cancel = null;
      if (IS_TV && now - lastTick < TV_TICK_MS) {
        cancel = laterFrame(TV_TICK_MS - (now - lastTick), tick);
        return;
      }
      lastTick = now;
      const id = nowPlaying.track?.id ?? null;
      if (id !== trackId) {
        const isSongChange = trackId !== null;
        trackId = id;
        resetClock(clock);
        staleUpdate = isSongChange && interpolatedPositionMs() > STALE_START_MS ? nowPlaying.updatedAt : -1;
      }
      if (staleUpdate >= 0 && nowPlaying.updatedAt === staleUpdate) {
        positionMs = 0;
        activeIndex = -1;
        if (nowPlaying.isPlaying) cancel = laterFrame(0, tick);
        return;
      }
      staleUpdate = -1;
      clock.durationMs = nowPlaying.track?.durationMs ?? 0;
      const playing = nowPlaying.isPlaying;
      const capped = takeFrame(due, now, paceMs());
      due = capped.due;
      if (playing && !capped.draw) {
        cancel = laterFrame(due - now, tick);
        return;
      }
      const ms = stepClock(clock, interpolatedPositionMs(), !playing, now);
      positionMs = ms + (playing ? LEAD_MS : 0);
      activeIndex = stableLineIndex(
        lines,
        findActiveLineIndex(lines, positionMs),
        activeIndex,
        positionMs,
        HOLD_LINE_MS,
      );
      if (playing || ms !== lastMs) cancel = laterFrame(playing ? due - now : 0, tick);
      lastMs = ms;
    }
    wake = () => {
      cancel ??= laterFrame(0, tick);
    };
    wake();
    return () => {
      cancel?.();
      wake = () => {};
    };
  });

  $effect(() => {
    void nowPlaying.isPlaying;
    void nowPlaying.positionMs;
    void nowPlaying.updatedAt;
    void nowPlaying.track?.id;
    void lines;
    wake();
  });
</script>

{#if film}
  <div style="position: relative; width: 100%; height: 100%;">
    <FilmStage look={film} {lines} {positionMs} {size} />
  </div>
{:else}
  {#snippet sung(items: LyricWord[])}
    {#each items as word, index (index)}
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

  <section
    class="stage"
    class:paused={!nowPlaying.isPlaying}
    class:custom-font={font !== "auto"}
    style:--size={size}
    style:--lyric-font={`"${font}", sans-serif`}
  >
    {#if lines.length === 0}
      {#if nowPlaying.track}
        <p class="empty">{lyricsState.loading ? t("lyricsLoading") : t("noLyrics")}</p>
      {/if}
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
        <div class="lyric-line look-{look.id} dots" use:playIn out:playOut|global>
          {#each [0, 1, 2] as dot (dot)}
            <span
              class="lyric-word"
              data-state={interlude >= (dot + 1) / 3 ? "past" : interlude >= dot / 3 ? "now" : "future"}
              style:--p={clamp01(interlude * 3 - dot)}
              style:translate={dotLift(dot)}
            >
              •
            </span>{WORD_GAP}
          {/each}
        </div>
      {:else}
        {#key isSingleWord ? `${currentWord?.startMs}:${currentWord?.text}` : activeIndex}
          <div
            class="lyric-line look-{look.id} side-{side}"
            class:letters={byLetter}
            style:--n={shownWords.length}
            use:fitRoom
            use:playIn
            out:playOut|global
          >
            {@render sung(shownWords)}
            {#if shownBacking.length > 0}
              <span class="backing">{@render sung(shownBacking)}</span>
            {/if}
          </div>
        {/key}
      {/if}
    {/if}
    {#if fxMode && lines.length > 0 && !isLiquid}
      <LyricFxLayer mode={fxMode} />
    {/if}
  </section>
{/if}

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

  .custom-font :global(*) {
    font-family: var(--lyric-font) !important;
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
    scale: var(--room, 1);
  }

  .side-left {
    justify-self: start;
    justify-content: flex-start;
    max-width: 82%;
    text-align: left;
  }

  .side-right {
    justify-self: end;
    justify-content: flex-end;
    max-width: 82%;
    text-align: right;
  }

  .backing {
    display: block;
    margin-top: 0.25em;
    font-size: 0.5em;
    opacity: 0.72;
  }

  .dots {
    font-size: calc(clamp(20px, 7cqi, 60px) * var(--size) * 0.8);
  }

  .dots :global(.lyric-word) {
    transition: translate 260ms cubic-bezier(0.34, 1.4, 0.5, 1);
  }

  .empty {
    opacity: 0.55;
  }
</style>
