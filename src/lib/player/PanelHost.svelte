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

  let host = $state<HTMLDivElement>();
  let above = $state(false);

  $effect(() => {
    const element = host;
    const panel = element?.firstElementChild;
    if (!element || !(panel instanceof HTMLElement) || centered || ui.panel === "lyrics") {
      above = false;
      return;
    }
    const place = () => {
      const unit = parseFloat(getComputedStyle(element).getPropertyValue("--u")) || 1;
      above = innerHeight / 2 + 282 * unit + panel.offsetHeight > innerHeight * 0.98;
    };
    const observer = new ResizeObserver(place);
    observer.observe(panel);
    addEventListener("resize", place);
    place();
    return () => {
      observer.disconnect();
      removeEventListener("resize", place);
    };
  });
</script>

{#key panelKey}
  {#if hosted.includes(ui.panel)}
    <div
      bind:this={host}
      class="host"
      class:below={!centered}
      class:above={!centered && above}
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

  .host.below.above {
    top: 2vh;
    bottom: calc(50% - 130 * var(--u, 1px));
    grid-template-rows: minmax(0, 1fr);
    align-items: end;
  }

  .host.below.above > :global(*) {
    max-height: 100%;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.18) transparent;
    background-color: rgb(8 8 12 / 0.78);
    border-radius: 28px;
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
