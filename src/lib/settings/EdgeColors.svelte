<script lang="ts">
  import { palette } from "@/lib/stores/palette.svelte";

  interface Props {
    colors: string[];
    isTwoColors: boolean;
    label: string;
    onchange: (colors: string[]) => void;
  }

  let { colors, isTwoColors, label, onchange }: Props = $props();

  const first = $derived(colors[0] ?? palette.primary);
  const second = $derived(colors[1] ?? palette.accent);

  function pick(index: number, value: string): void {
    const next = [first, second];
    next[index] = value;
    onchange(next);
  }
</script>

<div class="colors">
  <input
    type="color"
    value={first}
    aria-label={`${label} 1`}
    oninput={(event) => pick(0, event.currentTarget.value)}
  />
  {#if isTwoColors}
    <input
      type="color"
      value={second}
      aria-label={`${label} 2`}
      oninput={(event) => pick(1, event.currentTarget.value)}
    />
  {/if}
</div>

<style>
  .colors {
    display: flex;
    gap: 12px;
  }

  input {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    box-shadow: 0 0 0 1px rgba(226, 222, 244, 0.3);
    cursor: pointer;
  }

  input:hover,
  input:focus-visible {
    outline: none;
    box-shadow: 0 0 0 2px #fff;
  }

  input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  input::-webkit-color-swatch {
    border: 0;
    border-radius: 50%;
  }
</style>
