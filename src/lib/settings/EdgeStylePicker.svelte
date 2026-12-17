<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import type { EdgeStyle } from "@shared/contract";
  import { onMount } from "svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import EdgeTileLight from "./EdgeTileLight.svelte";

  interface Props {
    options: { value: string; label: string }[];
    value: string;
    onchange: (value: string) => void;
  }

  let { options, value, onchange }: Props = $props();

  let grid = $state<HTMLDivElement>();
  let seen = $state<string[]>([]);
  let hovered = $state<string | null>(null);

  function isLive(style: string): boolean {
    return style === hovered || (style === value && seen.includes(style));
  }

  onMount(() => {
    if (!grid) return;
    const observer = new IntersectionObserver(
      (entries) => {
        const changed = entries.map((entry) => ({
          style: (entry.target as HTMLElement).dataset.value ?? "",
          isShown: entry.isIntersecting,
        }));
        const isShown = (style: string) =>
          changed.find((entry) => entry.style === style)?.isShown ?? seen.includes(style);
        seen = options.map((option) => option.value).filter(isShown);
      },
      { threshold: 0.4 },
    );
    for (const tile of grid.querySelectorAll<HTMLElement>("[data-value]")) observer.observe(tile);
    return () => observer.disconnect();
  });

  type Kind = "glow" | "travel" | "corners" | "rise" | "fall" | "flash" | "bars" | "ticker";

  const kinds: Record<string, Kind> = {
    comet: "travel",
    snake: "travel",
    twin: "travel",
    led: "travel",
    corners: "corners",
    ripple: "corners",
    fire: "rise",
    bubbles: "rise",
    hearts: "rise",
    notes: "rise",
    butterflies: "rise",
    fireflies: "rise",
    stars: "rise",
    fireworks: "rise",
    confetti: "rise",
    smoke: "rise",
    rain: "fall",
    snow: "fall",
    petals: "fall",
    lightning: "flash",
    equalizer: "bars",
    ticker: "ticker",
  };

  const rainbow = new Set(["rainbow", "confetti", "fireworks", "leaks"]);
  const slow = new Set(["breath", "aura", "lava", "smoke", "leaks"]);
  const glyphs: Record<string, string> = {
    hearts: "♥",
    notes: "♪",
    stars: "✦",
    snow: "❄",
    petals: "❀",
    butterflies: "ᗢ",
  };

  function kindOf(style: string): Kind {
    return kinds[style] ?? "glow";
  }

  function onKey(event: KeyboardEvent, index: number): void {
    const step = { ArrowRight: 1, ArrowDown: 3, ArrowLeft: -1, ArrowUp: -3 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = options[(index + step + options.length) % options.length];
    if (!next) return;
    onchange(next.value);
    const grid = (event.currentTarget as HTMLElement).parentElement;
    grid?.querySelector<HTMLElement>(`[data-value="${next.value}"]`)?.focus();
  }
</script>

<div class="grid" role="radiogroup" aria-label={t("edgeLightStyle")} bind:this={grid}>
  {#each options as option, index (option.value)}
    {@const kind = kindOf(option.value)}
    <button
      class="tile"
      class:active={option.value === value}
      role="radio"
      aria-checked={option.value === value}
      tabindex={option.value === value ? 0 : -1}
      data-value={option.value}
      style:--i={index}
      onclick={() => onchange(option.value)}
      onpointerenter={() => (hovered = option.value)}
      onpointerleave={() => (hovered = null)}
      onkeydown={(event) => onKey(event, index)}
    >
      <span
        class="screen {kind}"
        class:rainbow={rainbow.has(option.value)}
        class:slow={slow.has(option.value)}
        class:double={option.value === "double-neon"}
        class:twin={option.value === "twin"}
        class:live={isLive(option.value) && settingsState.current}
        aria-hidden="true"
      >
        {#if isLive(option.value) && settingsState.current}
          <EdgeTileLight settings={settingsState.current.edge} style={option.value as EdgeStyle} />
        {:else if kind === "travel"}
          <i class="dot"></i>
          {#if option.value !== "comet"}<i class="dot late"></i>{/if}
        {:else if kind === "rise" || kind === "fall"}
          {#each [0, 1, 2, 3, 4] as particle (particle)}
            <i class="bit" style:--p={particle}>{glyphs[option.value] ?? ""}</i>
          {/each}
        {:else if kind === "bars"}
          {#each [0, 1, 2, 3, 4, 5, 6] as bar (bar)}
            <i class="bar" style:--p={bar}></i>
          {/each}
        {:else if kind === "ticker"}
          <i class="words">you spin me right round</i>
        {/if}
      </span>
      <span class="name">{option.label}</span>
    </button>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
    gap: 10px;
  }

  .tile {
    --hue: oklch(from var(--np-accent) 0.8 max(c, 0.16) h);
    display: grid;
    gap: 8px;
    padding: 8px 8px 10px;
    border: 0;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.04);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    color: rgba(255, 255, 255, 0.7);
    font: inherit;
    cursor: pointer;
    animation: tile-in 480ms var(--ease-out) both;
    animation-delay: calc(min(var(--i), 18) * 18ms);
    transition:
      transform 320ms cubic-bezier(0.34, 1.5, 0.5, 1),
      background 220ms var(--ease-out),
      box-shadow 220ms var(--ease-out),
      color 220ms var(--ease-out);
  }

  .tile:hover {
    transform: translateY(-3px);
    background: rgba(255, 255, 255, 0.08);
    color: #fff;
  }

  .tile:focus-visible {
    outline: 2px solid var(--hue);
    outline-offset: 2px;
  }

  .tile.active {
    background: rgba(255, 255, 255, 0.1);
    box-shadow:
      inset 0 0 0 1.5px var(--hue),
      0 8px 26px -8px var(--hue);
    color: #fff;
  }

  .tile:not(:hover, :focus-visible, .active) .screen,
  .tile:not(:hover, :focus-visible, .active) .screen * {
    animation-play-state: paused;
  }

  @keyframes tile-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.96);
    }
  }

  .name {
    font-size: 12px;
    font-weight: 600;
    text-align: center;
    letter-spacing: -0.01em;
  }

  .screen {
    --glow: var(--hue);
    position: relative;
    display: block;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    border-radius: 10px;
    background: radial-gradient(120% 90% at 50% 120%, #1a1a22, #08080b);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07);
  }

  .screen.live,
  .screen.live.glow,
  .screen.live.corners,
  .screen.live.flash {
    background: radial-gradient(120% 90% at 50% 120%, #1a1a22, #08080b);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07);
    animation: none;
  }

  .screen.rainbow {
    --glow: hsl(var(--spin, 0) 90% 65%);
    animation: hue 4s linear infinite;
  }

  @property --spin {
    syntax: "<number>";
    inherits: true;
    initial-value: 0;
  }

  @keyframes hue {
    to {
      --spin: 360;
    }
  }

  .screen.glow {
    box-shadow:
      inset 0 0 0 1.5px var(--glow),
      inset 0 0 14px 1px var(--glow);
    animation: breathe 2.4s ease-in-out infinite;
  }

  .screen.glow.rainbow {
    animation:
      breathe 2.4s ease-in-out infinite,
      hue 4s linear infinite;
  }

  .screen.glow.slow {
    animation-duration: 5s;
  }

  .screen.glow.double {
    box-shadow:
      inset 0 0 0 1.5px var(--glow),
      inset 0 0 0 4px #08080b,
      inset 0 0 0 5.5px var(--glow),
      inset 0 0 14px 4px var(--glow);
  }

  @keyframes breathe {
    50% {
      box-shadow:
        inset 0 0 0 1px var(--glow),
        inset 0 0 4px 0 var(--glow);
    }
  }

  .dot {
    position: absolute;
    width: 22%;
    height: 3px;
    border-radius: 3px;
    background: linear-gradient(90deg, transparent, var(--glow));
    box-shadow: 0 0 8px var(--glow);
    offset-path: inset(1px round 9px);
    offset-rotate: auto;
    animation: orbit 2.6s linear infinite;
  }

  .screen.twin .dot.late {
    animation-delay: -1.3s;
  }

  .screen:not(.twin) .dot.late {
    width: 40%;
    opacity: 0.45;
    animation-delay: -0.12s;
  }

  @keyframes orbit {
    from {
      offset-distance: 0%;
    }
    to {
      offset-distance: 100%;
    }
  }

  .screen.corners {
    background:
      radial-gradient(circle at 0 0, var(--glow), transparent 32%),
      radial-gradient(circle at 100% 100%, var(--glow), transparent 32%),
      radial-gradient(120% 90% at 50% 120%, #1a1a22, #08080b);
    animation: blink 1.8s ease-in-out infinite;
  }

  @keyframes blink {
    50% {
      filter: brightness(0.55);
    }
  }

  .bit {
    position: absolute;
    left: calc(10% + var(--p) * 19%);
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--glow);
    box-shadow: 0 0 6px var(--glow);
    color: var(--glow);
    font-size: 9px;
    font-style: normal;
    line-height: 6px;
    text-align: center;
    animation: rise 2.2s ease-in infinite;
    animation-delay: calc(var(--p) * -0.47s);
  }

  .bit:not(:empty) {
    background: none;
    box-shadow: none;
    text-shadow: 0 0 6px var(--glow);
  }

  .fall .bit {
    animation-name: fall;
  }

  @keyframes rise {
    from {
      bottom: -10%;
      opacity: 0;
    }
    20% {
      opacity: 1;
    }
    to {
      bottom: 90%;
      opacity: 0;
      translate: calc((var(--p) - 2) * 3px) 0;
    }
  }

  @keyframes fall {
    from {
      top: -10%;
      opacity: 0;
    }
    20% {
      opacity: 1;
    }
    to {
      top: 95%;
      opacity: 0;
    }
  }

  .screen.flash {
    animation: strike 2.4s steps(1) infinite;
  }

  @keyframes strike {
    0%,
    62%,
    70%,
    100% {
      box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07);
    }
    64%,
    74% {
      box-shadow:
        inset 0 0 0 2px #fff,
        inset 0 0 26px 6px var(--glow);
    }
  }

  .bar {
    position: absolute;
    bottom: 0;
    left: calc(6% + var(--p) * 13%);
    width: 9%;
    height: 40%;
    border-radius: 2px 2px 0 0;
    background: var(--glow);
    box-shadow: 0 0 6px var(--glow);
    transform-origin: bottom;
    animation: jump 0.9s ease-in-out infinite alternate;
    animation-delay: calc(var(--p) * -0.23s);
  }

  @keyframes jump {
    from {
      transform: scaleY(0.2);
    }
  }

  .words {
    position: absolute;
    bottom: 6px;
    left: 0;
    color: var(--glow);
    font-size: 9px;
    font-style: normal;
    font-weight: 700;
    white-space: nowrap;
    text-shadow: 0 0 6px var(--glow);
    animation: scroll 4s linear infinite;
  }

  @keyframes scroll {
    from {
      translate: 110% 0;
    }
    to {
      translate: -110% 0;
    }
  }

  .tile:not(:hover):not(.active) .screen,
  .tile:not(:hover):not(.active) .screen * {
    animation-play-state: paused;
  }

  @media (prefers-reduced-motion: reduce) {
    .tile,
    .screen,
    .screen *,
    .dot,
    .bit,
    .bar,
    .words {
      animation: none !important;
    }
  }
</style>
