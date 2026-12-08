<script lang="ts">
  import Glass from "@/lib/glass/Glass.svelte";
  import { litPath } from "./phase";

  interface Props {
    mode: "idle" | "progress" | "count" | "done";
    label: string;
    ring: string;
    lit: number;
    onpress?: () => void;
  }

  let { mode, label, ring, lit, onpress }: Props = $props();

  const RING_RADIUS = 66;
  const RING_LENGTH = 2 * Math.PI * RING_RADIUS;

  let path = $derived(litPath(lit, 40));
  let clickable = $derived(mode !== "progress" && onpress !== undefined);
</script>

<div class="orb {mode}">
  <svg class="ring" viewBox="-85 -85 170 170" aria-hidden="true">
    <defs>
      <path
        id="orb-ring"
        d="M0 {-RING_RADIUS}A{RING_RADIUS} {RING_RADIUS} 0 1 1 0 {RING_RADIUS}A{RING_RADIUS} {RING_RADIUS} 0 1 1 0 {-RING_RADIUS}"
      />
    </defs>
    <text textLength={RING_LENGTH - 6} lengthAdjust="spacing">
      <textPath href="#orb-ring">{ring}{ring}</textPath>
    </text>
  </svg>
  <span class="halo"></span>
  <Glass radius={60} variant="pill" class="lens">
    <button class="face" disabled={!clickable} onclick={() => onpress?.()} aria-label={label}>
      {#if mode === "progress" || mode === "done"}
        <svg class="disc" viewBox="-50 -50 100 100" aria-hidden="true">
          <defs>
            <radialGradient id="orb-fire" cx="0.62" cy="0.38" r="0.75">
              <stop offset="0%" stop-color="#fff4e4" />
              <stop offset="30%" stop-color="#ffc08a" />
              <stop offset="62%" stop-color="#ff5a5f" />
              <stop offset="100%" stop-color="#6a4dff" />
            </radialGradient>
          </defs>
          <circle class="night" r="40" />
          {#if path}<path class="day" d={path} />{/if}
          <circle class="rim" r="40" />
        </svg>
      {:else}
        <span class="word">{label}</span>
      {/if}
    </button>
  </Glass>
</div>

<style>
  .orb {
    position: relative;
    width: 170px;
    height: 170px;
    display: grid;
    place-items: center;
    flex: none;
  }

  .ring {
    position: absolute;
    inset: 0;
    animation: turn 38s linear infinite;
  }

  .progress .ring {
    animation-duration: 9s;
  }

  .count .ring {
    animation-duration: 5s;
  }

  .ring text {
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    fill: rgba(200, 212, 255, 0.55);
  }

  .halo {
    position: absolute;
    width: 118px;
    height: 118px;
    border-radius: 50%;
    background: radial-gradient(
      circle,
      rgba(255, 120, 80, 0.38),
      rgba(90, 110, 255, 0.18) 55%,
      transparent 72%
    );
    animation: breathe 4s ease-in-out infinite;
  }

  .done .halo,
  .count .halo {
    background: radial-gradient(
      circle,
      rgba(255, 196, 140, 0.7),
      rgba(255, 90, 95, 0.3) 50%,
      transparent 72%
    );
  }

  .orb :global(.lens) {
    width: 104px;
    height: 104px;
    --glass-brightness: 1.05;
  }

  .face {
    width: 104px;
    height: 104px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 120%, rgba(255, 120, 80, 0.28), transparent 60%);
    color: #fff;
    cursor: pointer;
    transition: transform 0.35s cubic-bezier(0.3, 0.9, 0.25, 1.3);
  }

  .face:disabled {
    cursor: default;
  }

  .face:not(:disabled):hover {
    transform: scale(1.06);
  }

  .face:not(:disabled):active {
    transform: scale(0.96);
  }

  .word {
    font-family: "Fraunces", serif;
    font-style: italic;
    font-weight: 400;
    font-size: 21px;
    letter-spacing: -0.01em;
    text-shadow: 0 2px 14px rgba(255, 120, 80, 0.55);
  }

  .count .word {
    font-size: 44px;
    font-weight: 300;
  }

  .disc {
    width: 80px;
    height: 80px;
    overflow: visible;
  }

  .night {
    fill: #0a1033;
  }

  .day {
    fill: url(#orb-fire);
  }

  .rim {
    fill: none;
    stroke: rgba(255, 230, 210, 0.45);
    stroke-width: 0.8;
  }

  .done .disc {
    filter: drop-shadow(0 0 14px rgba(255, 150, 100, 0.9));
    animation: crown 1.4s ease-out;
  }

  @keyframes turn {
    to {
      transform: rotate(360deg);
    }
  }

  @keyframes breathe {
    50% {
      transform: scale(1.12);
      opacity: 0.8;
    }
  }

  @keyframes crown {
    from {
      transform: scale(0.8);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ring,
    .halo {
      animation: none;
    }
  }
</style>
