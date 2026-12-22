<script lang="ts">
  import "@/styles/moon.css";

  interface Props {
    checked: boolean;
    label: string;
    onchange: (value: boolean) => void;
  }

  let { checked, label, onchange }: Props = $props();
</script>

<button
  type="button"
  class="switch"
  class:on={checked}
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => onchange(!checked)}
>
  <span class="moon" style:--phase={checked ? 1 : 0}></span>
</button>

<style>
  .switch {
    position: relative;
    flex: none;
    width: 48px;
    height: 30px;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }

  .switch::before {
    position: absolute;
    top: 14px;
    right: 6px;
    left: 6px;
    height: 2px;
    border-radius: 1px;
    background: rgba(232, 228, 242, 0.2);
    content: "";
  }

  .switch.on::before {
    background: linear-gradient(90deg, rgba(232, 228, 242, 0.12), var(--moon-deep));
  }

  .moon {
    position: absolute;
    top: 6px;
    left: 2px;
    transition:
      left 480ms cubic-bezier(0.4, 0, 0.1, 1),
      box-shadow 480ms var(--ease-out);
  }

  .on .moon {
    left: 28px;
  }

  .switch:hover .moon {
    --moon-ring: rgba(255, 255, 255, 0.7);
  }

  .switch:focus-visible {
    border-radius: 6px;
    outline: 1.5px solid var(--moon-lit);
    outline-offset: 2px;
  }
</style>
