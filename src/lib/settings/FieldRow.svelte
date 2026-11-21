<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import LookPicker from "./LookPicker.svelte";
  import type { Field } from "./schema";

  interface Props {
    field: Field;
    value: unknown;
    onchange: (value: boolean | number | string) => void;
  }

  let { field, value, onchange }: Props = $props();

  const title = $derived(field.title ?? t(field.label));

  function parseSelect(raw: string): string | number {
    return field.key === "fpsCap" ? Number(raw) : raw;
  }
</script>

{#if field.key === "look"}
  <span class="label">{title}</span>
  <LookPicker value={String(value)} {onchange} />
{:else}
  <div class="row">
    <span>{title}</span>
    {#if field.kind === "toggle"}
      <input
        type="checkbox"
        checked={value === true}
        onchange={(event) => onchange(event.currentTarget.checked)}
      />
    {:else if field.kind === "slider"}
      <input
        type="range"
        min={field.min}
        max={field.max}
        step={field.step}
        value={typeof value === "number" ? value : field.min}
        oninput={(event) => onchange(Number(event.currentTarget.value))}
      />
      <output>{typeof value === "number" ? value : ""}</output>
    {:else}
      <select value={String(value)} onchange={(event) => onchange(parseSelect(event.currentTarget.value))}>
        {#each field.options as option (option.value)}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    {/if}
  </div>
{/if}

<style>
  .label {
    display: block;
    padding: var(--space-2) 0 var(--space-1);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-2) 0;
  }

  span {
    flex: 1;
  }

  input[type="range"] {
    width: 180px;
    accent-color: var(--np-accent);
  }

  input[type="checkbox"] {
    width: 20px;
    height: 20px;
    accent-color: var(--np-accent);
  }

  output {
    min-width: 36px;
    font-size: 12px;
    text-align: right;
    opacity: 0.7;
  }

  select {
    padding: var(--space-1) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font: inherit;
  }

  option {
    color: #111;
  }
</style>
