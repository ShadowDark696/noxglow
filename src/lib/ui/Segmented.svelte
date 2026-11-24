<script lang="ts">
  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    options: Option[];
    value: string;
    label: string;
    onchange: (value: string) => void;
  }

  let { options, value, label, onchange }: Props = $props();

  const index = $derived(
    Math.max(
      0,
      options.findIndex((option) => option.value === value),
    ),
  );
  const isWide = $derived(options.length > 4);

  function pretty(text: string): string {
    return text
      .split("-")
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join(" ");
  }
</script>

<div
  class="segmented"
  class:wide={isWide}
  role="radiogroup"
  aria-label={label}
  style:--count={options.length}
  style:--index={index}
>
  {#if !isWide}
    <span class="thumb" aria-hidden="true"></span>
  {/if}
  {#each options as option (option.value)}
    <button
      role="radio"
      aria-checked={option.value === value}
      class:selected={option.value === value}
      onclick={() => onchange(option.value)}
    >
      {pretty(option.label)}
    </button>
  {/each}
</div>

<style>
  .segmented {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--count), minmax(0, 1fr));
    min-width: 220px;
    padding: 3px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.4);
  }

  .segmented.wide {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
    width: 100%;
    padding: 0;
    border-radius: 0;
    background: none;
    box-shadow: none;
  }

  .thumb {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: calc(3px + var(--index) * (100% - 6px) / var(--count));
    width: calc((100% - 6px) / var(--count));
    border-radius: var(--radius-pill);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.95), rgba(232, 236, 244, 0.85));
    box-shadow:
      0 2px 10px rgba(0, 0, 0, 0.35),
      0 0 16px oklch(from var(--np-accent) 0.8 max(c, 0.12) h / 0.35);
    transition: left 460ms cubic-bezier(0.34, 1.32, 0.5, 1);
  }

  button {
    position: relative;
    z-index: 1;
    height: 30px;
    padding: 0 12px;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: rgba(255, 255, 255, 0.72);
    font: inherit;
    font-size: 12.5px;
    font-weight: 650;
    white-space: nowrap;
    cursor: pointer;
    transition:
      color 260ms var(--ease-out),
      transform 260ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  button:active {
    transform: scale(0.94);
  }

  .segmented:not(.wide) button.selected {
    color: #111116;
  }

  .wide button {
    height: 34px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    transition:
      color 260ms var(--ease-out),
      background 260ms var(--ease-out),
      box-shadow 260ms var(--ease-out),
      transform 260ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .wide button:hover {
    background: rgba(255, 255, 255, 0.13);
    color: #fff;
  }

  .wide button.selected {
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.95), rgba(232, 236, 244, 0.85));
    color: #111116;
    box-shadow: 0 0 18px oklch(from var(--np-accent) 0.8 max(c, 0.12) h / 0.4);
  }
</style>
