<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import Segmented from "@/lib/ui/Segmented.svelte";
  import Slider from "@/lib/ui/Slider.svelte";
  import Switch from "@/lib/ui/Switch.svelte";
  import EdgeStylePicker from "./EdgeStylePicker.svelte";
  import LookPicker from "./LookPicker.svelte";
  import VideoPicker from "./VideoPicker.svelte";
  import type { Field } from "./schema";

  interface Props {
    field: Field;
    value: unknown;
    order: number;
    onchange: (value: boolean | number | string | null) => void;
  }

  let { field, value, order, onchange }: Props = $props();

  const title = $derived(field.title ?? t(field.label));

  function parseSelect(raw: string): string | number {
    return field.key === "fpsCap" ? Number(raw) : raw;
  }
</script>

{#if field.heading}
  <h3 class="heading" style:--k={order}>{field.heading}</h3>
{/if}
{#if field.group === "edge" && field.key === "style" && field.kind === "select"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    <EdgeStylePicker options={field.options} value={String(value)} {onchange} />
  </div>
{:else if field.key === "customVideo"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    <VideoPicker value={(value as string | null) ?? null} {onchange} />
  </div>
{:else if field.key === "look"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    <LookPicker value={String(value)} {onchange} />
  </div>
{:else if field.key === "translate" && field.kind === "select"}
  <div class="row" style:--k={order}>
    <span class="title">{title}</span>
    <select
      class="select"
      value={String(value ?? "")}
      aria-label={title}
      onchange={(event) => onchange(event.currentTarget.value)}
    >
      {#each field.options as option (option.value)}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
  </div>
{:else if field.kind === "select" && field.options.length > 4}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    <Segmented
      options={field.options}
      value={String(value)}
      label={title}
      onchange={(raw) => onchange(parseSelect(raw))}
    />
  </div>
{:else}
  <div class="row" class:on={field.kind === "toggle" && value === true} style:--k={order}>
    <span class="title">
      {title}
      {#if field.hint}<small>{field.hint}</small>{/if}
    </span>
    {#if field.kind === "toggle"}
      <Switch checked={value === true} label={title} {onchange} />
    {:else if field.kind === "slider"}
      <Slider
        value={typeof value === "number" ? value : field.min}
        min={field.min}
        max={field.max}
        step={field.step}
        label={title}
        {onchange}
      />
    {:else}
      <Segmented
        options={field.options}
        value={String(value)}
        label={title}
        onchange={(raw) => onchange(parseSelect(raw))}
      />
    {/if}
  </div>
{/if}

<style>
  @keyframes row-in {
    from {
      opacity: 0;
      transform: translate3d(0, 10px, 0) scale(0.98);
      filter: blur(6px);
    }
  }

  .row,
  .title small {
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0;
    color: rgba(255, 255, 255, 0.5);
  }

  .heading {
    margin: 14px 0 0;
    font-size: 13px;
    font-weight: 800;
    letter-spacing: 0.02em;
    color: rgba(255, 255, 255, 0.86);
    animation: row-in 520ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 45ms);
  }

  .heading:first-child {
    margin-top: 0;
  }

  .block {
    animation: row-in 520ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 45ms);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: 56px;
    padding: 10px 14px 10px 18px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
    transition:
      background 260ms var(--ease-out),
      box-shadow 260ms var(--ease-out);
  }

  .row:hover {
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.11), rgba(255, 255, 255, 0.05));
  }

  .row.on {
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.1),
      inset 3px 0 0 oklch(from var(--np-accent) 0.78 max(c, 0.14) h);
  }

  .select {
    padding: 7px 10px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(20, 20, 26, 0.8);
    color: inherit;
    font: inherit;
    font-size: 13px;
  }

  .title {
    display: grid;
    gap: 2px;
    flex: 1;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .block {
    display: grid;
    gap: 10px;
    padding: 6px 0;
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }
</style>
