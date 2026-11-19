<script lang="ts">
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { designLoaders, floatingDesigns } from "./designs/registry";

  const design = $derived(settingsState.current?.player.design ?? "albums");
  const position = $derived(settingsState.current?.player.position ?? { x: 0.5, y: 0.5 });
  const isFloating = $derived(floatingDesigns.includes(design));
  const loading = $derived(designLoaders[design]());
</script>

<div
  class="host"
  class:floating={isFloating}
  style:left={isFloating ? `${position.x * 100}%` : undefined}
  style:top={isFloating ? `${position.y * 100}%` : undefined}
>
  {#await loading then module}
    {@const Design = module.default}
    <Design />
  {/await}
</div>

<style>
  .host {
    display: grid;
    justify-items: center;
    width: 100%;
  }

  .floating {
    position: fixed;
    width: auto;
    transform: translate(-50%, -50%);
  }
</style>
