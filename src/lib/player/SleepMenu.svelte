<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { sleepTimer } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  const options = [15, 30, 45, 60, 90];

  function choose(minutes: number | null): void {
    sleepTimer(minutes);
    closePanel();
  }
</script>

<div class="menu" use:glass={{ radius: 22, variant: "menu" }} role="menu">
  <div class="head nx-item">
    <span class="moon"><Icon name="moon" size={15} filled /></span>
    <span>{t("sleepTimer")}</span>
  </div>
  <div class="tiles">
    {#each options as minutes, index (minutes)}
      <button
        class="tile nx-item nx-hover"
        style:--k={index + 1}
        style:--fill={minutes / 90}
        role="menuitem"
        onclick={() => choose(minutes)}
      >
        <span class="arc" aria-hidden="true"></span>
        <strong>{minutes}</strong>
        <small>min</small>
      </button>
    {/each}
    <button
      class="tile off nx-item nx-hover"
      style:--k={options.length + 1}
      role="menuitem"
      onclick={() => choose(null)}
    >
      <strong>{t("off")}</strong>
    </button>
  </div>
</div>

<style>
  .menu {
    display: grid;
    gap: 8px;
    width: 216px;
    padding: 10px;
    color: var(--np-light);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 4px;
    font-size: 12.5px;
    font-weight: 700;
    letter-spacing: 0.02em;
    opacity: 0.85;
  }

  .moon {
    display: grid;
    color: var(--tint);
    filter: drop-shadow(0 0 6px var(--tint-glow));
    animation: moon-sway 4s ease-in-out infinite;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .tile {
    display: grid;
    place-items: center;
    align-content: center;
    gap: 0;
    height: 58px;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.06);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: transform 360ms var(--spring);
  }

  .tile:hover {
    transform: translateY(-2px);
  }

  .arc {
    position: absolute;
    inset: 0;
    z-index: -1;
    background: conic-gradient(
      from 180deg,
      oklch(from var(--np-accent) 0.78 max(c, 0.12) h / 0.35) calc(var(--fill) * 360deg),
      transparent 0
    );
    mask: radial-gradient(circle at 50% 50%, transparent 52%, #000 53%);
    opacity: 0.5;
    transition: opacity 260ms var(--ease-out);
  }

  .tile:hover .arc {
    opacity: 1;
  }

  strong {
    font-size: 19px;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }

  small {
    font-size: 10.5px;
    font-weight: 600;
    opacity: 0.6;
  }

  .off strong {
    font-size: 13px;
    font-weight: 700;
    opacity: 0.8;
  }

  @keyframes moon-sway {
    50% {
      transform: rotate(-14deg) scale(1.06);
    }
  }
</style>
