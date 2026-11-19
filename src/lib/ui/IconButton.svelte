<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import Icon, { type IconName } from "./Icon.svelte";

  interface Props {
    name: IconName;
    label: string;
    size?: number;
    isActive?: boolean;
    isFilled?: boolean;
    hasGlass?: boolean;
    onclick: () => void;
  }

  let {
    name,
    label,
    size = 20,
    isActive = false,
    isFilled = false,
    hasGlass = false,
    onclick,
  }: Props = $props();
</script>

{#if hasGlass}
  <button
    class="icon-button glass-button"
    class:active={isActive}
    aria-label={label}
    title={label}
    {onclick}
    use:glass={{ radius: 999, variant: "tiny" }}
  >
    <Icon {name} {size} filled={isFilled} />
  </button>
{:else}
  <button class="icon-button" class:active={isActive} aria-label={label} title={label} {onclick}>
    <Icon {name} {size} filled={isFilled} />
  </button>
{/if}

<style>
  .icon-button {
    display: grid;
    place-items: center;
    width: calc(32 * var(--u, 1px));
    height: calc(32 * var(--u, 1px));
    flex: none;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--np-light);
    cursor: pointer;
    opacity: 0.82;
    transition:
      transform var(--duration-fast) var(--ease-out),
      opacity var(--duration-fast) var(--ease-out);
  }

  .icon-button:hover {
    opacity: 1;
    transform: scale(1.08);
  }

  .icon-button:active {
    transform: scale(0.94);
  }

  .icon-button.active {
    color: var(--np-accent);
    opacity: 1;
  }

  .glass-button {
    width: calc(40 * var(--u, 1px));
    height: calc(40 * var(--u, 1px));
  }
</style>
