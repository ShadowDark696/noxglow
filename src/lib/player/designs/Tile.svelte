<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import PanelHost from "../PanelHost.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <div class="card" use:glass={{ radius: 32, variant: "panel" }}>
    <Cover
      url={nowPlaying.track?.artworkUrl ?? null}
      title={nowPlaying.track?.artist ?? ""}
      size="100%"
      radius={24}
    />
    <SongTitle align="left" />
    <TransportControls />
  </div>
  <PanelHost />
</div>

<style>
  .design {
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    margin: 0 auto;
  }

  .card {
    display: grid;
    gap: var(--space-3);
    width: 300px;
    padding: var(--space-4);
  }
</style>
