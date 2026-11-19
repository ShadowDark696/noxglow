<script lang="ts">
  import { like, next, playPause, previous, setRepeat } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import ProgressBar from "./ProgressBar.svelte";

  const track = $derived(nowPlaying.track);
  const nextRepeat = { off: "all", all: "one", one: "off" } as const;
</script>

<div class="bar" use:glass={{ radius: 999, variant: "menu" }}>
  <button
    class="source"
    aria-label={t("source")}
    class:open={ui.panel === "source"}
    onclick={() => togglePanel("source")}
  >
    <Icon name="music" size={16} />
  </button>
  <div class="transport">
    <IconButton name="previous" label="Previous" size={24} isFilled onclick={previous} />
    <IconButton
      name={nowPlaying.isPlaying ? "pause" : "play"}
      label={nowPlaying.isPlaying ? "Pause" : "Play"}
      size={30}
      isFilled
      onclick={playPause}
    />
    <IconButton name="next" label="Next" size={24} isFilled onclick={next} />
    <IconButton
      name={nowPlaying.repeat === "one" ? "repeat-one" : "repeat"}
      label="Repeat"
      size={18}
      isActive={nowPlaying.repeat !== "off"}
      onclick={() => setRepeat(nextRepeat[nowPlaying.repeat])}
    />
  </div>
  <div class="now">
    <Cover url={track?.artworkUrl ?? null} title={track?.title ?? ""} size={42} radius={8} />
    <div class="meta">
      <strong>{track?.title ?? t("nothingPlaying")}</strong>
      <span>{track ? `${track.artist} - ${track.album}` : ""}</span>
      <ProgressBar showTimes={false} />
    </div>
  </div>
  <div class="actions">
    <IconButton name="heart" label="Like" size={18} onclick={() => track && like(track.id)} />
    <IconButton name="more" label="More" size={18} onclick={() => togglePanel("playlists")} />
    <IconButton
      name="lyrics"
      label={t("lyrics")}
      size={20}
      isActive={ui.panel === "lyrics"}
      onclick={() => togglePanel("lyrics")}
    />
    <IconButton
      name="equalizer"
      label="EQ"
      size={20}
      isActive={ui.panel === "equalizer"}
      onclick={() => togglePanel("equalizer")}
    />
    <IconButton
      name="moon"
      label={t("sleepTimer")}
      size={20}
      isActive={ui.panel === "sleep"}
      onclick={() => togglePanel("sleep")}
    />
    <IconButton name="volume" label="Volume" size={20} onclick={() => togglePanel("volume")} />
  </div>
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: 10px 18px 10px 12px;
    color: var(--np-light);
  }

  .source {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    flex: none;
    border: 0;
    border-radius: 50%;
    background: var(--np-accent);
    color: #fff;
    cursor: pointer;
    box-shadow: 0 0 14px -2px var(--np-accent);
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
    gap: var(--space-3);
  }

  .meta {
    display: grid;
    flex: 1;
    min-width: 0;
    gap: 2px;
  }

  strong,
  .meta > span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  strong {
    font-size: 15px;
    font-weight: 600;
  }

  .meta > span {
    font-size: 13px;
    opacity: 0.7;
  }

  .actions {
    display: flex;
    align-items: center;
  }
</style>
