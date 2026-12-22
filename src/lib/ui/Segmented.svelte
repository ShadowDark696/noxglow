<script lang="ts">
  import "@/styles/moon.css";

  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    options: Option[];
    value: string;
    label: string;
    faces?: boolean;
    onchange: (value: string) => void;
  }

  let { options, value, label, faces = false, onchange }: Props = $props();

  let host = $state<HTMLDivElement>();
  let mark = $state({ left: 0, top: 0, width: 0 });

  function measure(): void {
    const chosen = host?.querySelector<HTMLElement>('[aria-checked="true"]');
    if (!chosen) return;
    mark = {
      left: chosen.offsetLeft,
      top: chosen.offsetTop + chosen.offsetHeight - 2,
      width: chosen.offsetWidth,
    };
  }

  $effect(() => {
    void value;
    void options;
    measure();
  });

  $effect(() => {
    if (!host) return;
    const observer = new ResizeObserver(measure);
    observer.observe(host);
    for (const button of host.querySelectorAll("button")) observer.observe(button);
    return () => observer.disconnect();
  });

  function step(event: KeyboardEvent): void {
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!by) return;
    event.preventDefault();
    const from = options.findIndex((option) => option.value === value);
    const next = options[(from + by + options.length) % options.length];
    if (!next) return;
    onchange(next.value);
    host?.querySelector<HTMLElement>(`[data-value="${next.value}"]`)?.focus();
  }
</script>

<div class="segmented" role="radiogroup" aria-label={label} bind:this={host}>
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={option.value === value}
      tabindex={option.value === value ? 0 : -1}
      data-value={option.value}
      style:font-family={faces && option.value !== "auto" ? `"${option.value}"` : null}
      onclick={() => onchange(option.value)}
      onkeydown={step}
    >
      {option.label}
    </button>
  {/each}
  <span
    class="mark"
    aria-hidden="true"
    style:width="{mark.width}px"
    style:translate="{mark.left}px {mark.top}px"
  ></span>
</div>

<style>
  .segmented {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 20px;
  }

  .mark {
    position: absolute;
    top: 0;
    left: 0;
    height: 2px;
    border-radius: 1px;
    background: var(--moon-lit);
    box-shadow: 0 0 10px oklch(from var(--moon-lit) l c h / 0.7);
    transition:
      translate 420ms cubic-bezier(0.4, 0, 0.1, 1),
      width 420ms cubic-bezier(0.4, 0, 0.1, 1);
  }

  button {
    height: 32px;
    padding: 0;
    border: 0;
    background: none;
    color: rgba(232, 228, 242, 0.56);
    font: inherit;
    font-size: 13.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition: color 220ms var(--ease-out);
  }

  button:hover,
  button[aria-checked="true"] {
    color: #fff;
  }

  button:focus-visible {
    border-radius: 3px;
    outline: 1.5px solid var(--moon-lit);
    outline-offset: 4px;
  }
</style>
