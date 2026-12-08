<script lang="ts">
  import moon from "../../src-tauri/icons/128x128@2x.png";

  interface Props {
    progress: number;
    working: boolean;
    finished: boolean;
    pointerX: number;
    pointerY: number;
  }

  let { progress, working, finished, pointerX, pointerY }: Props = $props();

  const RADIUS = 122;
  const LENGTH = 2 * Math.PI * RADIUS;
  const sparks = Array.from({ length: 22 }, (_, index) => ({
    angle: (index / 22) * 360 + (index % 2) * 8,
    distance: 150 + (index % 4) * 24,
    delay: (index % 5) * 0.035,
    size: 4 + (index % 3) * 2,
  }));

  let fill = $derived(working ? Math.max(0, Math.min(1, progress)) : 1);
  let ring = $derived(LENGTH * (1 - (finished ? 1 : Math.max(0, Math.min(1, progress)))));
  let tilt = $derived(
    `perspective(700px) rotateY(${(pointerX * 14).toFixed(2)}deg) rotateX(${(-pointerY * 14).toFixed(2)}deg)`,
  );
</script>

<div
  class="orbit"
  class:working
  class:finished
  style="--fill:{fill};--glare-x:{50 + pointerX * 40}%;--glare-y:{50 + pointerY * 40}%;--moon:url({moon})"
>
  <div class="halo"></div>
  <svg class="ring" viewBox="0 0 280 280" aria-hidden="true">
    <defs>
      <linearGradient id="nox-ring" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#ffb347" />
        <stop offset="50%" stop-color="#ff3d8b" />
        <stop offset="100%" stop-color="#6c63ff" />
      </linearGradient>
    </defs>
    <circle class="track" cx="140" cy="140" r={RADIUS} />
    <circle
      class="arc"
      cx="140"
      cy="140"
      r={RADIUS}
      stroke-dasharray={LENGTH}
      stroke-dashoffset={ring}
      transform="rotate(-90 140 140)"
    />
  </svg>
  {#if finished}
    <span class="wave"></span>
    <span class="wave late"></span>
  {/if}
  <div class="float">
    <div class="tilt" style="transform:{tilt}">
      <img class="moon dim" src={moon} alt="" draggable="false" />
      <img class="moon lit" src={moon} alt="Noxglow" draggable="false" />
      <span class="glare"></span>
    </div>
  </div>
  {#if finished}
    {#each sparks as spark, index (index)}
      <span
        class="spark"
        style="--angle:{spark.angle}deg;--distance:{spark.distance}px;--size:{spark.size}px;animation-delay:{spark.delay}s"
      ></span>
    {/each}
  {/if}
</div>

<style>
  .orbit {
    position: relative;
    width: 280px;
    height: 280px;
    display: grid;
    place-items: center;
  }

  .halo {
    position: absolute;
    width: 230px;
    height: 230px;
    border-radius: 50%;
    background: radial-gradient(
      circle,
      rgba(255, 120, 60, 0.5) 0%,
      rgba(255, 60, 140, 0.2) 45%,
      transparent 70%
    );
    animation:
      appear 1.2s 0.2s ease-out backwards,
      breathe 5s ease-in-out infinite;
  }

  .working .halo {
    animation: breathe 1.4s ease-in-out infinite;
  }

  .ring {
    position: absolute;
    inset: 0;
    opacity: 0;
    transform: scale(0.9) rotate(-30deg);
    transition:
      opacity 0.6s ease,
      transform 0.8s cubic-bezier(0.2, 0.9, 0.3, 1.2);
  }

  .working .ring,
  .finished .ring {
    opacity: 1;
    transform: scale(1) rotate(0deg);
  }

  .track {
    fill: none;
    stroke: rgba(255, 255, 255, 0.08);
    stroke-width: 4;
  }

  .arc {
    fill: none;
    stroke: url(#nox-ring);
    stroke-width: 4;
    stroke-linecap: round;
    filter: drop-shadow(0 0 6px rgba(255, 80, 140, 0.9));
  }

  .float {
    animation:
      rise 1.3s cubic-bezier(0.2, 0.9, 0.25, 1) backwards,
      float 6s 1.3s ease-in-out infinite;
  }

  .tilt {
    position: relative;
    width: 168px;
    height: 168px;
    transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.3, 1);
    transform-style: preserve-3d;
  }

  .moon {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    user-select: none;
  }

  .dim {
    filter: grayscale(0.85) brightness(0.35) drop-shadow(0 18px 28px rgba(0, 0, 0, 0.55));
  }

  .lit {
    clip-path: inset(calc((1 - var(--fill)) * 100%) 0 0 0);
  }

  .glare {
    position: absolute;
    inset: 0;
    background: radial-gradient(
      circle at var(--glare-x) var(--glare-y),
      rgba(255, 255, 255, 0.38) 0%,
      rgba(255, 255, 255, 0) 45%
    );
    -webkit-mask: var(--moon) center / contain no-repeat;
    mask: var(--moon) center / contain no-repeat;
    mix-blend-mode: screen;
    pointer-events: none;
  }

  .finished .tilt {
    animation: pop 0.8s cubic-bezier(0.2, 0.9, 0.3, 1.5);
  }

  .wave {
    position: absolute;
    width: 180px;
    height: 180px;
    border-radius: 50%;
    border: 2px solid rgba(255, 170, 120, 0.9);
    box-shadow:
      0 0 24px rgba(255, 80, 140, 0.7),
      inset 0 0 24px rgba(255, 80, 140, 0.5);
    animation: wave 1.3s cubic-bezier(0.1, 0.7, 0.3, 1) forwards;
  }

  .wave.late {
    animation-delay: 0.22s;
    opacity: 0;
  }

  .spark {
    position: absolute;
    left: 50%;
    top: 50%;
    width: var(--size);
    height: var(--size);
    margin: calc(var(--size) / -2);
    border-radius: 50%;
    background: #ffd27a;
    box-shadow: 0 0 12px #ff7a3d;
    opacity: 0;
    animation: burst 1.2s cubic-bezier(0.1, 0.8, 0.3, 1) forwards;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(40px) scale(0.6);
      filter: blur(14px);
    }
  }

  @keyframes appear {
    from {
      opacity: 0;
      transform: scale(0.4);
    }
  }

  @keyframes float {
    0%,
    100% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-10px);
    }
  }

  @keyframes breathe {
    0%,
    100% {
      transform: scale(0.94);
      opacity: 0.75;
    }
    50% {
      transform: scale(1.1);
      opacity: 1;
    }
  }

  @keyframes pop {
    40% {
      transform: scale(1.14);
    }
  }

  @keyframes wave {
    0% {
      opacity: 1;
      transform: scale(0.8);
    }
    100% {
      opacity: 0;
      transform: scale(2.6);
    }
  }

  @keyframes burst {
    0% {
      opacity: 1;
      transform: rotate(var(--angle)) translateX(70px) scale(1);
    }
    100% {
      opacity: 0;
      transform: rotate(var(--angle)) translateX(var(--distance)) scale(0.2);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .float,
    .halo {
      animation: none;
    }
  }
</style>
