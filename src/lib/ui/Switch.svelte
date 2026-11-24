<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    onchange: (value: boolean) => void;
  }

  let { checked, label, onchange }: Props = $props();
</script>

<button
  class="switch"
  class:on={checked}
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => onchange(!checked)}
>
  <span class="knob"></span>
</button>

<style>
  .switch {
    --w: 46px;
    --h: 26px;
    --pad: 3px;
    --knob: calc(var(--h) - var(--pad) * 2);
    position: relative;
    flex: none;
    width: var(--w);
    height: var(--h);
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.1);
    box-shadow:
      inset 0 1px 2px rgba(0, 0, 0, 0.45),
      inset 0 0 0 1px rgba(255, 255, 255, 0.1);
    cursor: pointer;
    transition:
      background 320ms var(--ease-out),
      box-shadow 320ms var(--ease-out);
  }

  .switch.on {
    background: linear-gradient(
      100deg,
      oklch(from var(--np-accent) 0.72 max(c, 0.14) h),
      oklch(from var(--np-accent) 0.84 max(c, 0.12) calc(h + 30))
    );
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.45),
      0 0 18px oklch(from var(--np-accent) 0.75 max(c, 0.14) h / 0.45);
  }

  .knob {
    position: absolute;
    top: var(--pad);
    left: var(--pad);
    width: var(--knob);
    height: var(--knob);
    border-radius: var(--radius-pill);
    background: radial-gradient(circle at 35% 30%, #fff, #e9ecf2 60%, #c9ced8);
    box-shadow:
      0 2px 6px rgba(0, 0, 0, 0.4),
      inset 0 -1px 1px rgba(0, 0, 0, 0.15);
    transition:
      left 420ms cubic-bezier(0.34, 1.5, 0.5, 1),
      width 220ms var(--ease-out);
  }

  .switch.on .knob {
    left: calc(var(--w) - var(--knob) - var(--pad));
  }

  .switch:active .knob {
    width: calc(var(--knob) + 8px);
  }

  .switch.on:active .knob {
    left: calc(var(--w) - var(--knob) - var(--pad) - 8px);
  }

  .switch:focus-visible {
    outline: 2px solid oklch(from var(--np-accent) 0.8 max(c, 0.12) h);
    outline-offset: 3px;
  }
</style>
