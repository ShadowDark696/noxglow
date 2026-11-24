<script lang="ts">
  import { swapIn, swapOut } from "./motion";
  import Icon, { type IconName } from "./Icon.svelte";
  import { ripple } from "./ripple";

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
  use:ripple
  {onclick}
>
  {#key name}
    <span class="glyph" in:swapIn out:swapOut><Icon {name} {size} filled={isFilled} /></span>
  {/key}
</button>

<style>
  .icon-button {
    position: relative;
    display: grid;
    place-items: center;
    width: calc(var(--button-box, 32) * var(--u, 1px));
    height: calc(var(--button-box, 32) * var(--u, 1px));
    flex: none;
    overflow: hidden;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--nx-mist);
    cursor: pointer;
    opacity: 0.88;
    isolation: isolate;
    transition:
      transform 420ms var(--spring),
      background 220ms var(--ease-out),
      box-shadow 260ms var(--ease-out),
      opacity 200ms var(--ease-out);
  }

  .icon-button::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    background: radial-gradient(circle at 50% 50%, var(--tint-glow), transparent 70%);
    opacity: 0;
    transform: scale(0.4);
    transition:
      opacity 260ms var(--ease-out),
      transform 420ms var(--spring);
  }

  .glyph {
    grid-area: 1 / 1;
    display: grid;
    place-items: center;
    transition: transform 420ms var(--spring);
  }

  .icon-button:hover {
    opacity: 1;
    background: var(--nx-chip);
    transform: translateY(-1px) scale(1.06);
  }

  .icon-button:hover::after {
    opacity: 1;
    transform: scale(1);
  }

  .icon-button:hover .glyph {
    transform: scale(1.08);
  }

  .icon-button:active {
    transform: scale(0.86);
    transition-duration: 90ms;
  }

  .icon-button:focus-visible {
    outline: none;
    box-shadow: var(--nx-ring);
  }

  .icon-button.active {
    color: #fff;
    background: var(--nx-chip-strong);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.4),
      0 0 14px var(--tint-glow);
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
    transform: scale(1.08);
  }
</style>
