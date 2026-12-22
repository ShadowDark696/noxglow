<script lang="ts">
  interface Props {
    value: number;
    min: number;
    max: number;
    step: number;
    label: string;
    onchange: (value: number) => void;
  }

  let { value, min, max, step, label, onchange }: Props = $props();

  const ratio = $derived(Math.min(1, Math.max(0, (value - min) / Math.max(1e-6, max - min))));
  const shown = $derived(step >= 1 ? String(Math.round(value)) : value.toFixed(step < 0.1 ? 2 : 1));
</script>

<label class="slider" style:--v={ratio}>
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    aria-label={label}
    oninput={(event) => onchange(Number(event.currentTarget.value))}
  />
  <output>{shown}</output>
</label>

<style>
  .slider {
    position: relative;
    display: grid;
    align-items: center;
    width: 200px;
    height: 30px;
  }

  input {
    width: 100%;
    height: 30px;
    margin: 0;
    background: transparent;
    appearance: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: var(--radius-pill);
    background:
      linear-gradient(
          90deg,
          oklch(from var(--np-accent) 0.7 max(c, 0.14) h),
          oklch(from var(--np-accent) 0.86 max(c, 0.12) calc(h + 30))
        )
        0 0 / calc(var(--v) * 100%) 100% no-repeat,
      rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.45);
  }

  input::-webkit-slider-thumb {
    width: 18px;
    height: 18px;
    margin-top: -6px;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #fff, #e6e9f0 60%, #c3c8d3);
    box-shadow:
      0 2px 8px rgba(0, 0, 0, 0.45),
      0 0 0 0 oklch(from var(--np-accent) 0.8 max(c, 0.14) h / 0.4);
    appearance: none;
    transition:
      transform 260ms cubic-bezier(0.34, 1.5, 0.5, 1),
      box-shadow 260ms var(--ease-out);
  }

  input:hover::-webkit-slider-thumb {
    box-shadow:
      0 2px 8px rgba(0, 0, 0, 0.45),
      0 0 0 6px oklch(from var(--np-accent) 0.8 max(c, 0.14) h / 0.22);
  }

  input:active::-webkit-slider-thumb {
    transform: scale(1.3);
  }

  output {
    position: absolute;
    bottom: calc(100% - 2px);
    left: calc(9px + var(--v) * (100% - 18px));
    padding: 2px 7px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.92);
    color: #101014;
    font-size: 11px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    pointer-events: none;
    opacity: 0;
    transform: translate(-50%, 6px) scale(0.6);
    transition:
      opacity 180ms var(--ease-out),
      transform 300ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .slider:hover output,
  .slider:focus-within output {
    opacity: 1;
    transform: translate(-50%, 0) scale(1);
  }
</style>
