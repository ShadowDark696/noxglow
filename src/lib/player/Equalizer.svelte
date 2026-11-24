<script lang="ts">
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { beat } from "@/lib/stores/beat";

  const BAR_COUNT = 24;
  const PEAK_FALL = 0.012;

  let levels = $state<number[]>(Array.from({ length: BAR_COUNT }, () => 0));
  let peaks = $state<number[]>(Array.from({ length: BAR_COUNT }, () => 0));

  onMount(() => {
    let frame = requestAnimationFrame(function tick(time) {
      levels = levels.map((previous, index) => {
        const ratio = index / (BAR_COUNT - 1);
        const band = ratio < 0.33 ? beat.bass : ratio < 0.66 ? beat.mid : beat.high;
        const wobble = 0.65 + 0.35 * Math.sin(time / 180 + index * 1.7);
        const target = Math.min(1, band * wobble * 1.15);
        return previous + (target - previous) * (target > previous ? 0.55 : 0.12);
      });
      peaks = peaks.map((peak, index) => Math.max(levels[index] ?? 0, peak - PEAK_FALL));
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="eq" use:glass={{ radius: 24, variant: "panel" }}>
  <div class="bars">
    {#each levels as level, index (index)}
      <span class="column" style:--i={index} style:--k={index}>
        <span class="bar" style:transform="scaleY({0.05 + level * 0.95})"></span>
        <span class="peak" style:bottom="{(0.05 + (peaks[index] ?? 0) * 0.95) * 100}%"></span>
      </span>
    {/each}
  </div>
</div>

<style>
  .eq {
    width: 420px;
    height: 160px;
    padding: var(--space-4) var(--space-4) 0;
  }

  .bars {
    display: flex;
    align-items: flex-end;
    gap: 5px;
    height: 74%;
    -webkit-box-reflect: below 3px linear-gradient(transparent 50%, rgba(255, 255, 255, 0.3));
  }

  .column {
    --hue: oklch(from var(--np-accent) 0.8 max(c, 0.14) calc(h + var(--i) * 3.5));
    position: relative;
    flex: 1;
    height: 100%;
    animation: column-in 520ms var(--spring) backwards;
    animation-delay: calc(var(--k) * 16ms);
  }

  .bar {
    position: absolute;
    inset: 0;
    border-radius: var(--radius-pill);
    background: linear-gradient(to top, oklch(from var(--hue) 0.55 c h), var(--hue) 70%, #fff);
    box-shadow: 0 0 12px oklch(from var(--hue) l c h / 0.45);
    transform-origin: bottom;
  }

  .peak {
    position: absolute;
    left: 10%;
    right: 10%;
    height: 3px;
    margin-bottom: 4px;
    border-radius: var(--radius-pill);
    background: #fff;
    box-shadow: 0 0 8px var(--hue);
  }

  @keyframes column-in {
    from {
      opacity: 0;
      transform: translateY(18px) scaleY(0.3);
    }
  }
</style>
