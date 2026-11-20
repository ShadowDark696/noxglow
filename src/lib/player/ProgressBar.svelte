<script lang="ts">
  import { seek } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { progress } from "@/lib/stores/progress.svelte";
  import { clamp, formatDuration } from "@/lib/time";

  interface Props {
    showTimes?: boolean;
    isThin?: boolean;
  }

  let { showTimes = true, isThin = false }: Props = $props();

  let track: HTMLDivElement;
  let dragRatio = $state<number | null>(null);

  const duration = $derived(nowPlaying.track?.durationMs ?? 0);
  const ratio = $derived(dragRatio ?? (duration > 0 ? clamp(progress.ms / duration, 0, 1) : 0));

  function ratioFromEvent(event: PointerEvent): number {
    const box = track.getBoundingClientRect();
    return clamp((event.clientX - box.left) / box.width, 0, 1);
  }

  function startDrag(event: PointerEvent): void {
    track.setPointerCapture(event.pointerId);
    dragRatio = ratioFromEvent(event);
  }

  function moveDrag(event: PointerEvent): void {
    if (dragRatio !== null) dragRatio = ratioFromEvent(event);
  }

  function endDrag(): void {
    if (dragRatio === null) return;
    seek(Math.round(dragRatio * duration));
    dragRatio = null;
  }
</script>

<div class="progress" class:thin={isThin}>
  {#if showTimes}<span class="time">{formatDuration(ratio * duration)}</span>{/if}
  <div
    class="track"
    bind:this={track}
    role="slider"
    tabindex="0"
    aria-label="Seek"
    aria-valuemin="0"
    aria-valuemax={duration}
    aria-valuenow={Math.round(ratio * duration)}
    onpointerdown={startDrag}
    onpointermove={moveDrag}
    onpointerup={endDrag}
  >
    <div class="fill" style:transform="scaleX({ratio})"></div>
  </div>
  {#if showTimes}<span class="time">{formatDuration(duration)}</span>{/if}
</div>

<style>
  .progress {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
  }

  .time {
    min-width: 32px;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }

  .track {
    position: relative;
    flex: 1;
    height: 5px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.24);
    cursor: pointer;
    touch-action: none;
  }

  .fill {
    position: absolute;
    inset: 0;
    transform-origin: left;
    background: #fff;
    border-radius: inherit;
  }

  .thin .track {
    height: calc(2.5 * var(--u, 1px));
    background: rgba(255, 255, 255, 0.2);
  }

  .thin .track::before {
    content: "";
    position: absolute;
    inset: calc(-6 * var(--u, 1px)) 0;
  }

  .track:hover .fill {
    box-shadow: 0 0 8px rgba(255, 255, 255, 0.5);
  }
</style>
