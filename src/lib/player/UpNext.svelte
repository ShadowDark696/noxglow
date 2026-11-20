<script lang="ts">
  import { playTrack } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  const entries = $derived(nowPlaying.track ? [nowPlaying.track, ...library.upNext] : library.upNext);
  const subtitle = $derived(settingsState.current?.source ?? "auto");
  const covers = $derived(entries.slice(0, 2));
</script>

<aside class="up-next">
  <header>
    <div class="stack">
      {#each covers as track, index (track.id)}
        <span style:--shift={index * 7}>
          <Cover url={track.artworkUrl} title={track.title} size={scaled(30)} radius={scaled(6)} />
        </span>
      {/each}
    </div>
    <div class="titles">
      <strong>{t("continuePlaying")} <Icon name="chevron" size={scaled(10)} /></strong>
      <span>Up next on {subtitle}</span>
    </div>
  </header>
  {#if entries.length === 0}
    <p class="hint">{t("emptyHint")}</p>
  {/if}
  <ul>
    {#each entries as track, index (track.id)}
      <li>
        <button class:active={index === 0} onclick={() => playTrack(track)}>
          <Cover url={track.artworkUrl} title={track.title} size={scaled(34)} radius={scaled(7)} />
          <span class="text">
            <b>{track.title}</b>
            <i>{track.artist}</i>
          </span>
        </button>
      </li>
    {/each}
  </ul>
</aside>

<style>
  .up-next {
    display: grid;
    gap: calc(12 * var(--u, 1px));
    width: calc(215 * var(--u, 1px));
    transform: perspective(calc(800 * var(--u, 1px))) rotateY(18deg) rotateZ(-2.5deg);
    transform-origin: right center;
    -webkit-mask-image: linear-gradient(to bottom, #000 58%, transparent 100%);
    mask-image: linear-gradient(to bottom, #000 58%, transparent 100%);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.55);
  }

  .hint {
    font-size: calc(12 * var(--u, 1px));
    line-height: 1.4;
    color: var(--nx-lavender);
  }

  header {
    display: flex;
    align-items: center;
    gap: calc(9 * var(--u, 1px));
  }

  .stack {
    position: relative;
    width: calc(38 * var(--u, 1px));
    height: calc(38 * var(--u, 1px));
  }

  .stack span {
    position: absolute;
    top: calc(var(--shift) * 0.6 * var(--u, 1px));
    left: calc(var(--shift) * var(--u, 1px));
  }

  .titles {
    display: grid;
  }

  .titles strong {
    display: flex;
    align-items: center;
    gap: calc(3 * var(--u, 1px));
    font-size: calc(15 * var(--u, 1px));
    font-weight: 700;
    letter-spacing: -0.015em;
  }

  .titles span {
    font-size: calc(10.5 * var(--u, 1px));
    opacity: 0.7;
  }

  ul {
    max-height: calc(560 * var(--u, 1px));
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: none;
    display: grid;
    gap: calc(2 * var(--u, 1px));
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: calc(9 * var(--u, 1px));
    width: 100%;
    padding: calc(5 * var(--u, 1px)) calc(8 * var(--u, 1px));
    border: 1px solid transparent;
    border-radius: calc(12 * var(--u, 1px));
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  button.active {
    border-color: rgba(255, 255, 255, 0.3);
    background: rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.4);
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
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  i {
    font-size: calc(11 * var(--u, 1px));
    font-style: normal;
    opacity: 0.6;
  }

  .active b {
    color: var(--nx-lavender);
  }
</style>
