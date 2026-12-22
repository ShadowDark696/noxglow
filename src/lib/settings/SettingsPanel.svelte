<script lang="ts">
  import "@fontsource/gloock/latin-400.css";
  import "@fontsource/libre-franklin/latin-400.css";
  import "@fontsource/libre-franklin/latin-500.css";
  import "@/styles/moon.css";
  import "./settings.css";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import PlaylistsPanel from "@/lib/player/PlaylistsPanel.svelte";
  import { autoSync, setAutoSync } from "@/lib/stores/autoSync.svelte";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import { ui } from "@/lib/stores/ui.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import { slideSection } from "@/lib/ui/motion";
  import EdgePreview from "./EdgePreview.svelte";
  import ExtensionNotice from "./ExtensionNotice.svelte";
  import FieldRow from "./FieldRow.svelte";
  import GeneralPanel from "./GeneralPanel.svelte";
  import IntegrationsPanel from "./IntegrationsPanel.svelte";
  import LocalFolders from "./LocalFolders.svelte";
  import { BEND, layOut, orbitPath, ROW } from "./orbit";
  import ProviderOrder from "./ProviderOrder.svelte";
  import RemotePanel from "./RemotePanel.svelte";
  import { isAwake, sections, visibleFields, type Field, type SectionId } from "./schema";
  import { say } from "./schemaEs";
  import ShareEdgeToggle from "./ShareEdgeToggle.svelte";
  import StickersPanel from "./StickersPanel.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";
  import TranslateNote from "./TranslateNote.svelte";

  interface Props {
    onclose?: () => void;
    fill?: boolean;
  }

  let { onclose, fill = false }: Props = $props();

  const OFFSET_KEY = "noxglow.settingsOffset";
  const VISIBLE_EDGE = 80;
  const orbit = layOut(sections.map((entry) => entry.block));

  let activeId = $state<SectionId>(sections.find((entry) => entry.id === ui.settingsSection)?.id ?? "light");
  let scroller = $state<HTMLDivElement>();
  let offset = $state(readOffset());
  let drag: { x: number; y: number } | null = null;

  const slot = $derived(
    Math.max(
      0,
      sections.findIndex((entry) => entry.id === activeId),
    ),
  );
  const section = $derived(sections[slot]!);
  const settings = $derived(settingsState.current);
  const isOn = $derived(settings ? isAwake(section, settings) : false);
  const fields = $derived(settings ? visibleFields(section, settings) : []);

  function surface(node: HTMLElement) {
    if (!fill) return glass(node, { radius: 30, variant: "menu" });
  }

  function pick(id: SectionId): void {
    activeId = id;
    ui.settingsSection = id;
    ui.settingsScroll = 0;
    if (scroller) scroller.scrollTop = 0;
  }

  onMount(() => {
    if (scroller) scroller.scrollTop = ui.settingsScroll;
  });

  function readValue(field: Field): unknown {
    const group = settingsState.current?.[field.group];
    if (typeof group !== "object" || group === null) return undefined;
    return Reflect.get(group, field.key);
  }

  function readOffset(): { x: number; y: number } {
    try {
      const value = JSON.parse(localStorage.getItem(OFFSET_KEY) ?? "null");
      if (typeof value?.x === "number" && typeof value?.y === "number") return { x: value.x, y: value.y };
    } catch {
      return { x: 0, y: 0 };
    }
    return { x: 0, y: 0 };
  }

  function limit(value: number, half: number): number {
    const reach = Math.max(0, half - VISIBLE_EDGE);
    return Math.min(reach, Math.max(-reach, value));
  }

  function startDrag(event: PointerEvent): void {
    if (fill || event.button !== 0 || (event.target as HTMLElement).closest("button")) return;
    drag = { x: event.clientX - offset.x, y: event.clientY - offset.y };
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function moveDrag(event: PointerEvent): void {
    if (!drag) return;
    offset = {
      x: limit(event.clientX - drag.x, window.innerWidth / 2),
      y: limit(event.clientY - drag.y, window.innerHeight / 2),
    };
  }

  function endDrag(): void {
    if (!drag) return;
    drag = null;
    localStorage.setItem(OFFSET_KEY, JSON.stringify(offset));
  }

  function writeValue(field: Field, value: boolean | number | string | string[] | null): void {
    const next = field.key === "translate" && value === "" ? null : value;
    patchSettings(field.group, { [field.key]: next });
  }
</script>

<div
  class="settings"
  class:fill
  style:translate={fill ? null : `${offset.x}px ${offset.y}px`}
  use:surface
  role="dialog"
  aria-label={t("settings")}
>
  {#if section.id === "light" && isOn && settings}
    <EdgePreview settings={settings.edge} />
  {/if}
  <nav>
    <h1
      class:handle={!fill}
      onpointerdown={startDrag}
      onpointermove={moveDrag}
      onpointerup={endDrag}
      onpointercancel={endDrag}
    >
      {t("settings")}
    </h1>
    <div class="orbit" style:height="{orbit.height}px">
      <svg width={BEND + 1} height={orbit.height} aria-hidden="true">
        <path d={orbitPath(orbit.height)} />
      </svg>
      <span
        class="traveller"
        aria-hidden="true"
        style:offset-path={`path("${orbitPath(orbit.height)}")`}
        style:offset-distance="{orbit.stops[slot]!.travelled}%"
      >
        <span class="moon" style:--phase={slot / (sections.length - 1)}></span>
      </span>
      {#each sections as entry, index (entry.id)}
        {@const stop = orbit.stops[index]!}
        <button
          type="button"
          class:active={index === slot}
          aria-current={index === slot ? "page" : undefined}
          style:top="{stop.y - ROW / 2}px"
          style:padding-left="{stop.x + 20}px"
          onclick={() => pick(entry.id)}
        >
          {t(entry.label)}
        </button>
      {/each}
    </div>
  </nav>
  <section>
    <header
      role="presentation"
      class:handle={!fill}
      onpointerdown={startDrag}
      onpointermove={moveDrag}
      onpointerup={endDrag}
      onpointercancel={endDrag}
    >
      {#key activeId}
        <div in:slideSection>
          <h2>{t(section.label)}</h2>
          <p>{say(section.blurb)}</p>
        </div>
      {/key}
      {#if onclose}
        <button type="button" class="close" aria-label={t("close")} onclick={onclose}>
          <Icon name="close" size={16} />
        </button>
      {/if}
    </header>
    <div
      class="scroll"
      bind:this={scroller}
      onscroll={(event) => (ui.settingsScroll = event.currentTarget.scrollTop)}
    >
      {#key activeId}
        <div class="fields">
          {#each fields as field, index (`${field.group}.${field.key}`)}
            <FieldRow
              {field}
              order={index}
              value={readValue(field)}
              onchange={(value) => writeValue(field, value)}
            />
          {/each}
          {#if section.id === "light" && isOn}
            <ShareEdgeToggle />
          {:else if section.id === "lyrics" && isOn}
            <TranslateNote />
            <SwitchBlock
              title={t("lyricAutoSync")}
              hint={t("lyricAutoSyncHint")}
              checked={autoSync.on}
              onchange={setAutoSync}
            />
            <ProviderOrder />
          {:else if section.id === "desktop"}
            <StickersPanel />
          {:else if section.id === "sources"}
            <ExtensionNotice />
            <LocalFolders />
          {:else if section.id === "playlists"}
            <PlaylistsPanel embedded />
          {:else if section.id === "integrations"}
            <IntegrationsPanel />
          {:else if section.id === "remote"}
            <RemotePanel />
          {:else if section.id === "general"}
            <GeneralPanel />
          {/if}
        </div>
      {/key}
    </div>
  </section>
</div>

<style>
  .settings {
    position: relative;
    display: grid;
    grid-template-columns: 206px minmax(0, 1fr);
    width: min(900px, 92vw);
    height: min(640px, 82vh);
    overflow: hidden;
  }

  .settings.fill {
    width: 100%;
    height: 100%;
    background: linear-gradient(180deg, #100e17, rgba(16, 14, 23, 0.82) 140px);
  }

  nav,
  section {
    position: relative;
    min-height: 0;
  }

  nav {
    padding: 34px 0 20px 34px;
    overflow: hidden auto;
    scrollbar-width: none;
  }

  h1 {
    margin: 0 0 24px;
    color: var(--ink-soft);
    font-size: 13px;
    font-weight: 500;
  }

  .orbit {
    position: relative;
  }

  svg {
    position: absolute;
    overflow: visible;
  }

  path {
    fill: none;
    stroke: rgba(232, 228, 242, 0.16);
  }

  .traveller {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 1;
    offset-rotate: 0deg;
    transition: offset-distance 620ms cubic-bezier(0.4, 0, 0.1, 1);
  }

  .orbit button {
    position: absolute;
    right: 0;
    left: 0;
    height: 34px;
    border: 0;
    background: none;
    color: var(--ink-soft);
    font-family: var(--serif);
    font-size: 17px;
    line-height: 34px;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
    transition: color 240ms var(--ease-out);
  }

  .orbit button:hover,
  .orbit button.active {
    color: #fff;
  }

  .orbit button:focus-visible {
    border-radius: 6px;
    outline: 1.5px solid var(--moon-lit);
    outline-offset: -3px;
  }

  section {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 24px 30px 12px 26px;
  }

  h2 {
    margin: 0;
    font-family: var(--serif);
    font-size: 38px;
    font-weight: 400;
    line-height: 1.15;
  }

  header p {
    margin: 4px 0 0;
    color: var(--ink-soft);
    font-size: 13.5px;
  }

  .handle {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  .handle:active {
    cursor: grabbing;
  }

  .close {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--ink-soft);
    cursor: pointer;
    transition: color 200ms var(--ease-out);
  }

  .close:hover {
    color: #fff;
  }

  .scroll {
    min-height: 0;
    margin-right: 14px;
    padding: 10px 10px 34px 26px;
    overflow-y: auto;
    mask-image: linear-gradient(to bottom, transparent, #000 14px, #000 calc(100% - 30px), transparent);
    scrollbar-gutter: stable;
  }

  .scroll::-webkit-scrollbar {
    width: 8px;
  }

  .scroll::-webkit-scrollbar-track {
    background: transparent;
  }

  .scroll::-webkit-scrollbar-thumb {
    border: 3px solid transparent;
    border-radius: 4px;
    background: rgba(232, 228, 242, 0.26) padding-box;
  }

  .scroll::-webkit-scrollbar-thumb:hover {
    background: var(--moon-lit) padding-box;
  }
</style>
