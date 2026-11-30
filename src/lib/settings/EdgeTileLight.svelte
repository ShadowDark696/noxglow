<script lang="ts">
  import type { EdgeSettings, EdgeStyle } from "@shared/contract";
  import { onMount } from "svelte";
  import { createDemoBeat } from "@/lib/gl/demoBeat";
  import { EdgeLight } from "@/lib/gl/edgeLight";
  import { mountCanvas } from "@/lib/gl/mountCanvas";
  import { palette } from "@/lib/stores/palette.svelte";

  interface Props {
    settings: EdgeSettings;
    style: EdgeStyle;
  }

  let { settings, style }: Props = $props();

  const SCREEN_WIDTH = 1920;
  const light = new EdgeLight(createDemoBeat());
  let host = $state<HTMLSpanElement>();

  $effect(() => {
    light.setSettings({ ...settings, style, place: "all", enabled: true });
    light.setPalette(palette);
  });

  onMount(() => {
    light.setScale(1.5);
    light.setPlaying(true);
    const observer = new ResizeObserver(([entry]) => {
      if (!entry) return;
      light.setZoom(entry.contentRect.width / SCREEN_WIDTH);
      light.resize(entry.contentRect.width, entry.contentRect.height);
    });
    if (host) observer.observe(host);
    return () => {
      observer.disconnect();
      light.destroy();
      const gl = light.canvas.getContext("webgl2") ?? light.canvas.getContext("webgl");
      gl?.getExtension("WEBGL_lose_context")?.loseContext();
    };
  });
</script>

<span class="live" bind:this={host} use:mountCanvas={light.canvas}></span>

<style>
  .live {
    position: absolute;
    inset: 0;
  }

  .live :global(canvas) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
