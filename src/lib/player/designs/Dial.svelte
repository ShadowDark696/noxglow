<script lang="ts">
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import AlbumTiles from "../AlbumTiles.svelte";
  import PanelHost from "../PanelHost.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <div class="disc" class:spinning={nowPlaying.isPlaying}>
    <div class="ring">
      <Cover
        url={nowPlaying.track?.artworkUrl ?? null}
        title={nowPlaying.track?.title ?? ""}
        size={240}
        radius={999}
      />
    </div>
  </div>
  <div class="side">
    <SongTitle align="left" scale={1.3} />
    <TransportControls />
    <AlbumTiles columns={2} tileSize={96} />
  </div>
  <PanelHost />
</div>

<style>
  .design {
    display: flex;
    align-items: center;
    gap: var(--space-6);
    width: fit-content;
    margin: 0 auto;
  }

  .ring {
    padding: 14px;
    border-radius: 50%;
    background: conic-gradient(#e9e9f0, #8f90a0, #f4f4fb, #8f90a0, #e9e9f0);
  }

  .disc.spinning .ring {
    animation: spin 24s linear infinite;
  }

  .side {
    --tiles-above: 130px;
    display: grid;
    max-width: 340px;
    gap: var(--space-4);
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
