<script lang="ts">
  import { onMount } from "svelte";
  import { windowLabel } from "@/lib/ipc/client";
  import { EdgeLight } from "@/lib/gl/edgeLight";
  import LyricTicker from "@/lib/gl/LyricTicker.svelte";
  import { mountCanvas } from "@/lib/gl/mountCanvas";
  import { beat } from "@/lib/stores/beat";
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
    const performance = settingsState.current?.performance;
    const isAllowed = !edge.onlyOnDesktop || powerState.desktopFront;
    const isHeld = (performance?.stillInLowPower ?? true) && powerState.energySaver;
    edgeLight.setSettings({
      ...edge,
      enabled: edge.enabled && isMonitorOn && isAllowed,
      motion: isHeld ? "still" : edge.motion,
    });
    edgeLight.setPalette(palette);
  });

  $effect(() => {
    edgeLight.setScale((settingsState.current?.performance.edgeHalfRes ?? false) ? 0.5 : 1);
  });

  $effect(() => {
    edgeLight.setPlaying(nowPlaying.isPlaying);
  });

  onMount(() => {
    const resize = () => edgeLight.resize(innerWidth, innerHeight);
    resize();
    addEventListener("resize", resize);
    const stopping = startStores([
      "settings",
      "nowPlaying",
      "palette",
      "beat",
      "lyrics",
      "progress",
      "power",
    ]);
    return () => {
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
