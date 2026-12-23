<script lang="ts">
  import type { EffectPreset, EffectsSettings, LimiterSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t, type Key } from "@/lib/i18n/index.svelte";
  import { setSettings } from "@/lib/ipc/client";
  import { frameIntervalMs, takeFrame } from "@/lib/perf/frameCap";
  import { beat, followBeat } from "@/lib/stores/beat";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import {
    bandFrequencies,
    bandRange,
    curveFor,
    curvePath,
    EQ_BANDS,
    formatHz,
    setBandFrequency,
  } from "./eqCurves";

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
    { id: "next-room", label: "fxNextRoom" },
    { id: "custom", label: "fxCustom" },
  ];
  const SHAPES: { id: EffectPreset; label: Key }[] = [
    { id: "nightcore", label: "fxNightcore" },
    { id: "slowed", label: "fxSlowed" },
    { id: "eight-d", label: "fxEightD" },
    { id: "wide-stereo", label: "fxWide" },
    { id: "echo", label: "fxEcho" },
  ];
  const DEFAULTS = {
    preset: "original",
    gains: EQ_BANDS.map(() => 0),
    frequencies: [],
    normalize: false,
    limiter: { enabled: true, ceiling: 1 },
  } satisfies EffectsSettings;

  const effects = $derived(settingsState.current?.effects ?? DEFAULTS);
  const frequencies = $derived(bandFrequencies(effects.frequencies));
  const bands = $derived(
    EQ_BANDS.map((hz, index) => ({
      hz,
      gain: effects.gains[index] ?? 0,
      at: frequencies[index] ?? hz,
      range: bandRange(frequencies, index),
    })),
  );
  const curve = $derived(curveFor(effects.preset, effects.gains));
  const limiter: LimiterSettings = $derived(effects.limiter ?? DEFAULTS.limiter);

  function patch(next: Partial<EffectsSettings>): void {
    setSettings({ effects: { ...DEFAULTS, ...effects, ...next } });
  }

  function choose(preset: EffectPreset): void {
    if (preset === "custom") {
      patch({ preset, gains: effects.gains.length ? effects.gains : DEFAULTS.gains });
      return;
    }
    const shaped = SHAPES.some((shape) => shape.id === preset);
    const gains = shaped ? effects.gains : curveFor(preset, effects.gains);
    patch({ preset, gains });
  }

  function setGain(index: number, value: number): void {
    const gains = EQ_BANDS.map((_, band) => (band === index ? value : (effects.gains[band] ?? 0)));
    patch({ preset: "custom", gains });
  }

  function setFrequency(index: number, input: HTMLInputElement): void {
    const next = setBandFrequency(frequencies, index, Number(input.value));
    const value = next[index] ?? frequencies[index] ?? 0;
    input.value = String(value);
    if (value === frequencies[index]) return;
    patch({ frequencies: next });
  }

  function reset(): void {
    setSettings({ effects: { ...DEFAULTS, gains: [...DEFAULTS.gains] } });
  }

  const BAR_COUNT = 18;
  const PEAK_FALL = 0.012;

  let levels = $state<number[]>(Array.from({ length: BAR_COUNT }, () => 0));
  let peaks = $state<number[]>(Array.from({ length: BAR_COUNT }, () => 0));

  onMount(() => {
    const stopBeat = followBeat();
    let due = 0;
    let frame = requestAnimationFrame(function tick(time) {
      const capped = takeFrame(due, time, frameIntervalMs(settingsState.current?.performance.fpsCap));
      due = capped.due;
      if (capped.draw) {
        levels = levels.map((previous, index) => {
          const ratio = index / (BAR_COUNT - 1);
          const band = ratio < 0.33 ? beat.bass : ratio < 0.66 ? beat.mid : beat.high;
          const wobble = 0.65 + 0.35 * Math.sin(time / 180 + index * 1.7);
          const target = Math.min(1, band * wobble * 1.15);
          return previous + (target - previous) * (target > previous ? 0.55 : 0.12);
        });
        peaks = peaks.map((peak, index) => Math.max(levels[index] ?? 0, peak - PEAK_FALL));
      }
      frame = requestAnimationFrame(tick);
    });
    return () => {
      stopBeat();
      cancelAnimationFrame(frame);
    };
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
    <div class="head">
      <div class="title">
        <strong>{t("fxEqTitle")}</strong>
        <span>{t("fxBands")}</span>
      </div>
      <button type="button" class="reset" onclick={reset}>{t("fxReset")}</button>
    </div>

    <svg class="curve" viewBox="0 0 300 60" preserveAspectRatio="none" aria-hidden="true">
      <line x1="0" y1="30" x2="300" y2="30" />
      <path d={curvePath(curve, 300, 60)} />
    </svg>

    <div class="presets">
      {#each PRESETS as preset (preset.id)}
        <button type="button" class:active={effects.preset === preset.id} onclick={() => choose(preset.id)}>
          <svg viewBox="0 0 40 16" preserveAspectRatio="none" aria-hidden="true">
            <path d={curvePath(curveFor(preset.id, effects.gains), 40, 16)} />
          </svg>
          <span>{t(preset.label)}</span>
        </button>
      {/each}
    </div>

    <div class="gains">
      {#each bands as band, index (band.hz)}
        <label class="gain">
          <input
            type="range"
            min="-12"
            max="12"
            step="1"
            value={band.gain}
            aria-label={`${formatHz(band.at)} Hz`}
            oninput={(event) => setGain(index, Number(event.currentTarget.value))}
          />
          <span class="value">{band.gain > 0 ? `+${band.gain}` : band.gain}</span>
          <label class="hz" title={`${t("fxFrequency")}: ${formatHz(band.at)}`}>
            <input
              type="number"
              min={band.range.min}
              max={band.range.max}
              step="1"
              value={band.at}
              aria-label={`${t("fxFrequency")} ${index + 1}`}
              onchange={(event) => setFrequency(index, event.currentTarget)}
            />
          </label>
        </label>
      {/each}
    </div>

    <div class="chain">
      <label class="toggle">
        <input
          type="checkbox"
          checked={effects.normalize ?? false}
          onchange={(event) => patch({ normalize: event.currentTarget.checked })}
        />
        <span>
          <strong>{t("fxNormalize")}</strong>
          <em>{t("fxNormalizeHint")}</em>
        </span>
      </label>
      <label class="toggle">
        <input
          type="checkbox"
          checked={limiter.enabled}
          onchange={(event) => patch({ limiter: { ...limiter, enabled: event.currentTarget.checked } })}
        />
        <span>
          <strong>{t("fxLimiter")}</strong>
          <em>{t("fxLimiterHint")}</em>
        </span>
      </label>
      <label class="ceiling" class:off={!limiter.enabled}>
        <span>{t("fxCeiling")}</span>
        <input
          type="range"
          min="0.5"
          max="1"
          step="0.05"
          value={limiter.ceiling}
          disabled={!limiter.enabled}
          oninput={(event) => patch({ limiter: { ...limiter, ceiling: Number(event.currentTarget.value) } })}
        />
        <strong>{Math.round(limiter.ceiling * 100)}%</strong>
      </label>
    </div>

    <div class="shapes">
      {#each SHAPES as preset (preset.id)}
        <button type="button" class:active={effects.preset === preset.id} onclick={() => choose(preset.id)}>
          {t(preset.label)}
        </button>
      {/each}
    </div>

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
    gap: 10px;
  }

  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }

  .title {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }

  .title strong {
    font-size: 13px;
    letter-spacing: 0.02em;
  }

  .title span {
    font-size: 11px;
    opacity: 0.55;
  }

  .reset {
    padding: 4px 12px;
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }

  .reset:hover {
    background: rgba(255, 255, 255, 0.22);
  }

  .curve {
    width: 100%;
    height: 46px;
    overflow: visible;
  }

  .curve line {
    stroke: rgba(255, 255, 255, 0.18);
    stroke-width: 1;
  }

  .curve path {
    fill: none;
    stroke: var(--np-accent, #fff);
    stroke-width: 2;
    stroke-linejoin: round;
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
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(92px, 1fr));
    gap: 6px;
  }

  .presets button {
    display: grid;
    gap: 3px;
    padding: 5px 8px 6px;
    border: 0;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    transition:
      background 160ms ease,
      color 160ms ease;
  }

  .presets button svg {
    width: 100%;
    height: 14px;
  }

  .presets button path {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    opacity: 0.75;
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
    height: 84px;
  }

  .gain {
    display: grid;
    grid-template-rows: 1fr auto auto;
    justify-items: center;
    gap: 2px;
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

  .value {
    font-variant-numeric: tabular-nums;
  }

  .hz {
    display: block;
    width: 100%;
    opacity: 0.6;
  }

  .hz input {
    width: 100%;
    min-width: 0;
    padding: 1px 2px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-variant-numeric: tabular-nums;
    text-align: center;
    appearance: textfield;
  }

  .hz input:hover,
  .hz input:focus {
    background: rgba(255, 255, 255, 0.12);
    outline: none;
    opacity: 1;
  }

  .hz input::-webkit-inner-spin-button,
  .hz input::-webkit-outer-spin-button {
    margin: 0;
    -webkit-appearance: none;
  }

  .chain {
    display: grid;
    grid-template-columns: 1fr 1fr 180px;
    gap: 8px;
    align-items: stretch;
  }

  .toggle {
    display: flex;
    gap: 8px;
    align-items: start;
    padding: 8px 10px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.06);
    cursor: pointer;
  }

  .toggle input {
    margin-top: 2px;
    accent-color: var(--np-accent, #fff);
  }

  .toggle span {
    display: grid;
    gap: 2px;
  }

  .toggle strong {
    font-size: 11px;
  }

  .toggle em {
    font-style: normal;
    font-size: 10px;
    opacity: 0.55;
  }

  .ceiling {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 8px;
    align-items: center;
    padding: 0 10px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.06);
    font-size: 11px;
  }

  .ceiling input {
    width: 100%;
    accent-color: var(--np-accent, #fff);
  }

  .ceiling strong {
    font-variant-numeric: tabular-nums;
  }

  .ceiling.off {
    opacity: 0.5;
  }

  .shapes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .shapes button {
    padding: 4px 10px;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2);
  }

  .shapes button.active {
    background: rgba(255, 255, 255, 0.9);
    color: #111;
  }

  .note {
    margin: 0;
    font-size: 11px;
    opacity: 0.55;
  }

  @media (max-width: 720px) {
    .eq {
      grid-template-columns: 1fr;
    }

    .chain {
      grid-template-columns: 1fr;
    }
  }

  @keyframes column-in {
    from {
      opacity: 0;
      transform: translateY(18px) scaleY(0.3);
    }
  }
</style>
