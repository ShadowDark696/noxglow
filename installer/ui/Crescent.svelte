<script lang="ts">
  interface Props {
    pointerX: number;
    pointerY: number;
    energy: number;
    lunation: number;
    bloom: boolean;
  }

  let { pointerX, pointerY, energy, lunation, bloom }: Props = $props();

  const frames = Object.entries(
    import.meta.glob<string>("./phases/*.webp", { eager: true, import: "default" }),
  )
    .sort(([a], [b]) => a.localeCompare(b, undefined, { numeric: true }))
    .map(([, url]) => url);

  const weight = (index: number) => Math.max(0, 1 - Math.abs(lunation - index));
</script>

<div
  class="crescent"
  class:bloom
  style="--shift-x:{pointerX * -14}px;--shift-y:{pointerY * -10}px;--energy:{energy}"
  aria-hidden="true"
>
  <span class="ember"></span>
  <span class="frost"></span>
  <div class="body">
    {#each frames as frame, index (frame)}
      <img src={frame} alt="" draggable="false" style="opacity:{weight(index)}" />
    {/each}
  </div>
  <span class="flare"></span>
</div>

<style>
  .crescent {
    position: absolute;
    left: 24px;
    top: 50%;
    width: 380px;
    height: 380px;
    margin-top: -190px;
    transform: translate3d(var(--shift-x), var(--shift-y), 0);
    transition: transform 0.9s cubic-bezier(0.2, 0.8, 0.25, 1);
    pointer-events: none;
  }

  .ember,
  .frost {
    position: absolute;
    border-radius: 50%;
  }

  .ember {
    inset: 70px;
    background: radial-gradient(
      circle,
      rgba(255, 112, 52, 0.5),
      rgba(255, 60, 90, 0.16) 55%,
      transparent 72%
    );
    opacity: calc(0.45 + var(--energy) * 0.55);
    animation: pulse 6s ease-in-out infinite;
  }

  .frost {
    inset: 0 30px 60px 0;
    background: radial-gradient(circle at 40% 35%, rgba(120, 150, 255, 0.3), transparent 62%);
  }

  .body {
    position: absolute;
    inset: 0;
    animation: arrive 1.8s cubic-bezier(0.16, 0.9, 0.2, 1) backwards;
  }

  .body img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    user-select: none;
    transition: opacity 0.25s linear;
    animation: drift 14s ease-in-out infinite alternate;
  }

  .flare {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 520px;
    height: 520px;
    margin: -260px;
    border-radius: 50%;
    background: radial-gradient(
      circle,
      rgba(255, 236, 214, 0.9),
      rgba(255, 140, 90, 0.4) 25%,
      transparent 60%
    );
    opacity: 0;
    mix-blend-mode: screen;
  }

  .bloom .flare {
    animation: flare 1.6s ease-out;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: scale(0.82) rotate(-12deg);
      filter: blur(18px) brightness(2);
    }
  }

  @keyframes drift {
    to {
      transform: rotate(4deg) scale(1.02);
    }
  }

  @keyframes pulse {
    50% {
      transform: scale(1.12);
    }
  }

  @keyframes flare {
    0% {
      opacity: 0;
      transform: scale(0.4);
    }
    25% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: scale(1.4);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ember,
    .body img {
      animation: none;
    }
  }
</style>
