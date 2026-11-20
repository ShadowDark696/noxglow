<script lang="ts">
  import { like, next, playPause, previous, setRepeat, setShuffle } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import { fly } from "svelte/transition";
  import ProgressBar from "./ProgressBar.svelte";
  import SleepMenu from "./SleepMenu.svelte";
  import SourcePicker from "./SourcePicker.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  const track = $derived(nowPlaying.track);
  const nextRepeat = { off: "all", all: "one", one: "off" } as const;
</script>

<div class="wrap">
  <div class="bar" use:glass={{ radius: 999, variant: "menu" }}>
    <button
      class="source"
      aria-label={t("source")}
      class:open={ui.panel === "source"}
      onclick={() => togglePanel("source")}
    >
      <Icon name="music" size={scaled(15)} />
    </button>
    <div class="transport">
      <IconButton
        name="shuffle"
        label="Shuffle"
        size={scaled(14)}
        isActive={nowPlaying.shuffle}
        onclick={() => setShuffle(!nowPlaying.shuffle)}
      />
      <IconButton name="previous" label="Previous" size={scaled(20)} isFilled onclick={previous} />
      <IconButton
        name={nowPlaying.isPlaying ? "pause" : "play"}
        label={nowPlaying.isPlaying ? "Pause" : "Play"}
        size={scaled(22)}
        isFilled
        hasGlass
        onclick={playPause}
      />
      <IconButton name="next" label="Next" size={scaled(20)} isFilled onclick={next} />
      <IconButton
        name={nowPlaying.repeat === "one" ? "repeat-one" : "repeat"}
        label="Repeat"
        size={scaled(14)}
        isActive={nowPlaying.repeat !== "off"}
        onclick={() => setRepeat(nextRepeat[nowPlaying.repeat])}
      />
    </div>
    <div class="now">
      <Cover
        url={track?.artworkUrl ?? null}
        title={track?.title ?? ""}
        size={scaled(42)}
        radius={scaled(10)}
      />
      <div class="meta">
        <strong>{track?.title ?? t("nothingPlaying")}</strong>
        <span>{track ? `${track.artist} - ${track.album}` : ""}</span>
        <ProgressBar showTimes={false} />
      </div>
    </div>
    <div class="actions">
      <IconButton name="heart" label="Like" size={scaled(15)} onclick={() => track && like(track.id)} />
      <IconButton name="more" label="More" size={scaled(15)} onclick={() => togglePanel("playlists")} />
      <IconButton
        name="lyrics"
        label={t("lyrics")}
        size={scaled(16)}
        isActive={ui.panel === "lyrics"}
        onclick={() => togglePanel("lyrics")}
      />
      <IconButton
        name="queue"
        label={t("queue")}
        size={scaled(16)}
        isActive={ui.panel === "queue"}
        onclick={() => togglePanel("queue")}
      />
      <IconButton
        name="moon"
        label={t("sleepTimer")}
        size={scaled(16)}
        isActive={ui.panel === "sleep"}
        onclick={() => togglePanel("sleep")}
      />
      <IconButton name="volume" label="Volume" size={scaled(16)} onclick={() => togglePanel("volume")} />
    </div>
  </div>
  {#if ui.panel === "source"}
    <div class="pop left" in:fly={{ y: -8, duration: 200 }}><SourcePicker /></div>
  {:else if ui.panel === "sleep"}
    <div class="pop right" in:fly={{ y: -8, duration: 200 }}><SleepMenu /></div>
  {:else if ui.panel === "volume"}
    <div class="pop right" in:fly={{ y: -8, duration: 200 }}>
      <div class="volume" use:glass={{ radius: 999, variant: "menu" }}><VolumeSlider /></div>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }

  .pop {
    position: absolute;
    top: calc(100% + 10 * var(--u, 1px));
    z-index: 40;
  }

  .pop.left {
    left: 0;
  }

  .pop.right {
    right: 0;
  }

  .volume {
    padding: calc(12 * var(--u, 1px)) calc(22 * var(--u, 1px));
  }

  .bar {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u, 1px));
    height: calc(68 * var(--u, 1px));
    padding: 0 calc(16 * var(--u, 1px)) 0 calc(12 * var(--u, 1px));
    color: var(--np-light);
  }

  .source {
    display: grid;
    place-items: center;
    width: calc(34 * var(--u, 1px));
    height: calc(34 * var(--u, 1px));
    flex: none;
    border: 0;
    border-radius: 50%;
    background: var(--np-primary);
    box-shadow: none;
    color: #fff;
    cursor: pointer;
    transition: transform var(--duration-fast) var(--ease-out);
  }

  .source:hover,
  .source.open {
    transform: scale(1.1);
  }

  .transport {
    display: flex;
    align-items: center;
  }

  .now {
    display: flex;
    align-items: center;
    flex: 1;
    min-width: 0;
    gap: calc(9 * var(--u, 1px));
  }

  .meta {
    display: grid;
    flex: 1;
    min-width: 0;
    gap: 1px;
  }

  strong,
  .meta > span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  strong {
    font-size: calc(15 * var(--u, 1px));
    font-weight: 650;
  }

  .meta > span {
    margin-bottom: calc(2 * var(--u, 1px));
    font-size: calc(12 * var(--u, 1px));
    color: var(--nx-lavender);
  }

  .actions {
    display: flex;
    align-items: center;
  }
</style>
