<script lang="ts">
  import type { Component } from "svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { designLoaders, floatingDesigns } from "./designs/registry";

  const design = $derived(settingsState.current?.player.design ?? "albums");
  const position = $derived(settingsState.current?.player.position ?? { x: 0.5, y: 0.5 });
  const isFloating = $derived(floatingDesigns.includes(design));
  const isFullBleed = $derived(design === "albums" || design === "albums-dark" || design === "stage");
  let Current = $state<Component | null>(null);

  $effect(() => {
    let isLive = true;
    designLoaders[design]().then((module) => {
      if (isLive) Current = module.default;
    });
    return () => {
      isLive = false;
    };
  });
</script>

<div
  class="host"
  class:floating={isFloating}
  class:fill={isFullBleed}
  style:left={isFloating ? `${position.x * 100}%` : undefined}
  style:top={isFloating ? `${position.y * 100}%` : undefined}
>
  {#if Current}
    <Current />
  {/if}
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
