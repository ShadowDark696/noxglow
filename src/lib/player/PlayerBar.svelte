<script lang="ts">
  import { like } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import ProgressBar from "./ProgressBar.svelte";
  import TransportControls from "./TransportControls.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  const track = $derived(nowPlaying.track);
  const sourceLabel = $derived(settingsState.current?.source ?? "auto");
</script>

<div class="bar" use:glass={{ radius: 999, variant: "pill" }}>
  <IconButton
    name="music"
    label={`${t("source")}: ${sourceLabel}`}
    isActive={ui.panel === "source"}
    onclick={() => togglePanel("source")}
  />
  <TransportControls />
  <div class="now">
    <Cover url={track?.artworkUrl ?? null} title={track?.title ?? ""} size={44} radius={10} />
    <div class="meta">
      <strong>{track?.title ?? t("nothingPlaying")}</strong>
      <span>{track?.artist ?? ""}</span>
      <ProgressBar showTimes={false} />
    </div>
  </div>
  <div class="actions">
    <IconButton name="heart" label="Like" size={18} onclick={() => track && like(track.id)} />
    <IconButton
      name="lyrics"
      label={t("lyrics")}
      size={18}
      isActive={ui.panel === "lyrics"}
      onclick={() => togglePanel("lyrics")}
    />
    <IconButton
      name="queue"
      label={t("queue")}
      size={18}
      isActive={ui.panel === "queue"}
      onclick={() => togglePanel("queue")}
    />
    <IconButton
      name="equalizer"
      label="EQ"
      size={18}
      isActive={ui.panel === "equalizer"}
      onclick={() => togglePanel("equalizer")}
    />
    <IconButton
      name="moon"
      label={t("sleepTimer")}
      size={18}
      isActive={ui.panel === "sleep"}
      onclick={() => togglePanel("sleep")}
    />
    <VolumeSlider />
  </div>
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-2) var(--space-5);
    min-width: 880px;
    max-width: 1100px;
    color: var(--np-light);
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

  .meta > span {
    font-size: 12px;
    opacity: 0.7;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
</style>
