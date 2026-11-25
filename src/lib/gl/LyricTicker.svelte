<script lang="ts">
  import { findActiveLineIndex } from "@/lib/lyrics/engine";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";
  import { progress } from "@/lib/stores/progress.svelte";

  const lines = $derived(lyricsState.current?.lines ?? []);
  const index = $derived(lyricsState.current?.synced ? findActiveLineIndex(lines, progress.ms) : -1);
  const text = $derived(
    (index >= 0 ? lines[index]?.text : null)?.trim() ||
      [nowPlaying.track?.title, nowPlaying.track?.artist].filter(Boolean).join("  ·  "),
  );
</script>

<div class="ticker" style:--a={palette.primary} style:--b={palette.accent} aria-hidden="true">
  {#each ["top", "bottom"] as side (side)}
    <div class="strip {side}">
      {#key text}
        <div class="run" style:--duration="{Math.max(8, text.length * 0.45)}s">
          {#each [0, 1, 2, 3] as copy (copy)}
            <span>{text}</span>
          {/each}
        </div>
      {/key}
    </div>
  {/each}
</div>

<style>
  .ticker {
    position: fixed;
    inset: 0;
    pointer-events: none;
  }

  .strip {
    position: absolute;
    right: 0;
    left: 0;
    height: 46px;
    overflow: hidden;
    mask-image: radial-gradient(circle at center, #000 1.6px, transparent 2.2px);
    mask-size: 5px 5px;
  }

  .top {
    top: 4px;
  }

  .bottom {
    bottom: 4px;
  }

  .run {
    display: flex;
    width: max-content;
    animation: run var(--duration) linear infinite;
  }

  span {
    font-family: "Bahnschrift", "Arial Narrow", sans-serif;
    font-size: 40px;
    font-weight: 800;
    line-height: 46px;
    letter-spacing: 0.06em;
    white-space: nowrap;
    text-transform: uppercase;
    background: linear-gradient(90deg, var(--a), var(--b), var(--a));
    background-size: 200% 100%;
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    filter: brightness(1.6) saturate(1.4);
    padding-right: 12vw;
  }

  @keyframes run {
    from {
      transform: translateX(0);
    }
    to {
      transform: translateX(-25%);
    }
  }
</style>
