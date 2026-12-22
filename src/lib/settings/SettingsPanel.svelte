<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { onMount } from "svelte";
  import { openLogs } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { say } from "./schemaEs";
  import PlaylistsPanel from "@/lib/player/PlaylistsPanel.svelte";
  import { autoSync, setAutoSync } from "@/lib/stores/autoSync.svelte";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import { ui } from "@/lib/stores/ui.svelte";
  import Icon, { type IconName } from "@/lib/ui/Icon.svelte";
  import { slideSection } from "@/lib/ui/motion";
  import EdgePreview from "./EdgePreview.svelte";
  import ExtensionNotice from "./ExtensionNotice.svelte";
  import FieldRow from "./FieldRow.svelte";
  import IntegrationsPanel from "./IntegrationsPanel.svelte";
  import LocalFolders from "./LocalFolders.svelte";
  import RemotePanel from "./RemotePanel.svelte";
  import ShareEdgeToggle from "./ShareEdgeToggle.svelte";
  import ShortcutsPanel from "./ShortcutsPanel.svelte";
  import StickersPanel from "./StickersPanel.svelte";
  import StoragePanel from "./StoragePanel.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";
  import SystemPanel from "./SystemPanel.svelte";
  import ProviderOrder from "./ProviderOrder.svelte";
  import TranslateNote from "./TranslateNote.svelte";
  import UpdateButton from "./UpdateButton.svelte";
  import { sections, type Field, type SectionId } from "./schema";

  interface Props {
    onclose?: () => void;
    fill?: boolean;
  }

  let { onclose, fill = false }: Props = $props();

  const OFFSET_KEY = "noxglow.settingsOffset";
  const VISIBLE_EDGE = 80;

  let activeId = $state<SectionId>(sections.find((entry) => entry.id === ui.settingsSection)?.id ?? "light");
  let scroller = $state<HTMLDivElement>();
  let goingDown = $state(true);
  let offset = $state(readOffset());
  let drag: { x: number; y: number } | null = null;

  const section = $derived(sections.find((entry) => entry.id === activeId) ?? sections[0]!);
  const shownFields = $derived(
    section.fields.filter(
      (field) => !field.when || (settingsState.current && field.when(settingsState.current)),
    ),
  );
  const slot = $derived(
    Math.max(
      0,
      sections.findIndex((entry) => entry.id === activeId),
    ),
  );

  function surface(node: HTMLElement) {
    if (!fill) return glass(node, { radius: 30, variant: "menu" });
  }

  function pick(id: SectionId): void {
    const next = sections.findIndex((entry) => entry.id === id);
    goingDown = next >= slot;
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
  <nav class:down={goingDown} style:--slot={slot}>
    <h1
      class:handle={!fill}
      onpointerdown={startDrag}
      onpointermove={moveDrag}
      onpointerup={endDrag}
      onpointercancel={endDrag}
    >
      {t("settings")}
    </h1>
    <div class="rail">
      <span class="indicator" aria-hidden="true"></span>
      {#each sections as entry (entry.id)}
        <button class:active={entry.id === activeId} onclick={() => pick(entry.id)}>
          <span class="glyph"><Icon name={entry.icon as IconName} size={16} /></span>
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
        <div class="title" in:slideSection>
          <h2>{t(section.label)}</h2>
          <p>{say(section.blurb)}</p>
        </div>
      {/key}
      {#if onclose}
        <button class="close" aria-label={t("close")} onclick={onclose}>
          <Icon name="close" size={15} />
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
          {#if section.id === "light" && settingsState.current}
            <EdgePreview settings={settingsState.current.edge} />
          {/if}
          {#each shownFields as field, index (`${field.group}.${field.key}`)}
            <FieldRow
              {field}
              order={index}
              value={readValue(field)}
              onchange={(value) => writeValue(field, value)}
            />
          {/each}
          {#if section.id === "light"}
            <ShareEdgeToggle />
          {/if}
          {#if section.id === "performance"}
            <button class="logs" onclick={() => openLogs()}>{t("openLogs")}</button>
          {/if}
          {#if section.id === "lyrics"}
            <SwitchBlock
              title={t("lyricAutoSync")}
              hint={t("lyricAutoSyncHint")}
              checked={autoSync.on}
              onchange={setAutoSync}
            />
            <TranslateNote />
            <ProviderOrder />
          {/if}
          {#if section.id === "playlists"}
            <PlaylistsPanel embedded />
          {/if}
          {#if section.id === "integrations"}
            <IntegrationsPanel />
          {/if}
          {#if section.id === "remote"}
            <RemotePanel />
          {/if}
          {#if section.id === "extras"}
            <SystemPanel />
            <LocalFolders />
            <StickersPanel />
            <ShortcutsPanel />
            <ExtensionNotice />
            <StoragePanel />
            <UpdateButton />
          {/if}
        </div>
      {/key}
    </div>
  </section>
</div>

<style>
  .settings {
    --item: 42px;
    --gap: 4px;
    display: grid;
    grid-template-columns: 214px 1fr;
    width: min(900px, 92vw);
    height: min(600px, 76vh);
    overflow: hidden;
    color: #fff;
  }

  .settings.fill {
    width: 100%;
    height: 100%;
    background: linear-gradient(180deg, #100e17, rgba(16, 14, 23, 0.78) 140px);
  }

  .fill nav {
    background: none;
    box-shadow: none;
  }

  nav {
    display: grid;
    align-content: start;
    gap: 18px;
    padding: 26px 14px 26px 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.05), rgba(255, 255, 255, 0.015));
    box-shadow: inset -1px 0 0 rgba(255, 255, 255, 0.07);
  }

  h1 {
    margin: 0;
    padding-left: 12px;
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.03em;
  }

  .rail {
    position: relative;
    display: grid;
    gap: var(--gap);
  }

  .indicator {
    position: absolute;
    top: calc(var(--slot) * (var(--item) + var(--gap)));
    right: 0;
    bottom: calc(100% - var(--slot) * (var(--item) + var(--gap)) - var(--item));
    left: 0;
    border-radius: 13px;
    background: rgba(255, 255, 255, 0.11);
    transition:
      top 300ms var(--ease-out),
      bottom 580ms cubic-bezier(0.34, 1.3, 0.5, 1);
  }

  nav.down .indicator {
    transition:
      top 580ms cubic-bezier(0.34, 1.3, 0.5, 1),
      bottom 300ms var(--ease-out);
  }

  .rail button {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    height: var(--item);
    padding: 0 14px;
    border: 0;
    border-radius: 13px;
    background: transparent;
    color: rgba(255, 255, 255, 0.64);
    font: inherit;
    font-size: 14px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    transition:
      color 240ms var(--ease-out),
      transform 300ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .rail button:hover {
    color: #fff;
    transform: translateX(3px);
  }

  .rail button.active {
    color: #fff;
    transform: translateX(4px);
  }

  .glyph {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.06);
    transition:
      background 260ms var(--ease-out),
      color 260ms var(--ease-out),
      transform 360ms cubic-bezier(0.34, 1.6, 0.5, 1);
  }

  .rail button:hover .glyph {
    transform: rotate(-8deg) scale(1.08);
  }

  .rail button.active .glyph {
    background: oklch(from var(--np-accent) 0.78 max(c, 0.14) h / 0.9);
    color: #0b0b0f;
  }

  .title p {
    margin: 4px 0 0;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.55);
  }

  section {
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 0;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 24px 22px 10px 28px;
  }

  h2 {
    margin: 0;
    font-size: 26px;
    font-weight: 800;
    letter-spacing: -0.035em;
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
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.25);
    color: inherit;
    cursor: pointer;
    transition:
      transform 420ms cubic-bezier(0.34, 1.6, 0.5, 1),
      background 220ms var(--ease-out);
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.2);
    transform: rotate(90deg) scale(1.08);
  }

  .scroll {
    min-height: 0;
    overflow-y: auto;
    padding: 8px 18px 28px 28px;
    -webkit-mask-image: linear-gradient(
      to bottom,
      transparent,
      #000 14px,
      #000 calc(100% - 28px),
      transparent
    );
    mask-image: linear-gradient(to bottom, transparent, #000 14px, #000 calc(100% - 28px), transparent);
    scrollbar-gutter: stable;
  }

  .scroll::-webkit-scrollbar {
    width: 10px;
  }

  .scroll::-webkit-scrollbar-track {
    background: transparent;
  }

  .scroll::-webkit-scrollbar-thumb {
    border: 3px solid transparent;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.16) padding-box;
  }

  .scroll::-webkit-scrollbar-thumb:hover {
    background: oklch(from var(--np-accent) 0.8 max(c, 0.12) h / 0.7) padding-box;
  }

  .logs {
    justify-self: start;
    margin-top: var(--space-2);
    padding: 8px 14px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .logs:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  .fields {
    display: grid;
    gap: 8px;
  }
</style>
