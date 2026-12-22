<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import Icon from "@/lib/ui/Icon.svelte";
  import { popIn, popOut } from "@/lib/ui/motion";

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

  const MENU_GAP = 6;
  const MENU_MAX = 300;

  let isOpen = $state(false);
  let trigger = $state<HTMLButtonElement>();
  let place = $state({ left: 0, top: 0, width: 180, isAbove: false });
  let focusIndex = $state(0);

  const current = $derived(options.find((option) => option.value === value) ?? options[0]);

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function open(): void {
    if (!trigger) return;
    const rect = trigger.getBoundingClientRect();
    const height = Math.min(MENU_MAX, options.length * 36 + 12);
    const isAbove = rect.bottom + height + MENU_GAP > innerHeight && rect.top > height;
    place = {
      left: Math.min(rect.left, innerWidth - Math.max(rect.width, 180) - 8),
      top: isAbove ? rect.top - height - MENU_GAP : rect.bottom + MENU_GAP,
      width: Math.max(rect.width, 180),
      isAbove,
    };
    focusIndex = Math.max(
      0,
      options.findIndex((option) => option.value === value),
    );
    isOpen = true;
  }

  function choose(option: Option): void {
    isOpen = false;
    if (option.value !== value) onchange(option.value);
    trigger?.focus();
  }

  function onKey(event: KeyboardEvent): void {
    if (!isOpen) {
      if (["Enter", " ", "ArrowDown"].includes(event.key)) {
        event.preventDefault();
        open();
      }
      return;
    }
    if (event.key === "Escape") isOpen = false;
    else if (event.key === "ArrowDown") focusIndex = (focusIndex + 1) % options.length;
    else if (event.key === "ArrowUp") focusIndex = (focusIndex - 1 + options.length) % options.length;
    else if (event.key === "Enter" || event.key === " ") {
      const option = options[focusIndex];
      if (option) choose(option);
    } else return;
    event.preventDefault();
  }

  function closeOutside(node: HTMLElement) {
    const onDown = (event: PointerEvent) => {
      const target = event.target as Node;
      if (!node.contains(target) && !trigger?.contains(target)) isOpen = false;
    };
    const onScroll = (event: Event) => {
      if (!node.contains(event.target as Node)) isOpen = false;
    };
    addEventListener("pointerdown", onDown, true);
    addEventListener("scroll", onScroll, true);
    addEventListener("resize", onScroll);
    return {
      destroy() {
        removeEventListener("pointerdown", onDown, true);
        removeEventListener("scroll", onScroll, true);
        removeEventListener("resize", onScroll);
      },
    };
  }
</script>

<button
  bind:this={trigger}
  class="trigger"
  class:open={isOpen}
  type="button"
  aria-haspopup="listbox"
  aria-expanded={isOpen}
  aria-label={label}
  onclick={() => (isOpen ? (isOpen = false) : open())}
  onkeydown={onKey}
>
  <span class="current">{current?.label ?? ""}</span>
  <span class="chevron"><Icon name="chevron" size={14} /></span>
</button>

{#if isOpen}
  <div
    class="menu"
    class:above={place.isAbove}
    role="listbox"
    aria-label={label}
    tabindex="-1"
    style:left="{place.left}px"
    style:top="{place.top}px"
    style:width="{place.width}px"
    use:portal
    use:closeOutside
    use:glass={{ radius: 16, variant: "menu" }}
    in:popIn={{ y: place.isAbove ? 8 : -8, origin: place.isAbove ? "bottom center" : "top center" }}
    out:popOut
    onkeydown={onKey}
  >
    {#each options as option, index (option.value)}
      <button
        type="button"
        class="option"
        class:selected={option.value === value}
        class:focused={index === focusIndex}
        role="option"
        aria-selected={option.value === value}
        onpointerenter={() => (focusIndex = index)}
        onclick={() => choose(option)}
      >
        <span>{option.label}</span>
        {#if option.value === value}<Icon name="check" size={13} />{/if}
      </button>
    {/each}
  </div>
{/if}

<style>
  .trigger {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    min-width: 132px;
    height: 36px;
    padding: 0 12px 0 16px;
    border: 0;
    border-radius: 999px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.06));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.28),
      inset 0 0 0 1px rgba(255, 255, 255, 0.1),
      0 6px 16px -8px rgba(0, 0, 0, 0.6);
    color: #fff;
    font: inherit;
    font-size: 13px;
    font-weight: 650;
    cursor: pointer;
    transition:
      background 220ms var(--ease-out),
      transform 300ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .trigger:hover {
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.2), rgba(255, 255, 255, 0.09));
  }

  .trigger:active {
    transform: scale(0.97);
  }

  .trigger:focus-visible {
    outline: 2px solid oklch(from var(--np-accent) 0.8 max(c, 0.14) h);
    outline-offset: 2px;
  }

  .current {
    flex: 1;
    text-align: left;
    white-space: nowrap;
  }

  .chevron {
    display: grid;
    opacity: 0.7;
    transform: rotate(90deg);
    transition: transform 300ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .open .chevron {
    transform: rotate(270deg);
  }

  .menu {
    position: fixed;
    z-index: 1000;
    display: grid;
    gap: 2px;
    max-height: 300px;
    overflow-y: auto;
    padding: 6px;
    color: #fff;
    scrollbar-width: thin;
  }

  .option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    height: 34px;
    padding: 0 12px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: rgba(255, 255, 255, 0.82);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .option.focused {
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
  }

  .option.selected {
    background: oklch(from var(--np-accent) 0.72 max(c, 0.12) h / 0.35);
    color: #fff;
  }
</style>
