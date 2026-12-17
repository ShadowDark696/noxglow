<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { setVolume } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { clamp } from "@/lib/time";
  import Icon from "@/lib/ui/Icon.svelte";

  const STEP = 0.05;
  const KEY_STEPS: Record<string, number> = {
    ArrowRight: STEP,
    ArrowUp: STEP,
    ArrowLeft: -STEP,
    ArrowDown: -STEP,
  };

  let rail: HTMLDivElement;
  let dragging = $state(false);
  let saved = 0.6;

  const level = $derived(clamp(nowPlaying.volume, 0, 1));
  const percent = $derived(Math.round(level * 100));
  const gain = $derived(nowPlaying.trackGain);
  const gainLabel = $derived(`${gain > 0 ? "+" : ""}${gain.toFixed(1)} dB`);

  function fromEvent(event: PointerEvent): number {
    const box = rail.getBoundingClientRect();
    return clamp((event.clientX - box.left) / box.width, 0, 1);
  }

  function apply(value: number): void {
    setVolume(Math.round(clamp(value, 0, 1) * 100) / 100);
  }

  function start(event: PointerEvent): void {
    rail.setPointerCapture(event.pointerId);
    dragging = true;
    apply(fromEvent(event));
  }

  function move(event: PointerEvent): void {
    if (dragging) apply(fromEvent(event));
  }

  function wheel(event: WheelEvent): void {
    event.preventDefault();
    apply(level + (event.deltaY < 0 ? STEP : -STEP));
  }

  function keys(event: KeyboardEvent): void {
    const step = KEY_STEPS[event.key];
    if (step === undefined) return;
    event.preventDefault();
    apply(level + step);
  }

  function toggleMute(): void {
    if (level > 0) {
      saved = level;
      apply(0);
      return;
    }
    apply(saved);
  }
</script>

<div class="volume" class:dragging onwheel={wheel}>
  <button class="mute" class:muted={level === 0} aria-label={t("mute")} onclick={toggleMute}>
    <Icon name="volume" size={16} />
  </button>
  <div
    class="rail"
    bind:this={rail}
    role="slider"
    tabindex="0"
    aria-label={t("volume")}
    aria-valuemin="0"
    aria-valuemax="100"
    aria-valuenow={percent}
    style:--v={level}
    onpointerdown={start}
    onpointermove={move}
    onpointerup={() => (dragging = false)}
    onkeydown={keys}
  >
    <div class="bed">
      <div class="fill"></div>
    </div>
    <div class="knob"></div>
  </div>
  <span class="readout">{percent}</span>
  {#if gain !== 0}
    <span class="gain" title={t("trackGain")}>{gainLabel}</span>
  {/if}
</div>

<style>
  .volume {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 216px;
  }

  .mute {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--np-light);
    cursor: pointer;
    transition:
      transform 360ms var(--spring),
      opacity 200ms var(--ease-out);
  }

  .mute:hover {
    transform: scale(1.12);
  }

  .mute.muted {
    opacity: 0.45;
    transform: rotate(-12deg);
  }

  .rail {
    position: relative;
    flex: 1;
    height: 18px;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }

  .bed {
    position: absolute;
    top: 50%;
    right: 0;
    left: 0;
    height: 6px;
    overflow: hidden;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.4);
    transform: translateY(-50%);
    transition: height 320ms var(--spring);
  }

  .rail:hover .bed,
  .dragging .bed {
    height: 9px;
  }

  .fill {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--tint), #fff);
    transform: scaleX(var(--v));
    transform-origin: left;
    transition: transform 140ms var(--ease-out);
  }

  .dragging .fill {
    transition: none;
  }

  .knob {
    position: absolute;
    top: 50%;
    left: calc(var(--v) * 100%);
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    box-shadow:
      0 0 12px var(--tint-glow),
      0 2px 6px rgba(0, 0, 0, 0.4);
    pointer-events: none;
    transform: translate(-50%, -50%);
    transition:
      left 140ms var(--ease-out),
      transform 320ms var(--spring);
  }

  .dragging .knob {
    transform: translate(-50%, -50%) scale(1.2);
    transition: transform 320ms var(--spring);
  }

  .gain {
    flex: none;
    padding: 2px 7px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.12);
    color: var(--np-light);
    font-size: 11px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    opacity: 0.85;
  }

  .readout {
    min-width: 24px;
    color: var(--np-light);
    font-size: 12px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: right;
    opacity: 0.8;
  }
</style>
