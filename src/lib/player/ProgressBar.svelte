<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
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
  let hoverRatio = $state<number | null>(null);

  const duration = $derived(nowPlaying.track?.durationMs ?? 0);
  const ratio = $derived(dragRatio ?? (duration > 0 ? clamp(progress.ms / duration, 0, 1) : 0));
  const peek = $derived(dragRatio ?? hoverRatio);

  function ratioFromEvent(event: PointerEvent): number {
    const box = track.getBoundingClientRect();
    return clamp((event.clientX - box.left) / box.width, 0, 1);
  }

  function startDrag(event: PointerEvent): void {
    track.setPointerCapture(event.pointerId);
    dragRatio = ratioFromEvent(event);
  }

  function moveDrag(event: PointerEvent): void {
    hoverRatio = ratioFromEvent(event);
    if (dragRatio !== null) dragRatio = hoverRatio;
  }

  function endDrag(): void {
    if (dragRatio === null) return;
    seek(Math.round(dragRatio * duration));
    dragRatio = null;
  }

  function nudge(event: KeyboardEvent): void {
    const step = event.key === "ArrowRight" ? 5000 : event.key === "ArrowLeft" ? -5000 : 0;
    if (step === 0 || duration <= 0) return;
    event.preventDefault();
    seek(clamp(Math.round(ratio * duration) + step, 0, duration));
  }
</script>

<div class="progress" class:thin={isThin} class:dragging={dragRatio !== null}>
  {#if showTimes}<span class="time">{formatDuration(ratio * duration)}</span>{/if}
  <div
    class="track"
    bind:this={track}
    role="slider"
    tabindex="0"
    aria-label={t("seek")}
    aria-valuemin="0"
    aria-valuemax={duration}
    aria-valuenow={Math.round(ratio * duration)}
    style:--r={ratio}
    style:--p={peek ?? 0}
    onpointerdown={startDrag}
    onpointermove={moveDrag}
    onpointerup={endDrag}
    onpointerleave={() => (hoverRatio = null)}
    onkeydown={nudge}
  >
    <div class="rail">
      <div class="ghost" class:shown={peek !== null}></div>
      <div class="fill"></div>
    </div>
    <div class="knob"></div>
    {#if peek !== null && duration > 0}
      <span class="bubble">{formatDuration(peek * duration)}</span>
    {/if}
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
    --h: 5px;
    position: relative;
    flex: 1;
    height: 14px;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }

  .thin .track {
    --h: calc(2.5 * var(--u, 1px));
    height: var(--h);
  }

  .thin .track::before {
    content: "";
    position: absolute;
    inset: calc(-6 * var(--u, 1px)) 0;
  }

  .rail {
    position: absolute;
    top: 50%;
    right: 0;
    left: 0;
    height: var(--h);
    overflow: hidden;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.2);
    transform: translateY(-50%);
    transition:
      height 320ms var(--spring),
      background 220ms var(--ease-out);
  }

  .track:hover .rail,
  .dragging .rail,
  .track:focus-visible .rail {
    height: calc(var(--h) + 3px);
    background: rgba(255, 255, 255, 0.26);
  }

  .fill,
  .ghost {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    transform-origin: left;
  }

  .fill {
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.75), #fff 70%, var(--tint));
    transform: scaleX(var(--r));
  }

  .ghost {
    background: rgba(255, 255, 255, 0.22);
    opacity: 0;
    transform: scaleX(var(--p));
    transition: opacity 200ms var(--ease-out);
  }

  .ghost.shown {
    opacity: 1;
  }

  .knob {
    position: absolute;
    top: 50%;
    left: calc(var(--r) * 100%);
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #fff;
    box-shadow:
      0 0 0 3px oklch(from var(--np-accent) 0.85 max(c, 0.1) h / 0.3),
      0 0 12px var(--tint-glow),
      0 2px 6px rgba(0, 0, 0, 0.4);
    pointer-events: none;
    transform: translate(-50%, -50%) scale(0);
    transition: transform 320ms var(--spring);
  }

  .track:hover .knob,
  .track:focus-visible .knob {
    transform: translate(-50%, -50%) scale(1);
  }

  .dragging .knob {
    transform: translate(-50%, -50%) scale(1.25);
  }

  .bubble {
    position: absolute;
    bottom: calc(100% + 6px);
    left: calc(var(--p) * 100%);
    padding: 3px 8px;
    border-radius: var(--radius-pill);
    background: rgba(18, 18, 24, 0.86);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.14),
      0 4px 14px rgba(0, 0, 0, 0.4);
    color: #fff;
    font-size: 11px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    pointer-events: none;
    transform: translateX(-50%);
    animation: bubble-in 220ms var(--spring) both;
  }

  @keyframes bubble-in {
    from {
      opacity: 0;
      transform: translate(-50%, 6px) scale(0.7);
    }
  }
</style>
