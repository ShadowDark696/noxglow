<script lang="ts">
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import PanelHost from "../PanelHost.svelte";
  import SongTitle from "../SongTitle.svelte";
  import TransportControls from "../TransportControls.svelte";
  import UpNext from "../UpNext.svelte";
  import { trioOf } from "../shelf";

  const trio = $derived(trioOf(library.albums, library.upNext, nowPlaying.track));
  const middle = $derived(trio.length === 1 ? 0 : 1);
</script>

<div class="design">
  <div class="stage">
    <div class="light"></div>
    {#each trio as item, index (item.id)}
      <div class="slot" style:--tilt="{(index - middle) * 6}deg">
        <Cover url={item.artworkUrl} title={item.title} size={index === middle ? 210 : 170} radius={16} />
      </div>
    {/each}
  </div>
  <div class="side">
    <SongTitle align="left" scale={1.3} />
    <TransportControls />
    <UpNext />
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

  .stage {
    position: relative;
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
  }

  .light {
    position: absolute;
    left: 50%;
    top: -50px;
    width: 320px;
    height: 320px;
    transform: translateX(-50%);
    border-radius: 50%;
    background: radial-gradient(circle, var(--np-accent), transparent 68%);
    opacity: 0.55;
    z-index: -1;
  }

  .slot {
    transform: rotate(var(--tilt));
  }

  .side {
    --list-height: calc(var(--below-clock) - 110px - 62 * var(--u, 1px));
    display: grid;
    max-width: 340px;
    gap: var(--space-3);
  }
</style>
