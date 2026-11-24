<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import { flipIn } from "@/lib/ui/motion";
  import Cover from "@/lib/ui/Cover.svelte";

  const TILT = 9;

  const track = $derived(nowPlaying.track);

  let tiltX = $state(0);
  let tiltY = $state(0);
  let isHover = $state(false);

  function follow(event: PointerEvent): void {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    tiltX = (event.clientX - box.left) / box.width - 0.5;
    tiltY = (event.clientY - box.top) / box.height - 0.5;
    isHover = true;
  }

  function rest(): void {
    tiltX = 0;
    tiltY = 0;
    isHover = false;
  }
</script>

<div
  class="card"
  class:hover={isHover}
  role="img"
  aria-label={track?.title ?? t("nothingPlaying")}
  style:--art="url('{track?.artworkUrl ?? ''}')"
  style:--rx="{-tiltY * TILT}deg"
  style:--ry="{8 + tiltX * TILT * 1.4}deg"
  style:--gx="{(tiltX + 0.5) * 100}%"
  style:--gy="{(tiltY + 0.5) * 100}%"
  onpointermove={follow}
  onpointerleave={rest}
>
  {#key track?.id}
    <span class="face" in:flipIn>
      <Cover url={track?.artworkUrl ?? null} title={track?.title ?? ""} radius={scaled(13)} />
      <span class="caption">
        <b>{track?.title ?? t("nothingPlaying")}</b>
        <i>{track?.artist ?? ""}</i>
      </span>
    </span>
  {/key}
  <span class="shine" aria-hidden="true"></span>
</div>

<style>
  .card {
    position: relative;
    display: grid;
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
    transform: perspective(calc(1100 * var(--u, 1px))) rotateX(var(--rx)) rotateY(var(--ry));
    transition: transform 700ms var(--spring-soft);
  }

  .card.hover {
    transition-duration: 120ms;
  }

  .face {
    grid-area: 1 / 1;
    display: grid;
    gap: calc(8 * var(--u, 1px));
    transform-origin: 50% 50%;
  }

  .shine {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: radial-gradient(circle at var(--gx) var(--gy), rgba(255, 255, 255, 0.22), transparent 55%);
    mix-blend-mode: soft-light;
    opacity: 0;
    pointer-events: none;
    transition: opacity 300ms var(--ease-out);
  }

  .card.hover .shine {
    opacity: 1;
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
