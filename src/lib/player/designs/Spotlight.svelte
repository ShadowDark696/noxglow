<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import AlbumTiles from "../AlbumTiles.svelte";
  import PanelHost from "../PanelHost.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <div class="head">
    <h1>{nowPlaying.track?.title ?? t("nothingPlaying")}</h1>
    <p>{nowPlaying.track?.artist ?? ""}</p>
    <TransportControls />
  </div>
  <Cover
    url={nowPlaying.track?.artworkUrl ?? null}
    title={nowPlaying.track?.title ?? ""}
    size={260}
    radius={24}
  />
  <AlbumTiles columns={2} tileSize={110} />
  <PanelHost />
</div>

<style>
  .design {
    display: flex;
    align-items: center;
    gap: var(--space-6);
    width: min(1100px, 96%);
    margin: 0 auto;
  }

  .head {
    display: grid;
    flex: 1;
    gap: var(--space-3);
    min-width: 0;
  }

  h1 {
    margin: 0;
    display: -webkit-box;
    overflow: hidden;
    padding-bottom: 0.12em;
    font-size: clamp(36px, 5vw, 76px);
    line-height: 1;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  p {
    overflow: hidden;
    margin: 0;
    opacity: 0.7;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
