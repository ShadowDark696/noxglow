<script lang="ts">
  import { like, next, playPause, previous, setRepeat } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Burst from "@/lib/ui/Burst.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import { coverIn, metaIn, metaOut, popIn, popOut } from "@/lib/ui/motion";
  import MoreMenu from "./MoreMenu.svelte";
  import ProgressBar from "./ProgressBar.svelte";
  import SleepMenu from "./SleepMenu.svelte";
  import SourceBadge from "./SourceBadge.svelte";
  import SourcePicker from "./SourcePicker.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  const track = $derived(nowPlaying.track);
  const chosen = $derived(settingsState.current?.source ?? "auto");
  const source = $derived(chosen === "auto" ? (track?.source ?? "auto") : chosen);
  const subtitle = $derived(track ? [track.artist, track.album].filter(Boolean).join(" — ") : t("emptyHint"));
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
      <SourceBadge id={source} size={scaled(21)} />
    </button>
    <div class="transport">
      <IconButton name="previous" label={t("previous")} size={scaled(21)} isFilled onclick={previous} />
      <span class="play">
        <IconButton
          name={nowPlaying.isPlaying ? "pause" : "play"}
          label={nowPlaying.isPlaying ? t("pause") : t("play")}
          size={scaled(21)}
          isFilled
          onclick={playPause}
        />
      </span>
      <IconButton name="next" label={t("next")} size={scaled(21)} isFilled onclick={next} />
      <span class="repeat">
        <IconButton
          name={nowPlaying.repeat === "one" ? "repeat-one" : "repeat"}
          label={t("repeat")}
          size={scaled(15)}
          isActive={nowPlaying.repeat !== "off"}
          onclick={() => setRepeat(nextRepeat[nowPlaying.repeat])}
        />
      </span>
    </div>
    <div class="now">
      <span class="art">
        {#key track?.artworkUrl}
          <span class="art-slot" in:coverIn>
            <Cover
              url={track?.artworkUrl ?? null}
              title={track?.title ?? ""}
              size={scaled(33)}
              radius={scaled(6)}
            />
          </span>
        {/key}
      </span>
      <div class="metas">
        {#key track?.id}
          <div class="meta" in:metaIn out:metaOut>
            <strong>{track?.title ?? t("nothingPlaying")}</strong>
            <span>{subtitle}</span>
          </div>
        {/key}
      </div>
      <span class="small">
        <span class="like">
          <IconButton
            name="heart"
            label={t("like")}
            size={scaled(17)}
            isActive={nowPlaying.liked}
            isFilled={nowPlaying.liked}
            onclick={() => track && like(track)}
          />
          <Burst active={nowPlaying.liked} />
        </span>
        <IconButton
          name="more"
          label={t("more")}
          size={scaled(19)}
          isActive={ui.panel === "more"}
          onclick={() => togglePanel("more")}
        />
      </span>
      <div class="line"><ProgressBar showTimes={false} isThin /></div>
    </div>
    <div class="actions">
      <IconButton
        name="lyrics"
        label={t("lyrics")}
        size={scaled(19)}
        isActive={ui.panel === "lyrics"}
        onclick={() => togglePanel("lyrics")}
      />
      <IconButton
        name="equalizer"
        label="EQ"
        size={scaled(17)}
        isActive={ui.panel === "equalizer"}
        onclick={() => togglePanel("equalizer")}
      />
      <IconButton
        name="moon"
        label={t("sleepTimer")}
        size={scaled(17)}
        isFilled
        isActive={ui.panel === "sleep"}
        onclick={() => togglePanel("sleep")}
      />
      <IconButton
        name="volume"
        label={t("volume")}
        size={scaled(19)}
        isActive={ui.panel === "volume"}
        onclick={() => togglePanel("volume")}
      />
    </div>
  </div>
  {#if ui.panel === "source"}
    <div class="pop left" in:popIn={{ origin: "bottom center" }} out:popOut><SourcePicker /></div>
  {:else if ui.panel === "more"}
    <div class="pop middle" in:popIn={{ origin: "bottom center" }} out:popOut><MoreMenu /></div>
  {:else if ui.panel === "sleep"}
    <div class="pop right" in:popIn={{ origin: "bottom center" }} out:popOut><SleepMenu /></div>
  {:else if ui.panel === "volume"}
    <div class="pop right" in:popIn={{ origin: "bottom center" }} out:popOut>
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
    bottom: calc(100% + 10 * var(--u, 1px));
    z-index: 40;
  }

  .pop.left {
    left: 0;
  }

  .pop.middle {
    left: calc(380 * var(--u, 1px));
  }

  .pop.right {
    right: 0;
  }

  .volume {
    padding: calc(12 * var(--u, 1px)) calc(22 * var(--u, 1px));
  }

  .bar {
    --button-box: 30;
    display: flex;
    align-items: center;
    height: calc(56 * var(--u, 1px));
    padding: 0 calc(10 * var(--u, 1px));
    background: rgba(52, 56, 60, 0.62);
    color: var(--np-light);
  }

  .source {
    display: grid;
    place-items: center;
    width: calc(30 * var(--u, 1px));
    height: calc(30 * var(--u, 1px));
    flex: none;
    margin-right: calc(2 * var(--u, 1px));
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: transparent;
    cursor: pointer;
    transition: transform var(--duration-fast) var(--ease-out);
  }

  .source:hover,
  .source.open {
    transform: scale(1.1);
  }

  .transport {
    --button-box: 40;
    display: flex;
    align-items: center;
  }

  .play {
    --button-box: 42;
    display: contents;
  }

  .repeat {
    --button-box: 26;
    display: contents;
  }

  .now {
    position: relative;
    display: flex;
    align-items: center;
    flex: 1;
    align-self: stretch;
    min-width: 0;
    gap: calc(10 * var(--u, 1px));
    margin-left: calc(9 * var(--u, 1px));
    padding-bottom: calc(9 * var(--u, 1px));
  }

  .small {
    --button-box: 28;
    display: flex;
  }

  .line {
    position: absolute;
    right: 0;
    bottom: calc(6 * var(--u, 1px));
    left: 0;
  }

  .art {
    display: grid;
    flex: none;
    border-radius: calc(6 * var(--u, 1px));
    box-shadow: 0 calc(3 * var(--u, 1px)) calc(10 * var(--u, 1px)) rgba(0, 0, 0, 0.45);
  }

  .art-slot {
    grid-area: 1 / 1;
    display: grid;
  }

  .metas {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .meta {
    grid-area: 1 / 1;
    display: grid;
    min-width: 0;
  }

  .like {
    position: relative;
    display: grid;
  }

  strong,
  .meta > span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  strong {
    font-size: calc(13 * var(--u, 1px));
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .meta > span {
    font-size: calc(11.5 * var(--u, 1px));
    color: rgba(255, 255, 255, 0.62);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: calc(3 * var(--u, 1px));
    margin-left: calc(4 * var(--u, 1px));
  }
</style>
