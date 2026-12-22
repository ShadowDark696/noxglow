<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import Dropdown from "@/lib/ui/Dropdown.svelte";
  import Segmented from "@/lib/ui/Segmented.svelte";
  import Slider from "@/lib/ui/Slider.svelte";
  import Switch from "@/lib/ui/Switch.svelte";
  import ClipCache from "./ClipCache.svelte";
  import DesignPicker from "./DesignPicker.svelte";
  import EdgeColors from "./EdgeColors.svelte";
  import EdgeStylePicker from "./EdgeStylePicker.svelte";
  import { showValue } from "./fieldValue";
  import LookPicker from "./LookPicker.svelte";
  import MainDisplay from "./MainDisplay.svelte";
  import MusicMeter from "./MusicMeter.svelte";
  import type { Field } from "./schema";
  import { localField } from "./schemaEs";
  import VideoPicker from "./VideoPicker.svelte";

  interface Props {
    field: Field;
    value: unknown;
    order: number;
    onchange: (value: boolean | number | string | string[] | null) => void;
  }

  let { field: rawField, value, order, onchange }: Props = $props();

  const LONG_LISTS = ["translate"];
  const NUMBERS = ["fpsCap", "sideCards"];
  const GALLERIES = ["edge.style", "player.design", "lyrics.look", "lyrics.font", "wallpaper.customVideo"];

  const field = $derived(localField(rawField));
  const title = $derived(field.title ?? t(field.label));
  const path = $derived(`${field.group}.${field.key}`);

  function parseSelect(raw: string): string | number | boolean {
    if (field.key === "twoColors") return raw === "true";
    return NUMBERS.includes(field.key) ? Number(raw) : raw;
  }
</script>

{#if field.heading}
  <h3 class="set-head" style:--k={order}>{field.heading}</h3>
{/if}
{#if field.kind === "select" && GALLERIES.includes(path)}
  <div class="set-block" style:--k={order}>
    <span class="set-title">
      {title}
      {#if field.hint}<small>{field.hint}</small>{/if}
    </span>
    {#if path === "edge.style"}
      <EdgeStylePicker options={field.options} value={String(value)} {onchange} />
    {:else if path === "player.design"}
      <DesignPicker options={field.options} value={String(value)} {onchange} />
    {:else if path === "lyrics.look"}
      <LookPicker value={String(value)} {onchange} />
    {:else if path === "lyrics.font"}
      <Segmented options={field.options} value={String(value)} label={title} faces {onchange} />
    {:else}
      <VideoPicker value={(value as string | null) ?? null} {onchange} />
    {/if}
  </div>
{:else}
  <div class="set-row" style:--k={order}>
    <span class="set-title">
      {title}
      {#if field.hint}<small>{field.hint}</small>{/if}
    </span>
    {#if field.kind === "toggle"}
      <Switch checked={value === true} label={title} {onchange} />
    {:else if field.kind === "slider"}
      {@const amount = typeof value === "number" ? value : field.min}
      <Slider
        value={amount}
        min={field.min}
        max={field.max}
        step={field.step}
        label={title}
        shown={showValue(amount, field.unit ?? "percent", t("off"))}
        {onchange}
      />
    {:else if field.kind === "select" && LONG_LISTS.includes(field.key)}
      <Dropdown options={field.options} value={String(value ?? "")} label={title} {onchange} />
    {:else if field.kind === "select"}
      <Segmented
        options={field.options}
        value={String(value)}
        label={title}
        onchange={(raw) => onchange(parseSelect(raw))}
      />
    {:else if field.kind === "meter" && settingsState.current}
      <MusicMeter edge={settingsState.current.edge} label={title} />
    {:else if field.kind === "cache"}
      <ClipCache />
    {:else if field.kind === "display"}
      <MainDisplay label={title} value={typeof value === "string" ? value : null} {onchange} />
    {:else if field.kind === "colors"}
      <EdgeColors
        colors={Array.isArray(value) ? value : []}
        isTwoColors={settingsState.current?.edge.twoColors ?? true}
        label={title}
        {onchange}
      />
    {/if}
  </div>
{/if}
