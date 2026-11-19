<script lang="ts">
  import { findActiveLineIndex } from "@/lib/lyrics/engine";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { progress } from "@/lib/stores/progress.svelte";

  const lines = $derived(lyricsState.current?.lines ?? []);
  const text = $derived(lines[findActiveLineIndex(lines, progress.ms)]?.text ?? "");
</script>

<p class="line">{text}</p>

<style>
  .line {
    min-height: 1.4em;
    margin: 0;
    font-weight: 700;
    text-align: center;
    text-wrap: balance;
  }
</style>
