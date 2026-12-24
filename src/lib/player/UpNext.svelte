<script lang="ts">
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { playTrack, queueRemove, queueReorder } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { openSongMenu } from "@/lib/stores/songMenu.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import { popOut } from "@/lib/ui/motion";
  import { sourceName } from "./sources";

  const entries = $derived(nowPlaying.track ? [nowPlaying.track, ...library.upNext] : library.upNext);
  const chosen = $derived(settingsState.current?.source ?? "auto");
  const source = $derived(sourceName(chosen === "auto" ? (nowPlaying.track?.source ?? "auto") : chosen));
  const rows = $derived.by(() => {
    const seenIds: string[] = [];
    return entries.map((track, index) => {
      const seen = seenIds.filter((id) => id === track.id).length;
      seenIds.push(track.id);
      return { track, index, key: seen === 0 ? track.id : `${track.id}#${seen}` };
    });
  });
  const mosaic = $derived(rows.slice(0, 4));
  const base = $derived(nowPlaying.track ? 1 : 0);
  let dragFrom = $state<number | null>(null);
  let dragTo = $state<number | null>(null);

  function springy(t: number): number {
    return 1 - Math.pow(1 - t, 3) * Math.cos(t * Math.PI * 1.4);
  }

  function queueIndex(listIndex: number): number {
    return listIndex - base;
  }

  function indexAt(event: PointerEvent): number | null {
    const item = document.elementFromPoint(event.clientX, event.clientY)?.closest("li");
    const raw = item?.getAttribute("data-index");
    if (raw === null || raw === undefined) return null;
    return Math.max(0, queueIndex(Number(raw)));
  }

  function onMove(event: PointerEvent): void {
    if (dragFrom === null) return;
    const over = indexAt(event);
    if (over !== null) dragTo = over;
  }

  function onRelease(event: PointerEvent): void {
    const from = dragFrom;
    const to = dragFrom === null ? null : (indexAt(event) ?? dragTo);
    stopDrag();
    if (from === null || to === null || from === to) return;
    queueReorder(from, to);
  }

  function stopDrag(): void {
    dragFrom = null;
    dragTo = null;
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onRelease);
    window.removeEventListener("pointercancel", stopDrag);
  }

  function beginDrag(event: PointerEvent, listIndex: number): void {
    const from = queueIndex(listIndex);
    if (from < 0) return;
    event.preventDefault();
    dragFrom = from;
    dragTo = from;
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onRelease);
    window.addEventListener("pointercancel", stopDrag);
  }

  onDestroy(stopDrag);
</script>

<aside class="up-next">
  <header>
    <div class="mosaic">
      {#each mosaic as row (row.key)}
        <Cover url={row.track.artworkUrl} title={row.track.title} size={scaled(19)} radius={0} />
      {/each}
    </div>
    <div class="titles">
      <strong>
        {t("continuePlaying")} <span class="chevron"><Icon name="chevron" size={scaled(11)} /></span>
      </strong>
      <span>{source ? t("upNextOn", { name: source }) : t("upNext")}</span>
    </div>
  </header>
  {#if rows.length === 0}
    <p class="hint">{t("emptyHint")}</p>
  {/if}
  <ul>
    {#each rows as row (row.key)}
      {@const track = row.track}
      {@const index = row.index}
      <li
        animate:flip={{ duration: 520, easing: springy }}
        out:popOut
        style:--k={Math.min(index, 12)}
        data-index={index}
        class:dragging={dragFrom !== null && dragFrom === queueIndex(index)}
        class:drop={dragFrom !== null &&
          dragTo !== null &&
          dragFrom !== dragTo &&
          dragTo === queueIndex(index)}
      >
        <button
          class:active={index === 0 && nowPlaying.track !== null}
          onclick={() => playTrack(track)}
          oncontextmenu={(event) =>
            openSongMenu(
              event,
              track,
              queueIndex(index) >= 0
                ? [{ label: t("removeFromQueue"), danger: true, run: () => queueRemove(queueIndex(index)) }]
                : [],
            )}
        >
          <Cover url={track.artworkUrl} title={track.title} size={scaled(32)} radius={scaled(5)} />
          <span class="text">
            <b>{track.title}</b>
            <i>{track.artist}</i>
          </span>
          {#if index === 0 && nowPlaying.track}
            <span class="bars" class:playing={nowPlaying.isPlaying}><s></s><s></s><s></s></span>
          {/if}
        </button>
        {#if queueIndex(index) >= 0}
          <span class="actions">
            <button
              class="handle"
              title={t("reorder")}
              aria-label={t("reorder")}
              onpointerdown={(event) => beginDrag(event, index)}
            >
              <Icon name="queue" size={scaled(13)} />
            </button>
            <button
              class="remove"
              title={t("remove")}
              aria-label={t("remove")}
              onclick={(event) => {
                event.stopPropagation();
                queueRemove(queueIndex(index));
              }}
            >
              <Icon name="close" size={scaled(11)} />
            </button>
          </span>
        {/if}
      </li>
    {/each}
  </ul>
</aside>

<style>
  .up-next {
    display: grid;
    gap: calc(10 * var(--u, 1px));
    width: calc(222 * var(--u, 1px));
    transform: perspective(calc(700 * var(--u, 1px))) rotateY(var(--list-turn, 17deg))
      rotateZ(var(--list-roll, -1.5deg));
    transform-origin: var(--list-origin, left) center;
    -webkit-mask-image: linear-gradient(to bottom, #000 62%, transparent 100%);
    mask-image: linear-gradient(to bottom, #000 62%, transparent 100%);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.5);
  }

  header {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u, 1px));
    padding-left: calc(4 * var(--u, 1px));
  }

  .mosaic {
    display: grid;
    grid-template-columns: repeat(2, calc(19 * var(--u, 1px)));
    width: calc(38 * var(--u, 1px));
    height: calc(38 * var(--u, 1px));
    overflow: hidden;
    border-radius: calc(7 * var(--u, 1px));
    background: rgba(255, 255, 255, 0.12);
  }

  .titles {
    display: grid;
  }

  .titles strong {
    display: flex;
    align-items: center;
    gap: calc(4 * var(--u, 1px));
    font-size: calc(17 * var(--u, 1px));
    font-weight: 700;
    letter-spacing: -0.02em;
    white-space: nowrap;
  }

  .chevron {
    display: grid;
    transform: rotate(90deg);
    opacity: 0.7;
  }

  .titles span {
    font-size: calc(11.5 * var(--u, 1px));
    color: rgba(255, 255, 255, 0.62);
  }

  .hint {
    font-size: calc(12 * var(--u, 1px));
    line-height: 1.4;
    color: var(--nx-lavender);
  }

  @keyframes deal-in {
    from {
      opacity: 0;
      transform: perspective(calc(600 * var(--u, 1px))) rotateX(-55deg)
        translate3d(calc(-18 * var(--u, 1px)), calc(-14 * var(--u, 1px)), 0);
      filter: blur(6px);
    }
  }

  li {
    position: relative;
    animation: deal-in 620ms cubic-bezier(0.22, 1.2, 0.36, 1) both;
    animation-delay: calc(var(--k) * 45ms);
    transform-origin: left top;
    transition: opacity 180ms var(--ease-out);
  }

  li.dragging {
    opacity: 0.45;
  }

  li.drop > button {
    box-shadow: inset 0 0 0 calc(1.5 * var(--u, 1px)) var(--np-accent);
  }

  .actions {
    position: absolute;
    top: 50%;
    right: calc(6 * var(--u, 1px));
    display: flex;
    gap: calc(3 * var(--u, 1px));
    transform: translateY(-50%);
    opacity: 0;
    transition: opacity 160ms var(--ease-out);
  }

  li:hover .actions,
  li:focus-within .actions {
    opacity: 1;
  }

  .actions button {
    display: grid;
    place-items: center;
    width: calc(20 * var(--u, 1px));
    height: calc(20 * var(--u, 1px));
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.78);
    font: inherit;
    cursor: pointer;
    transition:
      background 160ms var(--ease-out),
      color 160ms var(--ease-out);
  }

  .actions button:hover {
    background: rgba(255, 255, 255, 0.26);
    color: #fff;
  }

  .actions .handle {
    cursor: grab;
    touch-action: none;
  }

  .actions .handle:active {
    cursor: grabbing;
  }

  ul {
    display: grid;
    gap: calc(4 * var(--u, 1px));
    max-height: var(--list-height, calc(560 * var(--u, 1px)));
    margin: 0;
    padding: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: none;
    list-style: none;
  }

  li > button {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u, 1px));
    width: 100%;
    height: calc(48 * var(--u, 1px));
    padding: 0 calc(10 * var(--u, 1px)) 0 calc(4 * var(--u, 1px));
    border: 0;
    border-radius: calc(12 * var(--u, 1px));
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background 240ms var(--ease-out),
      transform 420ms cubic-bezier(0.34, 1.5, 0.5, 1),
      height 420ms cubic-bezier(0.34, 1.3, 0.5, 1),
      padding 420ms cubic-bezier(0.34, 1.3, 0.5, 1);
  }

  li > button :global(.cover),
  li > button > :global(:first-child) {
    transition:
      transform 420ms cubic-bezier(0.34, 1.6, 0.5, 1),
      box-shadow 300ms var(--ease-out);
  }

  li > button:hover {
    background: rgba(255, 255, 255, 0.08);
    transform: translateX(calc(8 * var(--u, 1px)));
  }

  li > button:hover > :global(:first-child) {
    transform: scale(1.12) rotate(-3deg);
    box-shadow: 0 calc(6 * var(--u, 1px)) calc(16 * var(--u, 1px)) rgba(0, 0, 0, 0.45);
  }

  li:has(+ li > button:hover) > button:not(.active),
  li:has(button:hover) + li > button:not(.active) {
    transform: translateX(calc(3 * var(--u, 1px)));
  }

  li > button:active {
    transform: translateX(calc(6 * var(--u, 1px))) scale(0.97);
  }

  li > button.active {
    height: calc(56 * var(--u, 1px));
    margin: calc(2 * var(--u, 1px)) 0;
    padding-left: calc(10 * var(--u, 1px));
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.2), rgba(255, 255, 255, 0.12));
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.55),
      inset 0 0 0 1px rgba(255, 255, 255, 0.14),
      inset 0 calc(-2 * var(--u, 1px)) calc(2 * var(--u, 1px))
        color-mix(in srgb, var(--np-accent) 70%, transparent);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  b,
  i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  b {
    font-size: calc(14 * var(--u, 1px));
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  i {
    font-size: calc(11.5 * var(--u, 1px));
    font-style: normal;
    color: rgba(255, 255, 255, 0.58);
  }

  .active b {
    color: var(--np-accent);
  }

  .bars {
    display: flex;
    align-items: flex-end;
    gap: calc(2 * var(--u, 1px));
    height: calc(12 * var(--u, 1px));
    color: var(--np-accent);
  }

  .bars s {
    width: calc(2.5 * var(--u, 1px));
    height: 100%;
    border-radius: 1px;
    background: currentColor;
    transform: scaleY(0.4);
    transform-origin: bottom;
  }

  .bars.playing s {
    animation: bounce 0.9s ease-in-out infinite alternate;
  }

  .bars.playing s:nth-child(2) {
    animation-delay: -0.3s;
  }

  .bars.playing s:nth-child(3) {
    animation-delay: -0.6s;
  }

  @keyframes bounce {
    from {
      transform: scaleY(0.25);
    }

    to {
      transform: scaleY(1);
    }
  }
</style>
