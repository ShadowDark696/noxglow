<script lang="ts">
  import { onMount } from "svelte";
  import { windowLabel } from "@/lib/ipc/client";
  import { EdgeLight } from "@/lib/gl/edgeLight";
  import { liveEdge } from "@/lib/gl/edgeSettings";
  import LyricTicker from "@/lib/gl/LyricTicker.svelte";
  import { mountCanvas } from "@/lib/gl/mountCanvas";
  import { beat, followBeat } from "@/lib/stores/beat";
  import { startStores } from "@/lib/stores/bootstrap";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";
  import { powerState } from "@/lib/stores/power.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";

  const edgeLight = new EdgeLight(() => beat);
  const monitorId = windowLabel().replace(/^edge-?/, "");
  const showTicker = $derived(
    settingsState.current?.edge.style === "ticker" &&
      settingsState.current.edge.enabled &&
      nowPlaying.isPlaying,
  );

  $effect(() => {
    const edge = settingsState.current?.edge;
    if (!edge) return;
    const isMonitorOn = edge.perMonitor[monitorId] !== false;
    edgeLight.setSettings(liveEdge(edge, settingsState.current?.performance, powerState, isMonitorOn));
    edgeLight.setPalette(palette);
  });

  $effect(() => {
    const half = (settingsState.current?.performance.edgeHalfRes ?? false) ? 0.5 : 1;
    edgeLight.setScale(devicePixelRatio * half);
  });

  $effect(() => {
    edgeLight.setPlaying(nowPlaying.isPlaying);
  });

  onMount(() => {
    const resize = () => edgeLight.resize(innerWidth, innerHeight);
    resize();
    addEventListener("resize", resize);
    const stopBeat = followBeat();
    const stopping = startStores(["settings", "nowPlaying", "palette", "lyrics", "progress", "power"]);
    return () => {
      stopBeat();
      removeEventListener("resize", resize);
      edgeLight.destroy();
      stopping.then((stop) => stop());
    };
  });
</script>

<div class="edge" use:mountCanvas={edgeLight.canvas}></div>
{#if showTicker}
  <LyricTicker />
{/if}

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
