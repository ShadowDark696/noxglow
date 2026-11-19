<script lang="ts">
  import { setVolume } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  function onInput(event: Event): void {
    setVolume(Number((event.currentTarget as HTMLInputElement).value));
  }
</script>

<label class="volume">
  <Icon name="volume" size={16} />
  <input
    type="range"
    min="0"
    max="1"
    step="0.01"
    value={nowPlaying.volume}
    oninput={onInput}
    aria-label="Volume"
  />
</label>

<style>
  .volume {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 110px;
    opacity: 0.85;
  }

  input {
    width: 100%;
    accent-color: var(--np-accent);
  }
</style>
