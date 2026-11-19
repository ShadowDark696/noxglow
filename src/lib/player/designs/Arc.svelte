<script lang="ts">
  import ArcProgress from "../ArcProgress.svelte";
  import CoverFlow from "../CoverFlow.svelte";
  import PanelHost from "../PanelHost.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <CoverFlow visibleCount={3} cardSize={180} />
  <ArcProgress />
  <SongTitle scale={1.2} />
  <TransportControls />
  <PanelHost />
</div>

<style>
  .design {
    display: grid;
    justify-items: center;
    gap: var(--space-3);
    width: min(900px, 96%);
    margin: 0 auto;
  }
</style>
