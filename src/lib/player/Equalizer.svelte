<script lang="ts">
  import type { EffectPreset } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t, type Key } from "@/lib/i18n/index.svelte";
  import { setSettings } from "@/lib/ipc/client";
  import { beat } from "@/lib/stores/beat";
  import { settingsState } from "@/lib/stores/settings.svelte";

  const PRESETS: { id: EffectPreset; label: Key }[] = [
    { id: "original", label: "fxOriginal" },
    { id: "bass-boost", label: "fxBassBoost" },
    { id: "treble", label: "fxTreble" },
    { id: "vocal", label: "fxVocal" },
    { id: "acoustic", label: "fxAcoustic" },
    { id: "electronic", label: "fxElectronic" },
    { id: "hip-hop", label: "fxHipHop" },
    { id: "pop", label: "fxPop" },
    { id: "rock", label: "fxRock" },
    { id: "late-night", label: "fxLateNight" },
    { id: "nightcore", label: "fxNightcore" },
    { id: "slowed", label: "fxSlowed" },
    { id: "eight-d", label: "fxEightD" },
    { id: "next-room", label: "fxNextRoom" },
    { id: "wide-stereo", label: "fxWide" },
    { id: "echo", label: "fxEcho" },
    { id: "custom", label: "fxCustom" },
  ];
  const BANDS = ["32", "64", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

  const effects = $derived(
    settingsState.current?.effects ?? { preset: "original" as EffectPreset, gains: [] },
  );

  function choose(preset: EffectPreset) {
    setSettings({ effects: { ...effects, preset } });
  }

  function setGain(index: number, value: number) {
    const gains = BANDS.map((_, band) => (band === index ? value : (effects.gains[band] ?? 0)));
    setSettings({ effects: { preset: "custom", gains } });
  }

  const BAR_COUNT = 18;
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
  <div class="controls">
    <div class="presets">
      {#each PRESETS as preset (preset.id)}
        <button type="button" class:active={effects.preset === preset.id} onclick={() => choose(preset.id)}>
          {t(preset.label)}
        </button>
      {/each}
    </div>
    {#if effects.preset === "custom"}
      <div class="gains">
        {#each BANDS as band, index (band)}
          <label class="gain">
            <input
              type="range"
              min="-12"
              max="12"
              step="1"
              value={effects.gains[index] ?? 0}
              oninput={(event) => setGain(index, Number(event.currentTarget.value))}
            />
            <span>{band}</span>
          </label>
        {/each}
      </div>
    {/if}
    <p class="note">{t("fxNote")}</p>
  </div>
</div>

<style>
  .eq {
    display: grid;
    grid-template-columns: 180px 1fr;
    gap: 18px;
    align-items: start;
    width: min(920px, 94vw);
    padding: var(--space-4);
    color: #fff;
  }

  .controls {
    display: grid;
    gap: 8px;
  }

  .bars {
    display: flex;
    align-items: flex-end;
    gap: 3px;
    height: 104px;
    margin-bottom: 30px;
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

  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .presets button {
    padding: 5px 11px;
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background 160ms ease,
      color 160ms ease;
  }

  .presets button:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  .presets button.active {
    background: #fff;
    color: #111;
  }

  .gains {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    gap: 4px;
    height: 70px;
  }

  .gain {
    display: grid;
    grid-template-rows: 1fr auto;
    justify-items: center;
    gap: 4px;
    font-size: 10px;
    opacity: 0.85;
  }

  .gain input {
    width: 56px;
    height: 16px;
    margin: 0;
    transform: rotate(-90deg);
    transform-origin: center;
    accent-color: var(--np-accent, #fff);
    align-self: center;
  }

  .note {
    margin: 0;
    font-size: 11px;
    opacity: 0.55;
  }

  @keyframes column-in {
    from {
      opacity: 0;
      transform: translateY(18px) scaleY(0.3);
    }
  }
</style>
