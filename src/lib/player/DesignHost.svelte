<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import type { Component } from "svelte";
  import { fade } from "svelte/transition";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { bareView, toggleOnlyView } from "@/lib/stores/bareView.svelte";
  import { ui } from "@/lib/stores/ui.svelte";
  import { viewport } from "@/lib/stores/viewport.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import { designLoaders, floatingDesigns } from "./designs/registry";

  const design = $derived(settingsState.current?.player.design ?? "albums");
  const saved = $derived(settingsState.current?.player.position);
  const position = $derived(saved && (saved.x || saved.y) ? saved : { x: 0.5, y: 0.65 });
  const isFloating = $derived(floatingDesigns.includes(design));
  const isFullBleed = $derived(design === "albums" || design === "albums-dark" || design === "stage");
  const hasOwnEye = $derived(design === "albums" || design === "albums-dark");
  const belowClock = $derived((176 * viewport.player + 10) * viewport.unit);
  let Current = $state<Component | null>(null);

  $effect(() => {
    if (!ui.isLyricsOnly) bareView.isBare = false;
  });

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
  class:hidden={ui.isLyricsOnly}
  style:--u={`${viewport.unit * viewport.player}px`}
  style:--below-clock={`calc(45vh + ${belowClock}px)`}
  style:left={isFloating ? `${position.x * 100}%` : undefined}
  style:top={isFloating ? `${position.y * 100}%` : undefined}
>
  {#if Current}
    <Current />
  {/if}
  {#if !hasOwnEye}
    <span class="eye" class:corner={!isFullBleed}>
      <IconButton
        name="eye"
        label={t("onlyLyrics")}
        size={16}
        onclick={() => toggleOnlyView(ui.panel === "lyrics" || design === "stage")}
      />
    </span>
  {/if}
</div>

{#if ui.isLyricsOnly}
  <div class="only" transition:fade={{ duration: 260 }}>
    {#if !bareView.isBare}
      <div class="stage"><LyricsStage /></div>
    {/if}
    <div class="back">
      <IconButton name="eye" label={t("showPlayer")} size={18} onclick={() => toggleOnlyView(true)} />
    </div>
  </div>
{/if}

<style>
  .host {
    position: fixed;
    right: 0;
    bottom: 5vh;
    left: 0;
    display: grid;
    justify-items: center;
    transition: opacity 260ms ease;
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

  .hidden {
    opacity: 0;
    pointer-events: none;
  }

  .eye {
    --button-box: 28;
    position: fixed;
    right: 18px;
    bottom: 18px;
    z-index: 40;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.35);
    opacity: 0.55;
    transition: opacity 200ms ease;
  }

  .eye.corner {
    position: absolute;
    top: -12px;
    right: -12px;
    bottom: auto;
    opacity: 0;
  }

  .host:not(.floating) .eye.corner {
    right: 18px;
  }

  .host:hover .eye,
  .eye:hover {
    opacity: 1;
  }

  .only {
    position: fixed;
    inset: 12% 10% 8%;
    z-index: 20;
    display: grid;
    grid-template-rows: 1fr auto;
  }

  .stage {
    min-height: 0;
    overflow: hidden;
    font-size: 1.6em;
  }

  .back {
    --button-box: 34;
    display: flex;
    justify-content: center;
    opacity: 0.55;
    transition: opacity 200ms ease;
  }

  .back:hover {
    opacity: 1;
  }
</style>
