<script lang="ts">
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { designLoaders, floatingDesigns } from "./designs/registry";

  const design = $derived(settingsState.current?.player.design ?? "albums");
  const position = $derived(settingsState.current?.player.position ?? { x: 0.5, y: 0.5 });
  const isFloating = $derived(floatingDesigns.includes(design));
  const isFullBleed = $derived(design === "albums" || design === "albums-dark" || design === "stage");
  const loading = $derived(designLoaders[design]());
</script>

<div
  class="host"
  class:floating={isFloating}
  class:fill={isFullBleed}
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
    position: fixed;
    right: 0;
    bottom: 5vh;
    left: 0;
    display: grid;
    justify-items: center;
  }

  .fill {
    inset: 0;
  }

  .floating {
    right: auto;
    bottom: auto;
    width: auto;
    transform: translate(-50%, -50%);
  }
</style>
