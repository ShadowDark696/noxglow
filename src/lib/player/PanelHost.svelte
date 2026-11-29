<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import SettingsPanel from "@/lib/settings/SettingsPanel.svelte";
  import { closePanel, ui } from "@/lib/stores/ui.svelte";
  import { popIn, popOut } from "@/lib/ui/motion";
  import ArtistPanel from "./ArtistPanel.svelte";
  import Equalizer from "./Equalizer.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import LyricSearch from "./LyricSearch.svelte";
  import PlaylistsPanel from "./PlaylistsPanel.svelte";
  import Search from "./Search.svelte";
  import UpNext from "./UpNext.svelte";

  interface Props {
    inline?: string[];
  }

  let { inline = [] }: Props = $props();

  const centered = $derived(ui.panel === "settings" || ui.panel === "lyric-search");
  const panelKey = $derived(`${ui.panel}:${ui.artist}`);
  const hosted = $derived(
    [
      "queue",
      "equalizer",
      "search",
      "playlists",
      "lyrics",
      "settings",
      "lyric-search",
      "history",
      "artist",
    ].filter((name) => !inline.includes(name)),
  );
</script>

{#key panelKey}
  {#if hosted.includes(ui.panel)}
    <div
      class="host"
      class:below={!centered}
      class:fill={ui.panel === "lyrics"}
      class:center={centered}
      in:popIn={{ y: 24, origin: centered ? "center" : "bottom center" }}
      out:popOut
    >
      {#if ui.panel === "queue"}
        <UpNext />
      {:else if ui.panel === "equalizer"}
        <Equalizer />
      {:else if ui.panel === "history"}
        <HistoryPanel />
      {:else if ui.panel === "artist"}
        <ArtistPanel />
      {:else if ui.panel === "lyric-search"}
        <LyricSearch />
      {:else if ui.panel === "search"}
        <Search />
      {:else if ui.panel === "playlists"}
        <PlaylistsPanel />
      {:else if ui.panel === "settings"}
        <SettingsPanel onclose={closePanel} />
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

  .host.center {
    top: 0;
    bottom: 0;
    z-index: 40;
    align-content: center;
  }

  .host > :global(*) {
    pointer-events: auto;
  }

  .host.below.fill {
    bottom: 2vh;
  }

  .lyrics {
    width: min(900px, 92vw);
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }
</style>
