<script lang="ts">
  import { onMount } from "svelte";
  import { beat, followBeat } from "@/lib/stores/beat";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";
  import { powerState } from "@/lib/stores/power.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { EdgeLight } from "./edgeLight";
  import { liveEdge } from "./edgeSettings";
  import { mountCanvas } from "./mountCanvas";

  const light = new EdgeLight(() => beat);

  $effect(() => {
    const edge = settingsState.current?.edge;
    if (!edge) return;
    light.setSettings(liveEdge(edge, settingsState.current?.performance, powerState));
    light.setPalette(palette);
  });

  $effect(() => {
    light.setScale((settingsState.current?.performance.edgeHalfRes ?? false) ? 0.5 : 1);
  });

  $effect(() => {
    light.setPlaying(nowPlaying.isPlaying);
  });

  onMount(() => {
    const stopBeat = followBeat();
    const resize = () => light.resize(innerWidth, innerHeight);
    resize();
    addEventListener("resize", resize);
    return () => {
      stopBeat();
      removeEventListener("resize", resize);
      light.destroy();
    };
  });
</script>

<div class="edge" aria-hidden="true" use:mountCanvas={light.canvas}></div>

<style>
  .edge {
    position: fixed;
    inset: 0;
    pointer-events: none;
  }

  .edge :global(canvas) {
    width: 100%;
    height: 100%;
  }
</style>
