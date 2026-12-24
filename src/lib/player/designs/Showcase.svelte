<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import CoverFlow from "../CoverFlow.svelte";
  import PanelHost from "../PanelHost.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
</script>

<div class="design">
  <div class="panel" use:glass={{ radius: 32, variant: "panel" }}>
    <CoverFlow cardSize={170} />
    <div class="lyrics"><LyricsStage /></div>
    <div class="song">
      <SongTitle align="left" scale={1.2} />
      <TransportControls />
    </div>
  </div>
  <PanelHost />
</div>

<style>
  .design {
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    width: 100%;
  }

  .panel {
    display: grid;
    grid-template-columns: 1.2fr 1fr 0.8fr;
    grid-template-rows: minmax(0, 1fr);
    align-items: center;
    gap: var(--space-5);
    width: min(calc(1500 * var(--u, 1px)), 96%);
    height: min(calc(500 * var(--u, 1px)), var(--below-clock));
    padding: var(--space-5);
  }

  .lyrics {
    align-self: stretch;
    min-width: 0;
    min-height: 0;
  }

  .song {
    display: grid;
    gap: var(--space-3);
  }
</style>
