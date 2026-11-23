<script lang="ts">
  import { onMount } from "svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { openSettings } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import ProgressBar from "@/lib/player/ProgressBar.svelte";
  import SongTitle from "@/lib/player/SongTitle.svelte";
  import SourcePicker from "@/lib/player/SourcePicker.svelte";
  import TransportControls from "@/lib/player/TransportControls.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import "@/styles/glass.css";

  let isReady = $state(false);

  onMount(() => {
    const stopping = startStores(["settings", "nowPlaying", "palette", "beat", "progress"]).then((stop) => {
      if (settingsState.current) applyGlassSettings(settingsState.current.glass);
      isReady = true;
      return stop;
    });
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

{#if isReady}
  <Backdrop />
  <main class="tray" use:glass={{ radius: 24, variant: "menu" }}>
    <div class="now">
      <Cover
        url={nowPlaying.track?.artworkUrl ?? null}
        title={nowPlaying.track?.title ?? ""}
        size={72}
        radius={14}
      />
      <SongTitle align="left" />
      <IconButton name="settings" label={t("openSettings")} onclick={() => void openSettings()} />
    </div>
    <ProgressBar />
    <TransportControls />
    <h3>{t("source")}</h3>
    <SourcePicker />
  </main>
{/if}

<style>
  .tray {
    display: grid;
    gap: var(--space-3);
    height: 100%;
    padding: var(--space-4);
    overflow: hidden;
  }

  .now :global(.song-title) {
    flex: 1;
    min-width: 0;
  }

  .now {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  h3 {
    margin: 0;
    font-size: 12px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    opacity: 0.7;
  }
</style>
