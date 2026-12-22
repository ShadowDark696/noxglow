<script lang="ts">
  import type { EdgeSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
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
      const gl = light.canvas.getContext("webgl2") ?? light.canvas.getContext("webgl");
      gl?.getExtension("WEBGL_lose_context")?.loseContext();
    };
  });
</script>

<div
  class="rim"
  aria-hidden="true"
  bind:this={frame}
  use:mountCanvas={light.canvas}
  transition:fade={{ duration: 420 }}
></div>

<style>
  .rim {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .rim :global(canvas) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
