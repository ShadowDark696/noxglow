<script lang="ts">
  import { playTrack } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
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
        <span style:--shift="{index * 10}px">
          <Cover url={track.artworkUrl} title={track.title} size={34} radius={7} />
        </span>
      {/each}
    </div>
    <div class="titles">
      <strong>{t("continuePlaying")} <Icon name="chevron" size={12} /></strong>
      <span>Up next on {subtitle}</span>
    </div>
  </header>
  <ul>
    {#each entries as track, index (track.id)}
      <li style:--depth={index}>
        <button class:active={index === 0} onclick={() => playTrack(track)}>
          <Cover url={track.artworkUrl} title={track.title} size={44} radius={9} />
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
    gap: var(--space-4);
    width: 290px;
    transform: perspective(900px) rotateY(24deg) rotateZ(-3deg);
    transform-origin: right center;
    -webkit-mask-image: linear-gradient(to bottom, #000 62%, transparent 100%);
    mask-image: linear-gradient(to bottom, #000 62%, transparent 100%);
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.6);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .stack {
    position: relative;
    width: 44px;
    height: 44px;
  }

  .stack span {
    position: absolute;
    top: calc(var(--shift) * 0.5);
    left: var(--shift);
  }

  .titles {
    display: grid;
  }

  .titles strong {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 19px;
    font-weight: 800;
    letter-spacing: -0.01em;
  }

  .titles span {
    font-size: 13px;
    opacity: 0.7;
  }

  ul {
    display: grid;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: 6px 10px;
    border: 1px solid transparent;
    border-radius: 16px;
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
    border-color: rgba(255, 255, 255, 0.22);
    background: linear-gradient(135deg, rgba(180, 120, 90, 0.38), rgba(255, 255, 255, 0.1));
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.45),
      0 10px 24px -10px rgba(0, 0, 0, 0.6);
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
    font-size: 17px;
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  i {
    font-size: 14px;
    font-style: normal;
    opacity: 0.62;
  }

  .active b {
    color: var(--np-accent);
  }
</style>
