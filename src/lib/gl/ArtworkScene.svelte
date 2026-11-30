<script lang="ts">
  import { hiResArtwork } from "./artwork";

  interface Props {
    artwork: string;
    dim?: number;
  }

  let { artwork, dim = 0 }: Props = $props();

  const sharpArtwork = $derived(hiResArtwork(artwork));
  let sharpFailed = $state<string | null>(null);
</script>

<div class="scene">
  <img class="blurred" src={artwork} alt="" />
  <img
    class="drift"
    src={sharpFailed === sharpArtwork ? artwork : sharpArtwork}
    alt=""
    onerror={() => (sharpFailed = sharpArtwork)}
  />
  <div class="shade"></div>
  {#if dim > 0}
    <div class="dim" style:opacity={dim}></div>
  {/if}
</div>

<style>
  .scene {
    position: fixed;
    inset: 0;
    overflow: hidden;
    animation: fade-in 900ms var(--ease-out);
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .blurred {
    transform: scale(1.2);
    filter: blur(60px) saturate(1.3);
  }

  .drift {
    animation:
      fade-in 900ms var(--ease-out),
      drift 38s ease-in-out infinite alternate;
  }

  .shade,
  .dim {
    position: absolute;
    inset: 0;
  }

  .shade {
    background:
      radial-gradient(ellipse at center, transparent 45%, rgba(0, 0, 0, 0.45) 100%),
      linear-gradient(to bottom, rgba(0, 0, 0, 0.15), rgba(0, 0, 0, 0.35));
  }

  .dim {
    background: #000;
  }

  @keyframes drift {
    from {
      transform: scale(1.04) translate(-1%, -1%);
    }
    to {
      transform: scale(1.14) translate(1.5%, 1%);
    }
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
