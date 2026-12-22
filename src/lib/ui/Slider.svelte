<script lang="ts">
  import "@/styles/moon.css";

  interface Props {
    value: number;
    min: number;
    max: number;
    step: number;
    label: string;
    shown: string;
    onchange: (value: number) => void;
  }

  let { value, min, max, step, label, shown, onchange }: Props = $props();

  const ratio = $derived(Math.min(1, Math.max(0, (value - min) / Math.max(1e-6, max - min))));
</script>

<label class="slider" style:--v={ratio}>
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    aria-label={label}
    aria-valuetext={shown}
    oninput={(event) => onchange(Number(event.currentTarget.value))}
  />
  <output>{shown}</output>
</label>

<style>
  .slider {
    display: grid;
    flex: none;
    grid-template-columns: 178px 52px;
    align-items: center;
    gap: 12px;
    height: 30px;
  }

  input {
    width: 100%;
    height: 30px;
    margin: 0;
    background: transparent;
    outline: none;
    appearance: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 2px;
    border-radius: 1px;
    background:
      linear-gradient(90deg, var(--moon-deep), var(--moon-lit)) 0 0 / calc(var(--v) * 100%) 100% no-repeat,
      rgba(232, 228, 242, 0.2);
  }

  input::-webkit-slider-thumb {
    width: 18px;
    height: 18px;
    margin-top: -8px;
    border-radius: 50%;
    background:
      radial-gradient(
        circle at calc(50% + 3px + var(--v) * 13px) calc(50% - 2px - var(--v) * 10px),
        var(--moon-dark) 9.2px,
        transparent 9.8px
      ),
      radial-gradient(circle at 34% 66%, #fff, var(--moon-lit) 34%, var(--moon-deep));
    box-shadow:
      0 0 0 1px var(--moon-ring),
      0 0 calc(var(--v) * 16px) oklch(from var(--moon-lit) l c h / 0.55);
    appearance: none;
  }

  input:hover::-webkit-slider-thumb,
  input:focus-visible::-webkit-slider-thumb {
    box-shadow:
      0 0 0 1.5px rgba(255, 255, 255, 0.75),
      0 0 calc(4px + var(--v) * 16px) oklch(from var(--moon-lit) l c h / 0.6);
  }

  output {
    color: rgba(232, 228, 242, 0.7);
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }
</style>
