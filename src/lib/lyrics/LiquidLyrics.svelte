<script lang="ts">
  import type { LyricLine, LyricWord } from "@shared/contract";
  import { estimateWords, splitVocals, sungEndMs, wordProgress } from "./engine";

  interface Props {
    lines: LyricLine[];
    activeIndex: number;
    positionMs: number;
    synced?: boolean;
  }

  let { lines, activeIndex, positionMs, synced = true }: Props = $props();

  const INTERLUDE_MIN_MS = 7500;
  const INTRO_MIN_MS = 3000;
  const GLOW_AT = 0.04;

  let list = $state<HTMLDivElement>();
  let offset = $state(0);

  const vocals = $derived(lines.map(splitVocals));
  const leadAgent = $derived(lines.find((line) => line.agent)?.agent ?? null);
  const hasDuet = $derived(lines.some((line) => line.agent && line.agent !== leadAgent));
  const focus = $derived(Math.max(0, activeIndex));
  const activeLine = $derived(activeIndex >= 0 ? lines[activeIndex] : undefined);
  const activeVocal = $derived(activeIndex >= 0 ? vocals[activeIndex] : undefined);
  const isWordSynced = $derived(Boolean(activeVocal?.lead.words?.length));
  const leadWords = $derived(activeVocal && isWordSynced ? estimateWords(activeVocal.lead) : []);
  const backgroundWords = $derived(
    activeVocal?.background?.words?.length ? estimateWords(activeVocal.background) : [],
  );
  const gapStart = $derived(activeLine ? sungEndMs(activeLine) : 0);
  const gapEnd = $derived(lines[activeIndex + 1]?.startMs ?? 0);
  const firstStart = $derived(lines[0]?.startMs ?? 0);
  const isIntro = $derived(synced && activeIndex < 0 && firstStart >= INTRO_MIN_MS);
  const hasInterlude = $derived(
    synced && activeIndex >= 0 && gapEnd - gapStart >= INTERLUDE_MIN_MS && positionMs >= gapStart,
  );
  const interlude = $derived(
    isIntro
      ? clamp01(positionMs / Math.max(1, firstStart))
      : hasInterlude
        ? clamp01((positionMs - gapStart) / Math.max(1, gapEnd - gapStart))
        : 0,
  );
  const visibility = $derived(smooth(0, 0.12, interlude) * (1 - smooth(0.97, 1, interlude)));
  const lineProgress = $derived(
    activeLine ? clamp01((positionMs - activeLine.startMs) / Math.max(1, gapStart - activeLine.startMs)) : 0,
  );

  const sweepUnit = $derived(Math.round(lineProgress * 200) / 2);

  function clamp01(value: number): number {
    return Math.min(1, Math.max(0, value));
  }

  function smooth(edge0: number, edge1: number, value: number): number {
    const t = clamp01((value - edge0) / Math.max(1e-6, edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  function letterCount(text: string): number {
    return Math.max(1, Array.from(text.replace(/\s/g, "")).length);
  }

  function isLetterWord(word: LyricWord): boolean {
    const chars = Array.from(word.text.trim());
    const span = word.endMs - word.startMs;
    if (/(.)\1{2,}/i.test(word.text) && span >= 500) return true;
    return chars.length >= 3 && span >= 750 && span / chars.length >= 90 && /[\p{L}\p{N}]/u.test(word.text);
  }

  function fill(progress: number): number {
    return Math.round(-20 + 120 * progress);
  }

  function wordStyle(progress: number): string {
    const lift = progress > 0 && progress < 1 ? Math.sin(progress * Math.PI) : 0;
    return `--syl-progress:${fill(progress)};transform:translate3d(0,${(-0.14 * lift).toFixed(3)}em,0) scale(${(1 + 0.018 * lift).toFixed(4)})`;
  }

  function letterStyle(progress: number, index: number, count: number): string {
    const width = Math.max(0.16, 1.8 / count);
    const head = progress + width * smooth(0.7, 1, progress);
    const near = 1 - clamp01(Math.abs(head - (index + 0.5) / count) / width);
    const lift = progress > 0 && progress < 1 && near > 0 ? smooth(0, 1, near) : 0;
    return `--letter-progress:${fill(clamp01(progress * count - index))};transform:translate3d(0,${(-0.15 * lift).toFixed(3)}em,0) scale(${(1 + 0.02 * lift).toFixed(4)})`;
  }

  function dotStyle(index: number): string {
    const from = index / 3;
    const to = (index + 1) / 3;
    const lift =
      interlude >= from && interlude < to ? Math.sin(((interlude - from) / (to - from)) * Math.PI) : 0;
    const breathe = 1 + 0.06 * Math.sin(positionMs / 420 + index);
    return `transform:translateY(${(-8 * lift).toFixed(2)}px) scale(${breathe.toFixed(3)})`;
  }

  function wordState(progress: number): string {
    if (progress >= 1) return "sung";
    if (progress > 0) return "singing";
    return "future";
  }

  function side(line: LyricLine): string {
    if (!hasDuet) return "center";
    return line.agent && line.agent !== leadAgent ? "right" : "left";
  }

  $effect(() => {
    void focus;
    void hasInterlude;
    void isIntro;
    if (!synced) return;
    const active = list?.querySelector<HTMLElement>(".interlude.active, .line.active");
    if (active && list) offset = active.offsetTop + active.offsetHeight / 2 - list.clientHeight * 0.42;
  });
</script>

{#snippet dots(isActive: boolean)}
  <div class="interlude" class:active={isActive} style:--interlude-visibility={isActive ? visibility : 0}>
    {#each [0, 1, 2] as dot (dot)}
      <span class="dot" class:lit={isActive && interlude >= dot / 3} style={isActive ? dotStyle(dot) : ""}
      ></span>
    {/each}
  </div>
{/snippet}

{#snippet words(items: LyricWord[], extra: string)}
  {#each items as word, wordIndex (wordIndex)}
    {@const progress = wordProgress(word, positionMs)}
    {#if isLetterWord(word)}
      {@const letters = Array.from(word.text)}
      {@const count = letterCount(word.text)}
      <span class="word long {extra} {wordState(progress)}">
        {#each letters as letter, letterIndex (letterIndex)}
          <span class="letter" style={letterStyle(progress, letterIndex, count)}>{letter}</span>
        {/each}
      </span>
    {:else}
      <span class="word {extra} {wordState(progress)}" style={wordStyle(progress)}>{word.text}</span>
    {/if}
  {/each}
{/snippet}

<div class="liquid" class:static={!synced} bind:this={list}>
  <div class="track" style:transform={synced ? `translateY(${-offset}px)` : "none"}>
    {#if synced && firstStart >= INTRO_MIN_MS}
      {@render dots(isIntro)}
    {/if}
    {#each lines as line, index (index)}
      {@const isActive = synced && index === activeIndex && !hasInterlude}
      {@const vocal = vocals[index]!}
      <div
        class="line side-{side(line)}"
        class:active={isActive}
        class:past={synced && (index < activeIndex || (index === activeIndex && hasInterlude))}
        class:glow={isActive && lineProgress > GLOW_AT}
        style:--distance={synced ? Math.min(4, Math.abs(index - focus)) : 0}
      >
        {#if isActive && isWordSynced}
          <p class="vocal lead">{@render words(leadWords, "")}</p>
          {#if backgroundWords.length > 0}
            <p class="vocal background">{@render words(backgroundWords, "bg")}</p>
          {:else if vocal.background}
            <p class="vocal background sweep" style:--line-progress={sweepUnit}>{vocal.background.text}</p>
          {/if}
        {:else if isActive}
          <p class="vocal lead sweep" style:--line-progress={sweepUnit}>{vocal.lead.text}</p>
          {#if vocal.background}
            <p class="vocal background sweep" style:--line-progress={sweepUnit}>{vocal.background.text}</p>
          {/if}
        {:else}
          <p class="vocal lead">{vocal.lead.text}</p>
          {#if vocal.background}
            <p class="vocal background">{vocal.background.text}</p>
          {/if}
        {/if}
      </div>
      {#if synced && index === activeIndex}
        {@render dots(hasInterlude)}
      {/if}
    {/each}
  </div>
</div>

<style>
  @property --line-progress {
    syntax: "<number>";
    inherits: true;
    initial-value: -20;
  }

  @property --syl-progress {
    syntax: "<number>";
    inherits: false;
    initial-value: -20;
  }

  @property --letter-progress {
    syntax: "<number>";
    inherits: false;
    initial-value: -20;
  }

  .liquid {
    --bright: #fff;
    --dim: rgba(255, 255, 255, 0.32);
    --ease: cubic-bezier(0.16, 1, 0.3, 1);
    --spring: cubic-bezier(0.34, 1.32, 0.5, 1);
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    padding-inline: var(--space-2);
    mask-image: linear-gradient(to bottom, transparent, #000 14%, #000 82%, transparent);
  }

  .liquid.static {
    overflow-y: auto;
    mask-image: none;
  }

  .track {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 0.1em;
    font-size: calc(clamp(18px, 5.4cqi, 40px) * var(--size, 1));
    transition: transform 900ms var(--spring);
  }

  .static .track {
    padding-block: 1em;
  }

  .line {
    --line-progress: -20;
    display: flex;
    flex-direction: column;
    gap: 0.08em;
    width: 100%;
    margin: 0;
    padding: 0.22em 0.3em;
    font-weight: 800;
    line-height: 1.22;
    letter-spacing: -0.012em;
    overflow-wrap: anywhere;
    opacity: calc(0.36 - var(--distance) * 0.05);
    filter: blur(calc(var(--distance) * 0.55px));
    transform: translate3d(0, 0, 0) scale(0.94);
    transition:
      --line-progress 560ms linear,
      opacity 620ms var(--ease),
      transform 760ms var(--spring),
      filter 620ms var(--ease);
  }

  .static .line {
    opacity: 0.82;
    filter: none;
    transform: none;
  }

  .side-center {
    align-items: center;
    text-align: center;
    transform-origin: center;
  }

  .side-left {
    align-items: flex-start;
    text-align: left;
    transform-origin: left center;
  }

  .side-right {
    align-items: flex-end;
    text-align: right;
    transform-origin: right center;
  }

  .vocal {
    margin: 0;
    text-wrap: balance;
    background: linear-gradient(
      to bottom,
      var(--bright) calc(var(--line-progress) * 1%),
      var(--dim) calc(var(--line-progress) * 1% + 20%),
      var(--dim) 100%
    );
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    padding: 0.06em 0.12em;
  }

  .background {
    font-size: 0.62em;
    font-weight: 700;
    opacity: 0.78;
  }

  .line.past {
    --line-progress: 100;
  }

  .line.active {
    opacity: 1;
    filter: none;
    transform: translate3d(0, -2px, 0) scale(1.06);
  }

  .line.active .vocal:not(.sweep) {
    background: none;
    -webkit-text-fill-color: currentColor;
    color: transparent;
  }

  .line.glow .lead {
    filter: saturate(1.12) drop-shadow(0 0 9px rgba(255, 255, 255, 0.32))
      drop-shadow(0 0 26px color-mix(in srgb, var(--accent, #97d0b9) 40%, transparent));
  }

  .word {
    --syl-progress: -20;
    display: inline-block;
    margin-inline-end: 0.3ch;
    padding: 0.04em 0.06em;
    transform-origin: center bottom;
    background: linear-gradient(
      to right,
      var(--bright) calc(var(--syl-progress) * 1%),
      var(--dim) calc(var(--syl-progress) * 1% + 20%),
      var(--dim) 100%
    );
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    transition:
      --syl-progress 360ms linear,
      transform 300ms var(--ease);
  }

  .word:last-child {
    margin-inline-end: 0;
  }

  .word.singing {
    will-change: transform;
    transition: transform 120ms linear;
  }

  .word.long {
    white-space: nowrap;
    background: none;
  }

  .letter {
    --letter-progress: -20;
    display: inline-block;
    transform-origin: center bottom;
    background: linear-gradient(
      to right,
      var(--bright) calc(var(--letter-progress) * 1%),
      var(--dim) calc(var(--letter-progress) * 1% + 20%),
      var(--dim) 100%
    );
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    transition:
      --letter-progress 360ms linear,
      transform 420ms cubic-bezier(0.22, 0.61, 0.36, 1);
  }

  .word.singing .letter {
    will-change: transform;
    transition: transform 280ms var(--ease);
  }

  .interlude {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 15px;
    height: 0;
    overflow: visible;
    opacity: var(--interlude-visibility);
    transform: scale(calc(0.72 + 0.28 * var(--interlude-visibility)));
    transition:
      height 620ms var(--spring),
      padding 620ms var(--spring),
      opacity 420ms var(--ease);
  }

  .interlude.active {
    height: 72px;
    padding: 22px 0;
  }

  .dot {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 35% 28%, rgba(255, 255, 255, 0.9), rgba(255, 255, 255, 0.28) 62%),
      rgba(255, 255, 255, 0.24);
    opacity: 0.55;
    transition:
      opacity 360ms var(--ease),
      background 360ms var(--ease),
      filter 420ms var(--ease);
  }

  .dot.lit {
    opacity: 1;
    background:
      radial-gradient(circle at 35% 28%, #fff, rgba(255, 255, 255, 0.78) 58%), rgba(255, 255, 255, 0.94);
    filter: drop-shadow(0 0 10px rgba(255, 255, 255, 0.38));
  }
</style>
