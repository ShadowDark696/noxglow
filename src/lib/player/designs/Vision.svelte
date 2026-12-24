<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import AlbumTiles from "../AlbumTiles.svelte";
  import PanelHost from "../PanelHost.svelte";
  import ProgressBar from "../ProgressBar.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <section use:glass={{ radius: 28, variant: "panel" }}>
    <AlbumTiles columns={2} tileSize={88} />
  </section>
  <section use:glass={{ radius: 28, variant: "panel" }}>
    <Cover
      url={nowPlaying.track?.artworkUrl ?? null}
      title={nowPlaying.track?.artist ?? ""}
      size={140}
      radius={999}
    />
    <strong>{nowPlaying.track?.artist ?? ""}</strong>
  </section>
  <section class="song" use:glass={{ radius: 28, variant: "panel" }}>
    <Cover
      url={nowPlaying.track?.artworkUrl ?? null}
      title={nowPlaying.track?.title ?? ""}
      size={180}
      radius={20}
    />
    <SongTitle />
    <ProgressBar />
    <TransportControls />
  </section>
  <PanelHost />
</div>

<style>
  .design {
    display: flex;
    align-items: flex-start;
    gap: var(--space-5);
    width: fit-content;
    margin: 0 auto;
  }

  section {
    display: grid;
    justify-items: center;
    gap: var(--space-3);
    padding: var(--space-5);
  }

  strong {
    max-width: 180px;
    text-align: center;
    text-wrap: balance;
    overflow-wrap: anywhere;
  }

  .song {
    width: 260px;
  }
</style>
