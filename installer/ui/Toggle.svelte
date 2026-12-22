<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
  }

  let { checked = $bindable(), label }: Props = $props();
</script>

<button role="checkbox" aria-checked={checked} class:on={checked} onclick={() => (checked = !checked)}>
  <span class="moon"><i></i></span>
  {label}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0;
    border: 0;
    background: none;
    color: rgba(214, 219, 240, 0.5);
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
    transition: color 0.25s ease;
  }

  .on {
    color: rgba(236, 232, 230, 0.92);
  }

  button:hover {
    color: #fff;
  }

  button:focus-visible {
    outline: 1.5px solid rgba(255, 122, 54, 0.9);
    outline-offset: 6px;
    border-radius: 4px;
  }

  .moon {
    position: relative;
    width: 15px;
    height: 15px;
    overflow: hidden;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 65%, #ffc073, #ff5a16 48%, #c20a24);
    box-shadow: 0 0 0 1.5px rgba(150, 164, 224, 0.4);
    transition: box-shadow 0.4s ease;
  }

  .on .moon {
    box-shadow:
      0 0 0 1.5px rgba(255, 150, 92, 0.6),
      0 0 14px 1px rgba(255, 84, 20, 0.75);
  }

  i {
    position: absolute;
    inset: -1px;
    border-radius: 50%;
    background: #090b1b;
    transform: translate(3px, -2px);
    transition: transform 0.5s cubic-bezier(0.4, 0, 0.1, 1);
  }

  .on i {
    transform: translate(17px, -11px);
  }
</style>
