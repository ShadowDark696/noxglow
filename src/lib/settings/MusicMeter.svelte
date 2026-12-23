<script lang="ts">
  import type { EdgeSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { artworkPair, hexToHsb, hsbToRgb } from "@/lib/gl/edgeColors";
  import { hitOf, Meter } from "@/lib/gl/edgeMotion";
  import { frameIntervalMs, takeFrame } from "@/lib/perf/frameCap";
  import { beat, followBeat } from "@/lib/stores/beat";
  import { palette } from "@/lib/stores/palette.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";

  interface Props {
    edge: EdgeSettings;
    label: string;
  }

  let { edge, label }: Props = $props();

  const BARS = 14;
  let lit = $state(0);
  let level = 0;

  const colors = $derived.by(() => {
    const isCustom = edge.colorMode === "custom";
    const first = edge.customColors[0] ?? palette.primary;
    const second = edge.customColors[1] ?? palette.accent;
    const [a, b] = isCustom
      ? [hexToHsb(first), hexToHsb(second)]
      : artworkPair(palette.primary, palette.accent);
    const from = hsbToRgb(a);
    const to = edge.twoColors ? hsbToRgb(b) : from;
    return Array.from({ length: BARS }, (_, index) => {
      const share = index / (BARS - 1);
      const rgb = from.map((value, channel) => Math.round((value + (to[channel]! - value) * share) * 255));
      return `rgb(${rgb.join(", ")})`;
    });
  });

  onMount(() => {
    const stopBeat = followBeat();
    const meter = new Meter();
    let last = performance.now();
    let due = 0;
    let frame = requestAnimationFrame(function draw(now) {
      const capped = takeFrame(due, now, frameIntervalMs(settingsState.current?.performance.fpsCap));
      due = capped.due;
      if (capped.draw) {
        const seconds = Math.min((now - last) / 1000, 0.1);
        last = now;
        meter.read(beat, seconds);
        level = Math.max(level * 0.9, hitOf(meter.punch, edge.sensitivity) * BARS);
        lit = Math.ceil(level - 0.05);
      }
      frame = requestAnimationFrame(draw);
    });
    return () => {
      stopBeat();
      cancelAnimationFrame(frame);
    };
  });
</script>

<div class="meter" role="meter" aria-label={label} aria-valuemin={0} aria-valuemax={BARS} aria-valuenow={lit}>
  <span class="caption">{label}</span>
  <div class="bars">
    {#each colors as color, index (index)}
      <i style:background={index < lit ? color : null}></i>
    {/each}
  </div>
</div>

<style>
  .meter {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: 4px 18px;
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .bars {
    display: flex;
    flex: 1;
    gap: 4px;
  }

  i {
    flex: 1;
    height: 10px;
    border-radius: 3px;
    background: rgba(255, 255, 255, 0.08);
    transition: background 90ms linear;
  }
</style>
