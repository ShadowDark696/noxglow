<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { next, playPause, previous } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";
  import MiniLyric from "../MiniLyric.svelte";
</script>

<div class="pocket">
  <Cover
    url={nowPlaying.track?.artworkUrl ?? null}
    title={nowPlaying.track?.title ?? ""}
    size={72}
    radius={16}
  />
  <div class="body">
    <MiniLyric />
    <div class="keys">
      <IconButton name="previous" label={t("previous")} size={18} isFilled onclick={previous} />
      <IconButton
        name={nowPlaying.isPlaying ? "pause" : "play"}
        label={nowPlaying.isPlaying ? t("pause") : t("play")}
        size={20}
        isFilled
        onclick={playPause}
      />
      <IconButton name="next" label={t("next")} size={18} isFilled onclick={next} />
    </div>
  </div>
</div>

<style>
  .pocket {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 320px;
    padding: var(--space-3);
    border-radius: 22px;
    background: rgba(12, 11, 20, 0.92);
    box-shadow: 0 16px 40px -12px rgba(0, 0, 0, 0.7);
  }

  .body {
    display: grid;
    flex: 1;
    gap: var(--space-1);
    font-size: 13px;
  }

  .keys {
    display: flex;
    justify-content: center;
  }
</style>
