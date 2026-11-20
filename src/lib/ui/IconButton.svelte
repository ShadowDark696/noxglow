<script lang="ts">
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

<button
  class="icon-button"
  class:active={isActive}
  class:primary={hasGlass}
  aria-label={label}
  title={label}
  {onclick}
>
  <Icon {name} {size} filled={isFilled} />
</button>

<style>
  .icon-button {
    display: grid;
    place-items: center;
    width: calc(var(--button-box, 32) * var(--u, 1px));
    height: calc(var(--button-box, 32) * var(--u, 1px));
    flex: none;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--nx-mist);
    cursor: pointer;
    opacity: 0.9;
    transition:
      transform var(--duration-fast) var(--ease-out),
      background var(--duration-fast) var(--ease-out),
      opacity var(--duration-fast) var(--ease-out);
  }

  .icon-button:hover {
    opacity: 1;
    background: var(--nx-chip);
    transform: translateY(-1px);
  }

  .icon-button:active {
    transform: scale(0.92);
  }

  .icon-button:focus-visible {
    outline: none;
    box-shadow: var(--nx-ring);
  }

  .icon-button.active {
    color: #fff;
    background: var(--nx-chip-strong);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.4);
    opacity: 1;
  }

  .icon-button.primary,
  .icon-button.primary:hover {
    width: calc(42 * var(--u, 1px));
    height: calc(42 * var(--u, 1px));
    color: #fff;
    background: transparent;
    box-shadow: none;
    opacity: 1;
  }

  .icon-button.primary:hover {
    background: var(--nx-chip);
    transform: scale(1.06);
  }
</style>
