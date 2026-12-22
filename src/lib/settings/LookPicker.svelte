<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { allLooks, AUTO_LOOK, findLook, letterLooks } from "@/lib/lyrics/looks/catalog";
  import "@/lib/lyrics/looks.css";
  import "@/lib/lyrics/looks-video.css";

  interface Props {
    value: string;
    onchange: (value: string) => void;
  }

  let { value, onchange }: Props = $props();

  const current = $derived(value === AUTO_LOOK ? AUTO_LOOK : findLook(value).id);

  const sample = ["Blood", "In", "Your", "Eyes"];
  const NOW = 2;
  const NOW_PROGRESS = 0.55;
  const WORD_GAP = " ";

  function wordState(index: number): string {
    if (index < NOW) return "past";
    return index === NOW ? "now" : "future";
  }

  function wordProgress(index: number): number {
    if (index < NOW) return 1;
    return index === NOW ? NOW_PROGRESS : 0;
  }

  function charState(index: number, letter: number, count: number): string {
    const progress = Math.min(1, Math.max(0, wordProgress(index) * count - letter));
    return progress >= 1 ? "done" : progress > 0 ? "now" : "todo";
  }
</script>

<div class="grid" role="radiogroup" aria-label={t("look")}>
  <button
    class="card auto"
    class:selected={current === AUTO_LOOK}
    role="radio"
    aria-checked={current === AUTO_LOOK}
    onclick={() => onchange(AUTO_LOOK)}
  >
    <div class="preview">
      <span class="auto-mark">{t("lookAutoHint")}</span>
    </div>
    <span class="set-pick">{t("automatic")}</span>
  </button>
  {#each allLooks as look, order (look.id)}
    {@const byLetter = letterLooks.has(look.id)}
    <button
      class="card"
      class:selected={look.id === current}
      role="radio"
      aria-checked={look.id === current}
      style:--k={order}
      onclick={() => onchange(look.id)}
    >
      <div class="preview">
        <div class="lyric-line look-{look.id}" class:letters={byLetter} style:--n={sample.length}>
          {#each sample as word, index (index)}
            <span
              class="lyric-word"
              data-state={wordState(index)}
              style:--p={wordProgress(index)}
              style:--i={index}
            >
              {#if byLetter}
                {@const letters = Array.from(word)}
                {#each letters as letter, letterIndex (letterIndex)}
                  <span
                    class="lyric-char"
                    data-c={charState(index, letterIndex, letters.length)}
                    style:--cp={Math.min(1, Math.max(0, wordProgress(index) * letters.length - letterIndex))}
                    style:--ci={letterIndex}
                  >
                    {letter}
                  </span>
                {/each}
              {:else}
                {word}
              {/if}
            </span>{WORD_GAP}
          {/each}
        </div>
      </div>
      <span class="set-pick">{look.name}</span>
    </button>
  {/each}
</div>

<style>
  @keyframes card-in {
    from {
      opacity: 0;
      transform: translate3d(0, 12px, 0) scale(0.94);
    }
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(156px, 1fr));
    gap: 14px;
  }

  .card {
    position: relative;
    display: grid;
    gap: 8px;
    padding: 0 0 6px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    content-visibility: auto;
    contain-intrinsic-size: auto 120px;
    animation: card-in 480ms var(--ease-out) both;
    animation-delay: calc(min(var(--k, 0), 18) * 22ms);
  }

  .card:not(.selected, :hover, :focus-visible) .preview {
    opacity: 0.6;
  }

  .card:focus-visible {
    outline: 1.5px solid var(--moon-lit);
    outline-offset: 3px;
  }

  .preview {
    display: grid;
    place-items: center;
    height: 78px;
    overflow: hidden;
    contain: layout paint;
    border-radius: 5px;
    transition: opacity 240ms var(--ease-out);
    background:
      radial-gradient(120% 90% at 50% 0%, rgba(255, 255, 255, 0.1), transparent 60%), rgba(0, 0, 0, 0.42);
    font-size: 15px;
  }

  .card:not(:hover):not(.selected) .preview :global(*),
  .card:not(:hover):not(.selected) .preview :global(*::before),
  .card:not(:hover):not(.selected) .preview :global(*::after) {
    animation-play-state: paused !important;
  }

  .auto .preview {
    gap: 2px;
    align-content: center;
    background:
      conic-gradient(
        from 200deg at 50% 60%,
        oklch(from var(--np-accent) 0.7 max(c, 0.14) h / 0.55),
        rgba(120, 90, 255, 0.4),
        rgba(255, 90, 160, 0.4),
        oklch(from var(--np-accent) 0.7 max(c, 0.14) h / 0.55)
      ),
      rgba(0, 0, 0, 0.42);
  }

  .auto-mark {
    padding: 0 14px;
    font-family: var(--serif);
    font-size: 17px;
    line-height: 1.2;
  }

  .preview .lyric-line {
    max-width: 100%;
    padding: 0 6px;
  }

  .preview .look-word-block {
    font-size: 12px;
  }
</style>
