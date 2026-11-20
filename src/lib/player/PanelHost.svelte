<script lang="ts">
  import { fly } from "svelte/transition";
  import { glass } from "@/lib/glass/glassAction";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import { ui } from "@/lib/stores/ui.svelte";
  import Equalizer from "./Equalizer.svelte";
  import PlaylistsPanel from "./PlaylistsPanel.svelte";
  import Search from "./Search.svelte";
  import UpNext from "./UpNext.svelte";

  interface Props {
    inline?: string[];
  }

  let { inline = [] }: Props = $props();

  const hosted = $derived(
    ["queue", "equalizer", "search", "playlists", "lyrics"].filter((name) => !inline.includes(name)),
  );
</script>

{#key ui.panel}
  {#if hosted.includes(ui.panel)}
    <div
      class="host"
      class:below={ui.panel !== "lyrics"}
      in:fly={{ y: 16, duration: 240 }}
      out:fly={{ y: 16, duration: 120 }}
    >
      {#if ui.panel === "queue"}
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

  .host.below {
    top: calc(50% + 282 * var(--u, 1px));
    bottom: auto;
  }

  .host > :global(*) {
    pointer-events: auto;
  }

  .lyrics {
    width: min(900px, 92vw);
  }
</style>
