<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  interface Props {
    scale?: number;
    align?: "left" | "center";
  }

  let { scale = 1, align = "center" }: Props = $props();
</script>

<div class="title" style:text-align={align} style:--scale={scale}>
  <strong>{nowPlaying.track?.title ?? t("nothingPlaying")}</strong>
  <span>{nowPlaying.track?.artist ?? ""}{nowPlaying.track?.album ? ` - ${nowPlaying.track.album}` : ""}</span>
</div>

<style>
  .title {
    display: grid;
    gap: 2px;
    min-width: 0;
  }

  strong {
    overflow: hidden;
    font-size: calc(18px * var(--scale));
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  span {
    overflow: hidden;
    font-size: calc(13px * var(--scale));
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.7;
  }
</style>
