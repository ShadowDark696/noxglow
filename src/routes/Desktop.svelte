<script lang="ts">
  import { onMount } from "svelte";
  import Clock from "@/lib/clock/Clock.svelte";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import DesignHost from "@/lib/player/DesignHost.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import "@/styles/glass.css";

  let isReady = $state(false);

  const showClock = $derived(settingsState.current?.clock.enabled ?? true);
  const showPlayer = $derived(settingsState.current?.player.enabled ?? true);

  onMount(() => {
    const stopping = startStores([
      "settings",
      "nowPlaying",
      "palette",
      "beat",
      "lyrics",
      "library",
      "progress",
    ]).then((stop) => {
      if (settingsState.current) applyGlassSettings(settingsState.current.glass);
      isReady = true;
      return stop;
    });
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && closePanel();
    addEventListener("keydown", onKey);
    return () => {
      removeEventListener("keydown", onKey);
      stopping.then((stop) => stop());
    };
  });
</script>

{#if isReady}
  <Backdrop />
  <main class="desktop">
    {#if showClock}
      <div class="clock"><Clock /></div>
    {/if}
    {#if showPlayer}
      <div class="player"><DesignHost /></div>
    {/if}
  </main>
{/if}

<style>
  .desktop {
    display: grid;
    grid-template-rows: 1fr auto;
    height: 100%;
    overflow: hidden;
  }

  .clock {
    display: grid;
    align-items: start;
    justify-items: center;
    padding-top: var(--space-4);
  }

  .player {
    padding-bottom: var(--space-5);
  }
</style>
