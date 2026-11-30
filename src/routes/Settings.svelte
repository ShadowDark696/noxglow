<script lang="ts">
  import { onMount } from "svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import SettingsPanel from "@/lib/settings/SettingsPanel.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import "@/styles/glass.css";

  let isReady = $state(false);
  onMount(() => {
    const stopping = startStores(["settings", "nowPlaying", "palette", "beat"]).then((stop) => {
      if (settingsState.current) applyGlassSettings(settingsState.current.glass);
      isReady = true;
      return stop;
    });
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

<div class="canvas">
  {#if nowPlaying.track?.artworkUrl}
    <img src={nowPlaying.track.artworkUrl} alt="" />
  {/if}
</div>
{#if isReady}
  <Backdrop still />
  <main><SettingsPanel fill /></main>
{/if}

<style>
  .canvas {
    position: fixed;
    inset: 0;
    z-index: -3;
    overflow: hidden;
    background: radial-gradient(circle at 30% 20%, #26203a, #0c0b12 70%);
  }

  .canvas img {
    position: absolute;
    inset: -10%;
    width: 120%;
    height: 120%;
    object-fit: cover;
    filter: blur(60px) saturate(1.3) brightness(0.45);
    will-change: transform;
  }

  main {
    height: 100vh;
    padding: var(--space-4);
  }
</style>
