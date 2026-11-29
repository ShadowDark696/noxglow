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
  <span class="title">{label}</span>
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
    align-items: center;
    gap: 10px;
    min-height: 56px;
    padding: 10px 14px 10px 18px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .title {
    flex: 1;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: rgba(255, 255, 255, 0.5);
  }

  input {
    width: 34px;
    height: 34px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    cursor: pointer;
  }

  input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  input::-webkit-color-swatch {
    border: 2px solid rgba(255, 255, 255, 0.25);
    border-radius: 50%;
  }
</style>
