<script lang="ts">
  import { openWeb, playTrack, queueAdd, revealInFolder } from "@/lib/ipc/client";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { closeSongMenu, songMenu, trackLink, type SongMenuAction } from "@/lib/stores/songMenu.svelte";
  import { sourceName } from "./sources";

  const WIDTH = 210;

  let copied = $state(false);

  const link = $derived(songMenu.track ? trackLink(songMenu.track) : null);
  const actions = $derived.by((): SongMenuAction[] => {
    const track = songMenu.track;
    if (!track) return [];
    const list: SongMenuAction[] = [
      { label: t("play"), run: () => playTrack(track) },
      { label: t("playNext"), run: () => queueAdd(track, true) },
      { label: t("addToQueue"), run: () => queueAdd(track, false) },
    ];
    if (link) {
      list.push({
        label: t("openIn", { app: sourceName(track.source) ?? t("browser") }),
        run: () => openWeb(link),
      });
      list.push({
        label: copied ? t("linkCopied") : t("copyLink"),
        run: async () => {
          await navigator.clipboard.writeText(link).catch(() => {});
          copied = true;
          return "keep";
        },
      });
    }
    if (track.source === "local") {
      list.push({ label: t("showInFolder"), run: () => revealInFolder(track.id) });
    }
    return [...list, ...songMenu.extra];
  });

  const left = $derived(Math.min(songMenu.x, window.innerWidth - WIDTH - 8));
  const top = $derived(Math.min(songMenu.y, window.innerHeight - actions.length * 36 - 20));

  async function choose(action: SongMenuAction): Promise<void> {
    const result = await action.run();
    if (result === "keep") return;
    copied = false;
    closeSongMenu();
  }

  function dismiss(): void {
    copied = false;
    closeSongMenu();
  }
</script>

<svelte:window
  onkeydown={(event) => event.key === "Escape" && songMenu.track && dismiss()}
  onblur={() => songMenu.track && dismiss()}
/>

{#if songMenu.track}
  <div
    class="veil"
    role="presentation"
    onpointerdown={dismiss}
    oncontextmenu={(event) => (event.preventDefault(), dismiss())}
  ></div>
  <div
    class="menu"
    role="menu"
    style:left="{left}px"
    style:top="{top}px"
    style:width="{WIDTH}px"
    use:glass={{ radius: 16, variant: "menu" }}
  >
    <p class="title">{songMenu.track.title}</p>
    {#each actions as action (action.label)}
      <button type="button" role="menuitem" class:danger={action.danger} onclick={() => choose(action)}>
        {action.label}
      </button>
    {/each}
  </div>
{/if}

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 80;
  }

  .menu {
    position: fixed;
    z-index: 81;
    display: grid;
    padding: 6px;
    animation: menu-in 180ms var(--ease-out);
  }

  @keyframes menu-in {
    from {
      opacity: 0;
      transform: scale(0.96) translateY(-4px);
    }
  }

  .title {
    margin: 0;
    padding: 6px 10px 4px;
    overflow: hidden;
    font-size: 11px;
    font-weight: 700;
    color: rgba(255, 255, 255, 0.5);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  button {
    padding: 8px 10px;
    border-radius: 10px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    transition: background 160ms var(--ease-out);
  }

  button:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  button.danger:hover {
    background: rgba(255, 80, 90, 0.25);
  }
</style>
