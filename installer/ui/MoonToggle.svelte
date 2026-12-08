<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
  }

  let { checked = $bindable(), label }: Props = $props();
</script>

<label class="toggle" class:checked>
  <input type="checkbox" bind:checked />
  <span class="moon" aria-hidden="true">
    <span class="shadow"></span>
  </span>
  <span class="label">{label}</span>
</label>

<style>
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 12px;
    cursor: pointer;
  }

  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .moon {
    position: relative;
    width: 18px;
    height: 18px;
    flex: none;
    border-radius: 50%;
    overflow: hidden;
    background: radial-gradient(circle at 35% 30%, #fff6e8, #ffb27a 45%, #ff4d6d 80%);
    box-shadow: 0 0 0 1px rgba(255, 220, 200, 0.35);
    transition: box-shadow 0.4s ease;
  }

  .shadow {
    position: absolute;
    inset: -1px;
    border-radius: 50%;
    background: #0a1033;
    transform: translateX(5px);
    transition: transform 0.55s cubic-bezier(0.3, 0.9, 0.25, 1);
  }

  .checked .moon {
    box-shadow:
      0 0 0 1px rgba(255, 220, 200, 0.6),
      0 0 14px rgba(255, 120, 80, 0.75);
  }

  .checked .shadow {
    transform: translateX(22px);
  }

  .label {
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 15px;
    font-weight: 500;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: rgba(214, 222, 255, 0.55);
    transition: color 0.3s ease;
  }

  .checked .label {
    color: rgba(236, 240, 255, 0.92);
  }

  .toggle:hover .label {
    color: #fff;
  }

  input:focus-visible + .moon {
    outline: 1px solid rgba(255, 255, 255, 0.7);
    outline-offset: 3px;
  }
</style>
