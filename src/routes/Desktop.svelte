<script lang="ts">
  import { onMount } from "svelte";
  import Clock from "@/lib/clock/Clock.svelte";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import ShareEdge from "@/lib/gl/ShareEdge.svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import AutoVoiceSync from "@/lib/player/AutoVoiceSync.svelte";
  import BrowserHint from "@/lib/player/BrowserHint.svelte";
  import ConflictPrompt from "@/lib/player/ConflictPrompt.svelte";
  import DesignHost from "@/lib/player/DesignHost.svelte";
  import GuestInbox from "@/lib/player/GuestInbox.svelte";
  import QueueRescue from "@/lib/player/QueueRescue.svelte";
  import LibraryToast from "@/lib/player/LibraryToast.svelte";
  import SongMenu from "@/lib/player/SongMenu.svelte";
  import Stickers from "@/lib/player/Stickers.svelte";
  import WelcomeTour from "@/lib/player/WelcomeTour.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { showsOwnWallpaper } from "@/lib/stores/ownWallpaper";
  import { powerState } from "@/lib/stores/power.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { shareEdge } from "@/lib/stores/shareEdge.svelte";
  import { closePanel, ui } from "@/lib/stores/ui.svelte";
  import { playerScale, viewport } from "@/lib/stores/viewport.svelte";
  import type { StickerSpot } from "@shared/contract";
  import "@/styles/glass.css";
  import "@/styles/quality.css";

  let isReady = $state(false);

  const showClock = $derived(settingsState.current?.clock.enabled ?? true);
  const showPlayer = $derived(settingsState.current?.player.enabled ?? true);
  const clockRoom = $derived(viewport.height / 2 - (176 * viewport.player + 22));
  const wallpaper = $derived(settingsState.current?.wallpaper);
  const isCovered = $derived((settingsState.current?.performance.singleVideo ?? true) && showPlayer);
  const quality = $derived.by(() => {
    const performance = settingsState.current?.performance;
    const unplugged = powerState.onBattery || powerState.energySaver;
    if (performance?.batterySaver && unplugged) return "light";
    return performance?.visualQuality ?? "balanced";
  });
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

  $effect(() => {
    document.documentElement.dataset.quality = quality;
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
      "power",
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
  <Backdrop scene={showsOwnWallpaper() && isCovered} dim={0.8 * (wallpaper?.darkness ?? 0.5)} />
  {#if shareEdge.on}
    <ShareEdge />
  {/if}
  <main class="desktop" style:--player={viewport.player}>
    {#if showClock}
      <div class="clock"><Clock room={clockRoom} /></div>
    {/if}
    {#if showPlayer}
      <DesignHost />
    {/if}
    <Stickers spots={stickerSpots} />
    <SongMenu />
    <LibraryToast />
    <ConflictPrompt />
    <BrowserHint />
    <GuestInbox />
    <QueueRescue />
    <WelcomeTour />
  </main>
  <AutoVoiceSync />
{/if}

<style>
  .desktop {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .clock {
    position: absolute;
    right: 0;
    bottom: calc(50% + (176 * var(--player, 1) + 22) * var(--u, 1px));
    left: 0;
    display: grid;
    justify-items: center;
    pointer-events: none;
  }
</style>
