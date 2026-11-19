<script lang="ts">
  import CoverFlow from "../CoverFlow.svelte";
  import PanelHost from "../PanelHost.svelte";
  import PlayerBar from "../PlayerBar.svelte";
  import UpNext from "../UpNext.svelte";

  interface Props {
    isDark?: boolean;
  }

  let { isDark = false }: Props = $props();
</script>

<div class="design" class:dark={isDark}>
  <div class="list"><UpNext /></div>
  <div class="column">
    <CoverFlow cardSize={236} />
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
    top: 37vh;
    left: 50%;
    display: grid;
    gap: var(--space-4);
    width: min(780px, 50vw);
    transform: translateX(-50%);
    pointer-events: auto;
  }

  .list {
    position: absolute;
    top: 27vh;
    left: calc(50% - min(390px, 25vw) - 235px);
    pointer-events: auto;
  }
</style>
