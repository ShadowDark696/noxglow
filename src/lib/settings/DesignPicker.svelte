<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { say } from "./schemaEs";
  import { designSketches } from "./designSketches";

  interface Props {
    options: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
  }

  let { options, value, onchange }: Props = $props();

  const chosen = $derived(designSketches[value]);

  function tiltOf(tilt: number | undefined): string | undefined {
    return tilt ? `perspective(80px) rotateY(${tilt}deg)` : undefined;
  }
</script>

<div class="grid" role="radiogroup" aria-label={t("playerDesign")}>
  {#each options as option, order (option.value)}
    {@const sketch = designSketches[option.value]}
    <button
      class="card"
      class:selected={option.value === value}
      role="radio"
      aria-checked={option.value === value}
      title={say(sketch?.blurb)}
      style:--k={order}
      onclick={() => onchange(option.value)}
    >
      <span class="screen" class:dark={sketch?.isDark}>
        {#each sketch?.shapes ?? [] as part, index (index)}
          <i
            class={part.kind}
            style:left="{part.x}%"
            style:top="{part.y}%"
            style:width="{part.w}%"
            style:height="{part.h}%"
            style:transform={tiltOf(part.tilt)}
          ></i>
        {/each}
      </span>
      <span class="set-pick">{say(option.label)}</span>
    </button>
  {/each}
</div>
{#if chosen}
  <p class="set-note">{say(chosen.blurb)}</p>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
    gap: 14px;
  }

  .card {
    position: relative;
    display: grid;
    gap: 7px;
    padding: 0 0 6px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: rgba(255, 255, 255, 0.72);
    font: inherit;
    cursor: pointer;
    animation: card-in 420ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 20ms);
  }

  .card:not(.selected, :hover, :focus-visible) .screen {
    opacity: 0.6;
  }

  .card:focus-visible {
    outline: 1.5px solid var(--moon-lit);
    outline-offset: 3px;
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.96);
    }
  }

  .screen {
    position: relative;
    display: block;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    border-radius: 5px;
    transition: opacity 240ms var(--ease-out);
    background:
      radial-gradient(90% 80% at 30% 20%, oklch(from var(--np-accent) 0.45 c h / 0.55), transparent 70%),
      linear-gradient(160deg, #2a2536, #0d0c12);
  }

  .screen.dark {
    background: linear-gradient(160deg, #141318, #050506);
  }

  .screen i {
    position: absolute;
    display: block;
  }

  .cover {
    border-radius: 3px;
    background: linear-gradient(
      140deg,
      oklch(from var(--np-accent) 0.82 max(c, 0.12) h),
      oklch(from var(--np-accent) 0.5 max(c, 0.12) calc(h + 40))
    );
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.5);
  }

  .glass {
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
  }

  .dark .glass {
    background: rgba(0, 0, 0, 0.55);
  }

  .bar {
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.2);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.3);
  }

  .text {
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.78);
  }

  .ring {
    border: 2px solid rgba(220, 225, 235, 0.75);
    border-radius: 50%;
    clip-path: inset(0 0 45% 0);
  }

  .light {
    border-radius: 50%;
    background: radial-gradient(
      closest-side,
      oklch(from var(--np-accent) 0.9 max(c, 0.12) h / 0.8),
      transparent
    );
  }

  .dot {
    border-radius: 50%;
    background: #fff;
  }
</style>
