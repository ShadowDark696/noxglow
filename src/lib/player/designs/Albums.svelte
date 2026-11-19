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
  <Search />
  <div class="middle">
    <div class="flow"><CoverFlow /></div>
    <UpNext />
  </div>
  <PanelHost />
  <PlayerBar />
</div>

<style>
  .design {
    display: grid;
    justify-items: center;
    gap: var(--space-5);
    width: 100%;
    padding: var(--space-5);
  }

  .dark {
    --np-light: #e8e6f2;
    filter: saturate(0.85) brightness(0.88);
  }

  .middle {
    display: flex;
    align-items: center;
    gap: var(--space-6);
    width: min(1180px, 96%);
  }

  .flow {
    flex: 1;
    min-width: 0;
  }
</style>
