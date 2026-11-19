<script lang="ts">
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { progress } from "@/lib/stores/progress.svelte";
  import { clamp } from "@/lib/time";

  const ratio = $derived(
    nowPlaying.track && nowPlaying.track.durationMs > 0
      ? clamp(progress.ms / nowPlaying.track.durationMs, 0, 1)
      : 0,
  );
  const length = 440;
</script>

<svg viewBox="0 0 520 90" class="arc" aria-hidden="true">
  <path d="M30 70 Q260 -30 490 70" class="base" />
  <path
    d="M30 70 Q260 -30 490 70"
    class="fill"
    stroke-dasharray={length}
    stroke-dashoffset={length * (1 - ratio)}
    pathLength={length}
  />
</svg>

<style>
  .arc {
    width: min(520px, 90%);
    overflow: visible;
  }

  path {
    fill: none;
    stroke-linecap: round;
    stroke-width: 5;
  }

  .base {
    stroke: rgba(255, 255, 255, 0.2);
  }

  .fill {
    stroke: var(--np-accent);
    filter: drop-shadow(0 0 8px var(--np-accent));
  }
</style>
