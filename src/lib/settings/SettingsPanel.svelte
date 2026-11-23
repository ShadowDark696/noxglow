<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { setSettings } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import PlaylistsPanel from "@/lib/player/PlaylistsPanel.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import FieldRow from "./FieldRow.svelte";
  import { sections, type Field, type SectionId } from "./schema";

  interface Props {
    onclose?: () => void;
    fill?: boolean;
  }

  let { onclose, fill = false }: Props = $props();

  const OFFSET_KEY = "noxglow.settingsOffset";
  const VISIBLE_EDGE = 80;

  let activeId = $state<SectionId>("light");
  let offset = $state(readOffset());
  let drag: { x: number; y: number } | null = null;

  const section = $derived(sections.find((entry) => entry.id === activeId) ?? sections[0]!);

  function readValue(field: Field): unknown {
    const group = settingsState.current?.[field.group];
    if (typeof group !== "object" || group === null) return undefined;
    return Object.entries(group).find(([name]) => name === field.key)?.[1];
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

  function writeValue(field: Field, value: boolean | number | string): void {
    const group = settingsState.current?.[field.group];
    if (typeof group !== "object" || group === null) return;
    setSettings({ [field.group]: { ...group, [field.key]: value } });
  }
</script>

<div
  class="settings"
  class:fill
  style:translate={fill ? null : `${offset.x}px ${offset.y}px`}
  use:glass={{ radius: 28, variant: "menu" }}
  role="dialog"
  aria-label={t("settings")}
>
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
    {#each sections as entry (entry.id)}
      <button class:active={entry.id === activeId} onclick={() => (activeId = entry.id)}>
        {t(entry.label)}
      </button>
    {/each}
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
      <h2>{t(section.label)}</h2>
      {#if onclose}
        <button class="close" aria-label="Close" onclick={onclose}><Icon name="close" size={16} /></button>
      {/if}
    </header>
    {#each section.fields as field (`${field.group}.${field.key}`)}
      <FieldRow {field} value={readValue(field)} onchange={(value) => writeValue(field, value)} />
    {/each}
    {#if section.id === "playlists"}
      <PlaylistsPanel />
    {/if}
  </section>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 190px 1fr;
    gap: var(--space-5);
    width: min(860px, 92vw);
    height: min(560px, 72vh);
    padding: var(--space-5);
    color: #fff;
  }

  .settings.fill {
    width: 100%;
    height: 100%;
  }

  nav {
    display: grid;
    align-content: start;
    gap: var(--space-1);
  }

  header {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: var(--space-1);
    background: linear-gradient(to bottom, rgba(20, 16, 24, 0.92) 70%, transparent);
  }

  h1,
  h2 {
    margin: 0 0 var(--space-3);
    font-size: 18px;
  }

  .handle {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  .handle:active {
    cursor: grabbing;
  }

  nav button {
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  nav button:hover,
  nav button.active {
    background: rgba(255, 255, 255, 0.14);
  }

  .close {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    margin-bottom: var(--space-3);
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    cursor: pointer;
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  section {
    overflow-y: auto;
    padding-right: var(--space-2);
  }
</style>
