<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { interpolatedPositionMs } from "@/lib/stores/nowPlaying.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { estimateWords, findActiveLineIndex, wordProgress } from "./engine";
  import { findLook } from "./looks/catalog";
  import "./looks.css";

  let positionMs = $state(0);

  const lines = $derived(lyricsState.current?.lines ?? []);
  const look = $derived(findLook(settingsState.current?.lyrics.look ?? "karaoke"));
  const size = $derived(settingsState.current?.lyrics.size ?? 1);
  const activeIndex = $derived(findActiveLineIndex(lines, positionMs));
  const activeLine = $derived(activeIndex >= 0 ? lines[activeIndex] : undefined);
  const upcoming = $derived(activeIndex >= 0 ? lines[activeIndex + 1] : lines[0]);
  const words = $derived(activeLine ? estimateWords(activeLine) : []);

  function playIn(element: HTMLElement) {
    look.enter(element);
  }

  function playOut(element: HTMLElement) {
    look.exit(element);
    return { duration: look.durationMs * 0.6 };
  }

  onMount(() => {
    let frame = requestAnimationFrame(function tick() {
      positionMs = interpolatedPositionMs();
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<section class="stage" style:--size={size}>
  {#if lines.length === 0}
    <p class="empty">{t("noLyrics")}</p>
  {:else}
    {#key activeIndex}
      <div class="lyric-line look-{look.id}" use:playIn out:playOut>
        {#each words as word (word.startMs)}
          <span class="lyric-word" style:--p={wordProgress(word, positionMs)}>{word.text}</span>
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
    display: grid;
    align-content: center;
    justify-items: center;
    gap: var(--space-4);
    min-height: 220px;
    padding: var(--space-5);
    overflow: hidden;
  }

  .lyric-line {
    grid-area: 1 / 1;
    font-size: calc(clamp(28px, 4vw, 64px) * var(--size));
    max-width: 90%;
  }

  .next {
    grid-area: 2 / 1;
    align-self: start;
    font-size: calc(clamp(14px, 1.5vw, 22px) * var(--size));
    opacity: 0.45;
    text-align: center;
  }

  .empty {
    opacity: 0.55;
  }
</style>
