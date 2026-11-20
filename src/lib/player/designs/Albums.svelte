<script lang="ts">
  import CoverFlow from "../CoverFlow.svelte";
  import PanelHost from "../PanelHost.svelte";
  import PlayerBar from "../PlayerBar.svelte";
  import Search from "../Search.svelte";
  import UpNext from "../UpNext.svelte";

  interface Props {
    isDark?: boolean;
  }

  let { isDark = false }: Props = $props();
</script>

<div class="design" class:dark={isDark}>
  <div class="list"><UpNext /></div>
  <div class="column">
    <CoverFlow />
    <Search />
    <PlayerBar />
  </div>
  <PanelHost />
</div>

<style>
  .design {
    position: fixed;
    inset: 0;
    pointer-events: none;
  }

  .dark {
    filter: saturate(0.8) brightness(0.82);
  }

  .column {
    position: absolute;
    top: calc(50% - 132 * var(--u, 1px));
    left: 50%;
    display: grid;
    gap: calc(16 * var(--u, 1px));
    width: calc(640 * var(--u, 1px));
    transform: translateX(-50%);
    pointer-events: auto;
  }

  .list {
    position: absolute;
    top: calc(50% - 168 * var(--u, 1px));
    left: calc(50% - 600 * var(--u, 1px));
    pointer-events: auto;
  }
</style>
