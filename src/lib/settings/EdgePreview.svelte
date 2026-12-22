<script lang="ts">
  import type { EdgeSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { createDemoBeat } from "@/lib/gl/demoBeat";
  import { EdgeLight } from "@/lib/gl/edgeLight";
  import { mountCanvas } from "@/lib/gl/mountCanvas";
  import { palette } from "@/lib/stores/palette.svelte";

  interface Props {
    settings: EdgeSettings;
  }

  let { settings }: Props = $props();

  const SCREEN_WIDTH = 1920;
  let frame = $state<HTMLDivElement>();

  const light = new EdgeLight(createDemoBeat());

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
  <span class="label">{t("livePreview")}</span>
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
