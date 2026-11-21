<script lang="ts">
  import type { LyricLine } from "@shared/contract";
  import { estimateWords, wordProgress } from "./engine";

  interface Props {
    lines: LyricLine[];
    activeIndex: number;
    positionMs: number;
  }

  let { lines, activeIndex, positionMs }: Props = $props();

  let list = $state<HTMLDivElement>();
  let offset = $state(0);

  const focus = $derived(Math.max(0, activeIndex));
  const activeWords = $derived(lines[focus] ? estimateWords(lines[focus]) : []);

  function clamp01(value: number): number {
    return Math.min(1, Math.max(0, value));
  }

  function smoothstep(value: number): number {
    const clamped = clamp01(value);
    return clamped * clamped * (3 - 2 * clamped);
  }

  function letterStyle(progress: number, index: number, count: number): string {
    const fill = clamp01(progress * count - index);
    const width = Math.max(0.16, 1.8 / count);
    const head = progress + width * smoothstep((progress - 0.7) / 0.3);
    const center = (index + 0.5) / count;
    const lift = progress > 0 && progress < 1 ? smoothstep(1 - Math.abs(head - center) / width) : 0;
    return `--fill:${fill.toFixed(3)};--lift:${lift.toFixed(3)}`;
  }

  $effect(() => {
    void focus;
    const active = list?.querySelector<HTMLElement>(".line.active");
    if (active && list) offset = active.offsetTop - list.clientHeight * 0.32;
  });
</script>

<div class="liquid" bind:this={list}>
  <div class="track" style:transform="translateY({-offset}px)">
    {#each lines as line, index (index)}
      {@const distance = index - focus}
      <p
        class="line"
        class:active={index === focus && activeIndex >= 0}
        class:past={distance < 0}
        style:--distance={Math.abs(distance)}
      >
        {#if index === focus && activeIndex >= 0}
          {#each activeWords as word (word.startMs)}
            {@const progress = wordProgress(word, positionMs)}
            {@const letters = Array.from(word.text)}
            <span class="word" class:sung={progress >= 1}>
              {#each letters as letter, letterIndex (letterIndex)}
                <span class="letter" style={letterStyle(progress, letterIndex, letters.length)}>
                  {letter}
                </span>
              {/each}
            </span>
          {/each}
        {:else}
          {line.text}
        {/if}
      </p>
    {/each}
  </div>
</div>

<style>
  .liquid {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: calc(260 * var(--u, 1px));
    overflow: hidden;
    mask-image: linear-gradient(to bottom, transparent, #000 18%, #000 78%, transparent);
  }

  .track {
    display: grid;
    gap: 0.35em;
    font-size: calc(clamp(18px, 6.2cqi, 46px) * var(--size, 1));
    transition: transform 620ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .line {
    margin: 0;
    color: rgba(255, 255, 255, 0.42);
    font-weight: 800;
    line-height: 1.12;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    filter: blur(calc(min(var(--distance), 3) * 0.7px));
    opacity: calc(1 - min(var(--distance), 4) * 0.16);
    transform-origin: left center;
    transition:
      color 400ms ease,
      filter 400ms ease,
      opacity 400ms ease,
      transform 500ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .line.past {
    color: rgba(255, 255, 255, 0.3);
  }

  .line.active {
    color: #fff;
    filter: none;
    opacity: 1;
    transform: scale(1.04);
  }

  .word {
    display: inline-block;
    margin-inline-end: 0.28em;
    white-space: nowrap;
  }

  .letter {
    display: inline-block;
    color: color-mix(in srgb, #fff calc(38% + var(--fill) * 62%), transparent);
    text-shadow: 0 0 calc(var(--lift) * 18px) rgba(255, 255, 255, calc(var(--lift) * 0.7));
    transform: translate3d(0, calc(var(--lift) * -0.16em), 0) scale(calc(1 + var(--lift) * 0.04));
    will-change: transform;
  }

  .word.sung .letter {
    color: #fff;
  }
</style>
