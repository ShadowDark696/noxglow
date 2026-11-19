<script lang="ts">
  import CoverFlow from "../CoverFlow.svelte";
  import PanelHost from "../PanelHost.svelte";
  import ProgressBar from "../ProgressBar.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <SongTitle scale={1.5} />
  <CoverFlow visibleCount={7} cardSize={120} />
  <div class="line"><ProgressBar showTimes={false} /></div>
  <TransportControls />
  <PanelHost />
</div>

<style>
  .design {
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    width: min(1000px, 96%);
    margin: 0 auto;
  }

  .line {
    width: min(420px, 80%);
    filter: drop-shadow(0 0 10px var(--np-accent));
  }
</style>
