<script lang="ts">
  import type { BeatFrame, EdgeSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { EdgeLight } from "@/lib/gl/edgeLight";
  import { mountCanvas } from "@/lib/gl/mountCanvas";
  import { beat } from "@/lib/stores/beat";
  import { palette } from "@/lib/stores/palette.svelte";

  interface Props {
    settings: EdgeSettings;
  }

  let { settings }: Props = $props();

  const SCREEN_WIDTH = 1920;
  const demo: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: 120 };
  let lastKick = -1;
  let frame = $state<HTMLDivElement>();

  function demoBeat(): BeatFrame {
    if (beat.energy > 0.02) return beat;
    const time = performance.now() / 1000;
    const kick = (1 - ((time * 2) % 1)) ** 3;
    demo.bass = 0.12 + kick * 0.5;
    demo.mid = 0.05 + 0.04 * Math.abs(Math.sin(time * 2.6));
    demo.high = 0.02 + 0.02 * Math.abs(Math.sin(time * 4.3));
    demo.energy = 0.3 + kick * 0.3;
    const index = Math.floor(time * 2);
    demo.onset = index !== lastKick;
    lastKick = index;
    return demo;
  }

  const light = new EdgeLight(demoBeat);

  $effect(() => {
    light.setSettings({ ...settings, enabled: true });
    light.setPalette(palette);
  });

  onMount(() => {
    light.setPlaying(true);
    const observer = new ResizeObserver(([entry]) => {
      if (!entry) return;
      light.setZoom(entry.contentRect.width / SCREEN_WIDTH);
      light.resize(entry.contentRect.width, entry.contentRect.height);
    });
    if (frame) observer.observe(frame);
    return () => {
      observer.disconnect();
      light.destroy();
    };
  });
</script>

<div class="preview" aria-hidden="true">
  <div class="screen" bind:this={frame} use:mountCanvas={light.canvas}></div>
  <span class="label">Live preview</span>
</div>

<style>
  .preview {
    position: sticky;
    top: 0;
    z-index: 2;
    display: grid;
    padding-bottom: 6px;
  }

  .screen {
    position: relative;
    height: 132px;
    overflow: hidden;
    border-radius: 16px;
    background:
      radial-gradient(70% 90% at 30% 20%, oklch(from var(--np-accent) 0.32 c h / 0.6), transparent 70%),
      linear-gradient(160deg, #15131d, #07070a);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.08),
      0 14px 30px -14px rgba(0, 0, 0, 0.8);
  }

  .screen :global(canvas) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .label {
    position: absolute;
    top: 10px;
    left: 14px;
    padding: 3px 9px;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.45);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.75);
  }
</style>
