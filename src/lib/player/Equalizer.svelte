<script lang="ts">
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { beat } from "@/lib/stores/beat";

  const BAR_COUNT = 24;

  let levels = $state<number[]>(Array.from({ length: BAR_COUNT }, () => 0));

  onMount(() => {
    let frame = requestAnimationFrame(function tick(time) {
      levels = levels.map((previous, index) => {
        const ratio = index / (BAR_COUNT - 1);
        const band = ratio < 0.33 ? beat.bass : ratio < 0.66 ? beat.mid : beat.high;
        const wobble = 0.65 + 0.35 * Math.sin(time / 180 + index * 1.7);
        const target = Math.min(1, band * wobble * 1.15);
        return previous + (target - previous) * (target > previous ? 0.55 : 0.12);
      });
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="eq" use:glass={{ radius: 24, variant: "panel" }}>
  {#each levels as level, index (index)}
    <span style:transform="scaleY({0.06 + level * 0.94})"></span>
  {/each}
</div>

<style>
  .eq {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 5px;
    width: 420px;
    height: 150px;
    padding: var(--space-4);
  }

  span {
    flex: 1;
    height: 100%;
    transform-origin: bottom;
    border-radius: var(--radius-pill);
    background: linear-gradient(to top, var(--np-primary), var(--np-accent));
  }
</style>
