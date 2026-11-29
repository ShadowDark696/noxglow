<script lang="ts">
  import { onMount } from "svelte";
  import Clock from "@/lib/clock/Clock.svelte";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import ConflictPrompt from "@/lib/player/ConflictPrompt.svelte";
  import DesignHost from "@/lib/player/DesignHost.svelte";
  import LibraryToast from "@/lib/player/LibraryToast.svelte";
  import SongMenu from "@/lib/player/SongMenu.svelte";
  import Stickers from "@/lib/player/Stickers.svelte";
  import WelcomeTour from "@/lib/player/WelcomeTour.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel, ui } from "@/lib/stores/ui.svelte";
  import { playerScale, viewport } from "@/lib/stores/viewport.svelte";
  import type { StickerSpot } from "@shared/contract";
  import "@/styles/glass.css";

  let isReady = $state(false);

  const showClock = $derived(settingsState.current?.clock.enabled ?? true);
  const showPlayer = $derived(settingsState.current?.player.enabled ?? true);
  const stickerSpots = $derived<StickerSpot[]>([
    ...(showPlayer ? (["player"] as const) : []),
    ...(showClock ? (["clock"] as const) : []),
    ...(ui.panel === "queue" ? (["playlist"] as const) : []),
  ]);

  $effect(() => {
    const player = settingsState.current?.player;
    viewport.player = playerScale(player?.size ?? 0.45);
    const brightness = 0.7 + 0.5 * (player?.glassBrightness ?? 0.6);
    document.documentElement.style.setProperty("--glass-brightness", String(brightness));
  });

  onMount(() => {
    const stopping = startStores([
      "settings",
      "nowPlaying",
      "palette",
      "beat",
      "lyrics",
      "library",
      "progress",
      "wallpaper",
      "viewport",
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
      <div class="clock" class:aside={ui.panel === "lyrics"}><Clock /></div>
    {/if}
    {#if showPlayer}
      <DesignHost />
    {/if}
    <Stickers spots={stickerSpots} />
    <SongMenu />
    <LibraryToast />
    <ConflictPrompt />
    <WelcomeTour />
  </main>
{/if}

<style>
  .desktop {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .clock {
    position: absolute;
    top: calc(50% - 392 * var(--u, 1px));
    right: 0;
    left: 0;
    display: grid;
    justify-items: center;
    pointer-events: none;
    transition: translate 420ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .clock.aside {
    translate: calc(90 * var(--u, 1px)) 0;
  }
</style>
