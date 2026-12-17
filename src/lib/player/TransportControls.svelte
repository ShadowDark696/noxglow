<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { next, playPause, previous, setRepeat, setShuffle } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";

  const nextRepeat = { off: "all", all: "one", one: "off" } as const;
</script>

<div class="transport">
  <IconButton
    name="shuffle"
    label={t("shuffle")}
    size={18}
    isActive={nowPlaying.shuffle}
    onclick={() => setShuffle(!nowPlaying.shuffle)}
  />
  <IconButton name="previous" label={t("previous")} isFilled onclick={previous} />
  <IconButton
    name={nowPlaying.isPlaying ? "pause" : "play"}
    label={nowPlaying.isPlaying ? t("pause") : t("play")}
    size={26}
    isFilled
    hasGlass
    onclick={playPause}
  />
  <IconButton name="next" label={t("next")} isFilled onclick={next} />
  <IconButton
    name={nowPlaying.repeat === "one" ? "repeat-one" : "repeat"}
    label={t("repeat")}
    size={18}
    isActive={nowPlaying.repeat !== "off"}
    onclick={() => setRepeat(nextRepeat[nowPlaying.repeat])}
  />
</div>

<style>
  .transport {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
</style>
