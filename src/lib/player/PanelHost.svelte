<script lang="ts">
  import { fly } from "svelte/transition";
  import { glass } from "@/lib/glass/glassAction";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import { ui } from "@/lib/stores/ui.svelte";
  import Equalizer from "./Equalizer.svelte";
  import PlaylistsPanel from "./PlaylistsPanel.svelte";
  import Search from "./Search.svelte";
  import SleepMenu from "./SleepMenu.svelte";
  import SourcePicker from "./SourcePicker.svelte";
  import UpNext from "./UpNext.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";
</script>

{#key ui.panel}
  {#if ui.panel !== "none"}
    <div class="host" in:fly={{ y: 16, duration: 240 }} out:fly={{ y: 16, duration: 120 }}>
      {#if ui.panel === "source"}
        <SourcePicker />
      {:else if ui.panel === "volume"}
        <div class="volume" use:glass={{ radius: 999, variant: "menu" }}><VolumeSlider /></div>
      {:else if ui.panel === "sleep"}
        <SleepMenu />
      {:else if ui.panel === "queue"}
        <UpNext />
      {:else if ui.panel === "equalizer"}
        <Equalizer />
      {:else if ui.panel === "search"}
        <Search />
      {:else if ui.panel === "playlists"}
        <PlaylistsPanel />
      {:else if ui.panel === "lyrics"}
        <div class="lyrics" use:glass={{ radius: 28, variant: "menu" }}>
          <LyricsStage />
        </div>
      {/if}
    </div>
  {/if}
{/key}

<style>
  .host {
    position: fixed;
    right: 0;
    bottom: 2vh;
    left: 0;
    z-index: 20;
    display: grid;
    justify-items: center;
    pointer-events: none;
  }

  .host > :global(*) {
    pointer-events: auto;
  }

  .volume {
    padding: var(--space-3) var(--space-5);
  }

  .lyrics {
    width: min(900px, 92vw);
  }
</style>
