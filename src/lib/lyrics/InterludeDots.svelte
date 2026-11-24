<script lang="ts">
  interface Props {
    active: boolean;
    progress: number;
    positionMs: number;
    hold?: boolean;
  }

  let { active, progress, positionMs, hold = false }: Props = $props();

  const visibility = $derived(active ? (hold ? 1 : smooth(0, 0.12, progress)) : 0);

  function clamp01(value: number): number {
    return Math.min(1, Math.max(0, value));
  }

  function smooth(edge0: number, edge1: number, value: number): number {
    const t = clamp01((value - edge0) / Math.max(1e-6, edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  function dotStyle(index: number): string {
    const from = index / 3;
    const to = (index + 1) / 3;
    const lift =
      progress >= from && progress < to ? Math.sin(((progress - from) / (to - from)) * Math.PI) : 0;
    const breathe = 1 + 0.06 * Math.sin(positionMs / 420 + index);
    return `transform:translateY(${(-8 * lift).toFixed(2)}px) scale(${breathe.toFixed(3)})`;
  }
</script>

<div class="interlude" class:active style:--interlude-visibility={visibility}>
  {#each [0, 1, 2] as dot (dot)}
    <span class="dot" class:lit={active && progress >= dot / 3} style={active ? dotStyle(dot) : ""}></span>
  {/each}
</div>

<style>
  .interlude {
    --ease: cubic-bezier(0.16, 1, 0.3, 1);
    --spring: cubic-bezier(0.34, 1.32, 0.5, 1);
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
