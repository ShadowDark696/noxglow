<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { lyricsOffsetGet, lyricsOffsetSet } from "@/lib/ipc/client";
  import { clampOffset, OFFSET_LIMIT_MS, offsetKey, offsetLabel, shifted } from "@/lib/lyrics/offset";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  const STEPS = [-500, -100, 100, 500];
  const MS_PER_PX = 20;
  const SNAP_MS = 50;
  const VIEW_MS = 5000;
  const SAVE_DELAY_MS = 250;

  let offset = $state(0);
  const key = $derived(nowPlaying.track ? offsetKey(nowPlaying.track) : null);
  const at = $derived(50 + Math.max(-1, Math.min(1, offset / VIEW_MS)) * 50);
  let loadedFor: string | null = null;
  let saveTimer = 0;

  $effect(() => {
    const current = key;
    if (!current || current === loadedFor) return;
    loadedFor = current;
    offset = 0;
    lyricsOffsetGet(current)
      .then((value) => {
        if (loadedFor === current) offset = value;
      })
      .catch(() => undefined);
  });

  function setOffset(next: number): void {
    const value = clampOffset(next);
    const delta = value - offset;
    if (delta === 0 || !key) return;
    offset = value;
    if (lyricsState.current) lyricsState.current = shifted($state.snapshot(lyricsState.current), delta);
    const target = key;
    window.clearTimeout(saveTimer);
    saveTimer = window.setTimeout(() => lyricsOffsetSet(target, value).catch(() => undefined), SAVE_DELAY_MS);
  }

  function startDrag(event: PointerEvent): void {
    const rail = event.currentTarget as HTMLElement;
    rail.setPointerCapture(event.pointerId);
    const from = event.clientX;
    const base = offset;
    const move = (next: PointerEvent) =>
      setOffset(Math.round((base + (next.clientX - from) * MS_PER_PX) / SNAP_MS) * SNAP_MS);
    const stop = () => {
      rail.removeEventListener("pointermove", move);
      rail.removeEventListener("pointerup", stop);
      rail.removeEventListener("pointercancel", stop);
    };
    rail.addEventListener("pointermove", move);
    rail.addEventListener("pointerup", stop);
    rail.addEventListener("pointercancel", stop);
  }

  function nudgeKey(event: KeyboardEvent): void {
    const step = event.shiftKey ? 500 : 100;
    if (event.key === "ArrowLeft") setOffset(offset - step);
    else if (event.key === "ArrowRight") setOffset(offset + step);
    else if (event.key === "Home") setOffset(0);
    else return;
    event.preventDefault();
  }
</script>

<div class="nudge">
  <div class="head">
    <span>{t("lyricOffset")}</span>
    <strong class:moved={offset !== 0}>{offsetLabel(offset)}</strong>
    {#if offset !== 0}
      <button type="button" class="reset" onclick={() => setOffset(0)}>{t("lyricOffsetReset")}</button>
    {/if}
  </div>
  <div
    class="rail"
    role="slider"
    tabindex="0"
    aria-label={t("lyricOffset")}
    aria-valuemin={-OFFSET_LIMIT_MS}
    aria-valuemax={OFFSET_LIMIT_MS}
    aria-valuenow={offset}
    aria-valuetext={offsetLabel(offset)}
    onpointerdown={startDrag}
    onkeydown={nudgeKey}
  >
    <span class="zero"></span>
    <span class="fill" style:left="{Math.min(50, at)}%" style:width="{Math.abs(at - 50)}%"></span>
    <span class="knob" style:left="{at}%"></span>
  </div>
  <div class="steps">
    {#each STEPS as step (step)}
      <button type="button" onclick={() => setOffset(offset + step)}>
        {step > 0 ? "+" : "-"}{Math.abs(step) / 1000}
      </button>
    {/each}
  </div>
  <p class="hint">{t("lyricOffsetHint")}</p>
</div>

<style>
  .nudge {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.06);
  }

  .head {
    display: flex;
    gap: 8px;
    align-items: baseline;
    font-size: 12px;
  }

  .head span {
    opacity: 0.7;
  }

  .head strong {
    font-variant-numeric: tabular-nums;
    font-size: 13px;
    transition: color 200ms ease;
  }

  .head strong.moved {
    color: var(--accent, #ff7ab8);
  }

  .reset {
    margin-left: auto;
    padding: 2px 9px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }

  .rail {
    position: relative;
    height: 22px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.07);
    cursor: ew-resize;
    touch-action: none;
    outline: none;
  }

  .rail:focus-visible {
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.35);
  }

  .zero {
    position: absolute;
    top: 4px;
    bottom: 4px;
    left: 50%;
    width: 2px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.35);
    translate: -50% 0;
  }

  .fill {
    position: absolute;
    top: 8px;
    height: 6px;
    border-radius: 999px;
    background: linear-gradient(90deg, var(--accent, #ff7ab8), var(--accent-2, #7ad0ff));
    opacity: 0.8;
  }

  .knob {
    position: absolute;
    top: 3px;
    width: 16px;
    height: 16px;
    border-radius: 999px;
    background: #fff;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
    translate: -50% 0;
    transition: scale 220ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .rail:active .knob {
    scale: 1.2;
  }

  .steps {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }

  .steps button {
    padding: 5px 0;
    border: 0;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    font: inherit;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition: background 160ms ease;
  }

  .steps button:hover {
    background: rgba(255, 255, 255, 0.18);
  }

  .hint {
    margin: 0;
    font-size: 11px;
    opacity: 0.5;
  }
</style>
