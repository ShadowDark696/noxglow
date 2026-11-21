<script lang="ts">
  import { allLooks } from "@/lib/lyrics/looks/catalog";
  import "@/lib/lyrics/looks.css";
  import "@/lib/lyrics/looks-video.css";

  interface Props {
    value: string;
    onchange: (value: string) => void;
  }

  let { value, onchange }: Props = $props();

  const sample = ["Blood", "In", "Your", "Eyes"];

  function wordState(index: number): string {
    if (index < 2) return "past";
    return index === 2 ? "now" : "future";
  }
</script>

<div class="grid" role="radiogroup" aria-label="Look">
  {#each allLooks as look (look.id)}
    <button
      class="card"
      class:selected={look.id === value}
      role="radio"
      aria-checked={look.id === value}
      onclick={() => onchange(look.id)}
    >
      <div class="preview">
        <div class="lyric-line look-{look.id}">
          {#each sample as word, index (index)}
            <span
              class="lyric-word"
              data-state={wordState(index)}
              style:--p={index < 2 ? 1 : index === 2 ? 0.5 : 0}
              style:--i={index}
            >
              {word}
            </span>
          {/each}
        </div>
      </div>
      <span class="name">{look.name}</span>
    </button>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--space-3);
    padding: var(--space-2) 0 var(--space-4);
  }

  .card {
    display: grid;
    gap: 6px;
    padding: 6px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 16px;
    background: rgba(0, 0, 0, 0.28);
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition:
      transform 180ms cubic-bezier(0.16, 1, 0.3, 1),
      border-color 180ms ease,
      background 180ms ease;
  }

  .card:hover {
    transform: translateY(-2px);
    background: rgba(255, 255, 255, 0.06);
  }

  .card.selected {
    border-color: var(--np-accent, #fff);
    box-shadow:
      0 0 0 1px var(--np-accent, #fff),
      0 8px 24px rgba(0, 0, 0, 0.35);
  }

  .preview {
    display: grid;
    place-items: center;
    height: 64px;
    overflow: hidden;
    border-radius: 11px;
    background: radial-gradient(circle at 50% 30%, rgba(255, 255, 255, 0.07), rgba(0, 0, 0, 0.35));
    font-size: 15px;
  }

  .name {
    font-size: 12px;
    font-weight: 600;
    opacity: 0.8;
  }
</style>
