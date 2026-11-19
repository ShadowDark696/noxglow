<script lang="ts">
  import { next, playPause, previous, setRepeat, setShuffle } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";

  const nextRepeat = { off: "all", all: "one", one: "off" } as const;
</script>

<div class="transport">
  <IconButton
    name="shuffle"
    label="Shuffle"
    size={18}
    isActive={nowPlaying.shuffle}
    onclick={() => setShuffle(!nowPlaying.shuffle)}
  />
  <IconButton name="previous" label="Previous" isFilled onclick={previous} />
  <IconButton
    name={nowPlaying.isPlaying ? "pause" : "play"}
    label={nowPlaying.isPlaying ? "Pause" : "Play"}
    size={26}
    isFilled
    hasGlass
    onclick={playPause}
  />
  <IconButton name="next" label="Next" isFilled onclick={next} />
  <IconButton
    name={nowPlaying.repeat === "one" ? "repeat-one" : "repeat"}
    label="Repeat"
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
