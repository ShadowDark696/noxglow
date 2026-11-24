<script lang="ts">
  import { allLooks, findLook, letterLooks } from "@/lib/lyrics/looks/catalog";
  import Icon from "@/lib/ui/Icon.svelte";
  import "@/lib/lyrics/looks.css";
  import "@/lib/lyrics/looks-video.css";

  interface Props {
    value: string;
    onchange: (value: string) => void;
  }

  let { value, onchange }: Props = $props();

  const current = $derived(findLook(value).id);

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

<div class="grid" role="radiogroup" aria-label="Look">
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
      <span class="name">{look.name}</span>
      {#if look.id === current}
        <span class="badge"><Icon name="check" size={11} /></span>
      {/if}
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

  @keyframes badge-in {
    from {
      transform: scale(0) rotate(-90deg);
    }
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(156px, 1fr));
    gap: 10px;
    padding: 2px 2px 10px;
  }

  .card {
    position: relative;
    display: grid;
    gap: 8px;
    padding: 6px 6px 10px;
    border: 0;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.025));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
    color: inherit;
    font: inherit;
    cursor: pointer;
    animation: card-in 480ms var(--ease-out) both;
    animation-delay: calc(min(var(--k), 18) * 22ms);
    transition:
      transform 360ms cubic-bezier(0.34, 1.5, 0.5, 1),
      box-shadow 260ms var(--ease-out),
      background 260ms var(--ease-out);
  }

  .card:hover {
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.12), rgba(255, 255, 255, 0.04));
    transform: translateY(-3px) scale(1.02);
  }

  .card:active {
    transform: scale(0.97);
  }

  .card.selected {
    background: linear-gradient(
      180deg,
      oklch(from var(--np-accent) 0.7 max(c, 0.1) h / 0.32),
      rgba(255, 255, 255, 0.04)
    );
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.2),
      inset 0 0 0 1.5px oklch(from var(--np-accent) 0.82 max(c, 0.12) h),
      0 10px 30px oklch(from var(--np-accent) 0.6 max(c, 0.12) h / 0.35);
  }

  .preview {
    display: grid;
    place-items: center;
    height: 70px;
    overflow: hidden;
    border-radius: 13px;
    background:
      radial-gradient(120% 90% at 50% 0%, rgba(255, 255, 255, 0.1), transparent 60%), rgba(0, 0, 0, 0.42);
    font-size: 15px;
    transition: transform 420ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .card:hover .preview {
    transform: scale(1.04);
  }

  .preview .lyric-line {
    max-width: 100%;
    padding: 0 6px;
  }

  .name {
    font-size: 12px;
    font-weight: 650;
    color: rgba(255, 255, 255, 0.78);
  }

  .selected .name {
    color: #fff;
  }

  .badge {
    position: absolute;
    top: 10px;
    right: 10px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fff;
    color: #111116;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.4);
    animation: badge-in 420ms cubic-bezier(0.34, 1.6, 0.5, 1) both;
  }
</style>
