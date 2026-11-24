<script lang="ts">
  import type { SourceId } from "@shared/contract";
  import { setSource } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import SourceBadge from "./SourceBadge.svelte";
  import { sourceStyles } from "./sources";

  const current = $derived(settingsState.current?.source ?? "auto");
  const services = sourceStyles.filter((style) => style.id !== "auto");

  function choose(id: SourceId): void {
    setSource(id);
    closePanel();
  }
</script>

{#snippet entry(id: SourceId, label: string, order: number)}
  <button
    class="nx-item nx-hover"
    style:--k={order}
    role="menuitemradio"
    aria-checked={current === id}
    class:on={current === id}
    onclick={() => choose(id)}
  >
    <span class="badge"><SourceBadge {id} size={scaled(24)} /></span>
    <span class="label">{label}</span>
    {#if current === id}<span class="nx-check"><Icon name="check" size={scaled(12)} /></span>{/if}
  </button>
{/snippet}

<div class="menu" use:glass={{ radius: scaled(22), variant: "menu" }} role="menu">
  {#each services as service, index (service.id)}
    {@render entry(service.id, service.label, index)}
  {/each}
  <hr class="nx-item" style:--k={services.length} />
  {@render entry("auto", t("automatic"), services.length + 1)}
</div>

<style>
  .menu {
    display: grid;
    gap: calc(2 * var(--u, 1px));
    width: calc(236 * var(--u, 1px));
    padding: calc(7 * var(--u, 1px));
    background: rgba(52, 56, 60, 0.62);
  }

  button {
    display: flex;
    align-items: center;
    gap: calc(11 * var(--u, 1px));
    height: calc(38 * var(--u, 1px));
    padding: 0 calc(12 * var(--u, 1px)) 0 calc(9 * var(--u, 1px));
    border: 0;
    border-radius: calc(13 * var(--u, 1px));
    background: transparent;
    color: var(--np-light);
    font: inherit;
    font-size: calc(14 * var(--u, 1px));
    font-weight: 600;
    letter-spacing: -0.01em;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--duration-fast) var(--ease-out),
      transform 360ms var(--spring);
  }

  .badge {
    display: grid;
    transition: transform 520ms var(--spring);
  }

  button:hover .badge {
    transform: rotate(-12deg) scale(1.14);
  }

  button.on .badge {
    filter: drop-shadow(0 0 8px var(--tint-glow));
  }

  button.on {
    background: rgba(255, 255, 255, 0.16);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.28),
      inset 0 -1px 0 rgba(255, 255, 255, 0.06);
  }

  .label {
    flex: 1;
  }

  hr {
    height: 1px;
    margin: calc(3 * var(--u, 1px)) calc(10 * var(--u, 1px));
    border: 0;
    background: rgba(255, 255, 255, 0.14);
  }
</style>
