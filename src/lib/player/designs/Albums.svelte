<script lang="ts">
  import { fade } from "svelte/transition";
  import { setSettings } from "@/lib/ipc/client";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { toggleCompact, toggleLyricsOnly, togglePanel, ui } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import CoverFlow from "../CoverFlow.svelte";
  import NowCard from "../NowCard.svelte";
  import PanelHost from "../PanelHost.svelte";
  import PlayerBar from "../PlayerBar.svelte";
  import Search from "../Search.svelte";
  import UpNext from "../UpNext.svelte";

  interface Props {
    isDark?: boolean;
    isStage?: boolean;
  }

  let { isDark = false, isStage = false }: Props = $props();

  const hasLyrics = $derived((lyricsState.current?.lines.length ?? 0) > 0);
  const isLyrics = $derived(
    isStage
      ? hasLyrics && ui.panel !== "lyrics"
      : ui.panel === "lyrics" || (ui.panel === "settings" && hasLyrics),
  );
  const isSearching = $derived(ui.panel === "search");
  const edge = $derived(settingsState.current?.edge);

  function toggleEdge(): void {
    if (edge) setSettings({ edge: { ...edge, enabled: !edge.enabled } });
  }
</script>

{#snippet toolsRow()}
  <div class="tools">
    <IconButton name="search" label="Search" size={scaled(16)} onclick={() => togglePanel("search")} />
    {#if hasLyrics}
      <span class="edge" class:off={!ui.isLyricsOnly}>
        <IconButton name="eye" label="Only lyrics" size={scaled(17)} onclick={toggleLyricsOnly} />
      </span>
    {/if}
    <span class="edge" class:off={!edge?.enabled}>
      <IconButton name="target" label="Edge light" size={scaled(17)} onclick={toggleEdge} />
    </span>
    <IconButton
      name={ui.isCompact ? "expand" : "collapse"}
      label="Collapse"
      size={scaled(16)}
      onclick={toggleCompact}
    />
  </div>
{/snippet}

<div class="design" class:dark={isDark} class:stage-layout={isStage}>
  {#if ui.isLyricsOnly && hasLyrics}
    <div class="only" transition:fade={{ duration: 260 }}>
      <div class="only-stage"><LyricsStage /></div>
      <div class="only-tools">
        <IconButton name="eye" label="Show player" size={scaled(18)} onclick={toggleLyricsOnly} />
      </div>
    </div>
  {:else if !ui.isCompact}
    <div class="list" transition:fade={{ duration: 200 }}><UpNext /></div>
  {/if}
  <div class="column" class:gone={ui.isLyricsOnly && hasLyrics}>
    {#if ui.isCompact}
      <div class="slot">{@render toolsRow()}</div>
    {:else if isLyrics}
      <div class="lyrics-mode">
        <NowCard />
        <div class="stage"><LyricsStage /></div>
      </div>
      <div class="slot">{@render toolsRow()}</div>
    {:else}
      <CoverFlow cardSize={206} tools={isSearching ? undefined : toolsRow} />
    {/if}
    {#if isSearching}
      <div class="slot search"><Search shouldFocus /></div>
    {/if}
    <div class="bar"><PlayerBar /></div>
  </div>
  <PanelHost inline={["lyrics", "search"]} />
</div>

<style>
  .gone {
    opacity: 0;
    pointer-events: none;
    transition: opacity 260ms ease;
  }

  .only {
    position: absolute;
    inset: 12% 10% 10%;
    display: grid;
    grid-template-rows: 1fr auto;
    pointer-events: auto;
  }

  .only-stage {
    min-height: 0;
    overflow: hidden;
    font-size: 1.6em;
  }

  .only-tools {
    --button-box: 34;
    display: flex;
    justify-content: center;
    opacity: 0.55;
    transition: opacity 200ms ease;
  }

  .only-tools:hover {
    opacity: 1;
  }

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
    bottom: calc(50% - 288 * var(--u, 1px));
    left: 50%;
    display: grid;
    width: calc(625 * var(--u, 1px));
    transform: translateX(-50%);
    pointer-events: auto;
  }

  .column > :global(.flow) {
    display: grid;
    gap: calc(36 * var(--u, 1px));
  }

  .slot {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    height: calc(34 * var(--u, 1px));
    padding: 0 calc(8 * var(--u, 1px));
  }

  .slot.search {
    display: block;
    margin-top: calc(36 * var(--u, 1px));
    padding: 0;
  }

  .bar {
    margin-top: calc(8 * var(--u, 1px));
  }

  .tools {
    --button-box: 30;
    display: flex;
    gap: calc(17 * var(--u, 1px));
  }

  .edge {
    display: contents;
  }

  .edge.off :global(.icon-button) {
    opacity: 0.45;
  }

  .lyrics-mode {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: calc(30 * var(--u, 1px));
    width: calc(100% + 280 * var(--u, 1px));
    height: calc(300 * var(--u, 1px));
    margin-bottom: calc(36 * var(--u, 1px));
    padding-left: calc(20 * var(--u, 1px));
  }

  .stage {
    min-width: 0;
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .stage-layout .lyrics-mode {
    width: calc(860 * var(--u, 1px));
    height: calc(330 * var(--u, 1px));
    margin-left: calc(60 * var(--u, 1px));
    padding-left: 0;
    gap: calc(48 * var(--u, 1px));
  }

  .stage-layout .stage :global(.lyric-line) {
    text-align: left;
    justify-self: start;
  }

  .stage-layout .stage :global(.stage) {
    justify-items: start;
  }

  .list {
    position: absolute;
    top: calc(50% - 190 * var(--u, 1px));
    left: calc(50% - 501 * var(--u, 1px));
    pointer-events: auto;
  }
</style>
