<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Cover from "@/lib/ui/Cover.svelte";

  const track = $derived(nowPlaying.track);
</script>

<div class="card" style:--art="url('{track?.artworkUrl ?? ''}')">
  <Cover url={track?.artworkUrl ?? null} title={track?.title ?? ""} radius={scaled(13)} />
  <span class="caption">
    <b>{track?.title ?? t("nothingPlaying")}</b>
    <i>{track?.artist ?? ""}</i>
  </span>
</div>

<style>
  .card {
    position: relative;
    display: grid;
    gap: calc(8 * var(--u, 1px));
    width: calc(206 * var(--u, 1px));
    padding: calc(8 * var(--u, 1px)) calc(8 * var(--u, 1px)) calc(12 * var(--u, 1px));
    overflow: hidden;
    isolation: isolate;
    border-radius: calc(20 * var(--u, 1px));
    background: rgba(20, 22, 24, 0.5);
    text-align: center;
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.24),
      inset 0 1.5px 1px rgba(255, 255, 255, 0.7),
      0 calc(24 * var(--u, 1px)) calc(40 * var(--u, 1px)) calc(-14 * var(--u, 1px)) rgba(0, 0, 0, 0.8);
    transform: perspective(calc(1100 * var(--u, 1px))) rotateY(8deg);
  }

  .card::before {
    content: "";
    position: absolute;
    inset: -30px;
    z-index: -1;
    background-image: var(--art);
    background-size: cover;
    background-position: center bottom;
    filter: blur(22px) saturate(1.5) brightness(0.55);
  }

  .caption {
    display: grid;
    gap: calc(1 * var(--u, 1px));
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.4);
  }

  b,
  i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  b {
    font-size: calc(15 * var(--u, 1px));
    font-weight: 650;
  }

  i {
    font-size: calc(12.5 * var(--u, 1px));
    font-style: normal;
    color: rgba(255, 255, 255, 0.7);
  }
</style>
