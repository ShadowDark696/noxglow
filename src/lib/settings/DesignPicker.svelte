<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { say } from "./schemaEs";
  import Icon from "@/lib/ui/Icon.svelte";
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
      <span class="name">{say(option.label)}</span>
      {#if option.value === value}
        <span class="badge"><Icon name="check" size={11} /></span>
      {/if}
    </button>
  {/each}
</div>
{#if chosen}
  <p class="blurb">{say(chosen.blurb)}</p>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
    gap: 10px;
  }

  .card {
    position: relative;
    display: grid;
    gap: 7px;
    padding: 6px 6px 9px;
    border: 0;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.05);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    color: rgba(255, 255, 255, 0.72);
    font: inherit;
    cursor: pointer;
    animation: card-in 420ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 20ms);
    transition:
      transform 320ms cubic-bezier(0.34, 1.5, 0.5, 1),
      background 220ms var(--ease-out);
  }

  .card:hover {
    transform: translateY(-3px);
    background: rgba(255, 255, 255, 0.09);
    color: #fff;
  }

  .card.selected {
    background: oklch(from var(--np-accent) 0.6 max(c, 0.1) h / 0.22);
    box-shadow:
      inset 0 0 0 1.5px oklch(from var(--np-accent) 0.82 max(c, 0.12) h),
      0 10px 26px -10px oklch(from var(--np-accent) 0.6 max(c, 0.12) h);
    color: #fff;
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
    border-radius: 10px;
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

  .name {
    font-size: 12px;
    font-weight: 650;
    text-align: center;
  }

  .badge {
    position: absolute;
    top: 10px;
    right: 10px;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    color: #111116;
  }

  .blurb {
    margin: 4px 2px 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }
</style>
