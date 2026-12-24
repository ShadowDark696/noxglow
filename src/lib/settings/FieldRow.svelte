<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import Dropdown from "@/lib/ui/Dropdown.svelte";
  import Segmented from "@/lib/ui/Segmented.svelte";
  import Slider from "@/lib/ui/Slider.svelte";
  import Switch from "@/lib/ui/Switch.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import DesignPicker from "./DesignPicker.svelte";
  import ClipCache from "./ClipCache.svelte";
  import EdgeColors from "./EdgeColors.svelte";
  import EdgeStylePicker from "./EdgeStylePicker.svelte";
  import LookPicker from "./LookPicker.svelte";
  import MainDisplay from "./MainDisplay.svelte";
  import MusicMeter from "./MusicMeter.svelte";
  import VideoPicker from "./VideoPicker.svelte";
  import WallPicker from "./WallPicker.svelte";
  import type { Field } from "./schema";
  import { localField } from "./schemaEs";

  interface Props {
    field: Field;
    value: unknown;
    order: number;
    onchange: (value: boolean | number | string | string[] | null) => void;
  }

  let { field: rawField, value, order, onchange }: Props = $props();

  const field = $derived(localField(rawField));

  const title = $derived(field.title ?? t(field.label));

  function parseSelect(raw: string): string | number | boolean {
    if (field.key === "twoColors") return raw === "true";
    const isNumber = field.key === "fpsCap" || field.key === "sideCards" || field.key === "rows";
    return isNumber ? Number(raw) : raw;
  }
</script>

{#if field.heading}
  <h3 class="heading" style:--k={order}>{field.heading}</h3>
{/if}
{#if field.kind === "meter" && settingsState.current}
  <div class="block" style:--k={order}>
    <MusicMeter edge={settingsState.current.edge} label={title} />
  </div>
{:else if field.kind === "cache"}
  <div class="block" style:--k={order}>
    <ClipCache label={title} hint={field.hint} />
  </div>
{:else if field.kind === "wall"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <WallPicker value={String(value ?? "ember")} label={title} {onchange} />
  </div>
{:else if field.kind === "display"}
  <div class="block" style:--k={order}>
    <MainDisplay
      label={title}
      hint={field.hint}
      value={typeof value === "string" ? value : null}
      onchange={(next) => onchange(next)}
    />
  </div>
{:else if field.kind === "colors"}
  <div class="block" style:--k={order}>
    <EdgeColors
      colors={Array.isArray(value) ? value : []}
      isTwoColors={settingsState.current?.edge.twoColors ?? true}
      label={title}
      {onchange}
    />
  </div>
{:else if field.group === "edge" && field.key === "style" && field.kind === "select"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <EdgeStylePicker options={field.options} value={String(value)} {onchange} />
  </div>
{:else if field.key === "design" && field.kind === "select"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <DesignPicker options={field.options} value={String(value)} {onchange} />
  </div>
{:else if field.key === "customVideo"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <VideoPicker value={(value as string | null) ?? null} {onchange} />
  </div>
{:else if field.key === "look"}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <LookPicker value={String(value)} {onchange} />
  </div>
{:else if field.key === "translate" && field.kind === "select"}
  <div class="row" style:--k={order}>
    <span class="title">
      {title}
      {#if field.hint}<small>{field.hint}</small>{/if}
    </span>
    <Dropdown options={field.options} value={String(value ?? "")} label={title} {onchange} />
  </div>
{:else if field.kind === "select" && field.options.length > 4}
  <div class="block" style:--k={order}>
    <span class="caption">{title}</span>
    {#if field.hint}<p class="note">{field.hint}</p>{/if}
    <Segmented
      options={field.options}
      value={String(value)}
      label={title}
      onchange={(raw) => onchange(parseSelect(raw))}
    />
  </div>
{:else}
  <div class="row" style:--k={order}>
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
    {:else if field.kind === "select"}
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
    flex-wrap: wrap;
    align-items: center;
    gap: 10px var(--space-4);
    min-height: 56px;
    padding: 10px 14px 10px 18px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.05);
    transition: background 260ms var(--ease-out);
  }

  .row:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .title {
    display: grid;
    gap: 2px;
    flex: 1 1 220px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: rgba(255, 255, 255, 0.92);
  }

  .block {
    display: grid;
    gap: 10px;
    padding: 6px 0;
  }

  .note {
    margin: -4px 0 2px;
    font-size: 12px;
    line-height: 1.45;
    color: rgba(255, 255, 255, 0.55);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }
</style>
