<script lang="ts">
  import { setShuffle } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { togglePanel } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
</script>

<div class="menu" use:glass={{ radius: scaled(20), variant: "menu" }} role="menu">
  <button
    style:--k={0}
    role="menuitemcheckbox"
    aria-checked={nowPlaying.shuffle}
    onclick={() => setShuffle(!nowPlaying.shuffle)}
  >
    <Icon name="shuffle" size={scaled(16)} />
    <span>Shuffle</span>
    {#if nowPlaying.shuffle}<span class="check"><Icon name="check" size={scaled(13)} /></span>{/if}
  </button>
  <button style:--k={1} role="menuitem" onclick={() => togglePanel("queue")}>
    <Icon name="queue" size={scaled(16)} />
    <span>{t("queue")}</span>
  </button>
  <button style:--k={2} role="menuitem" onclick={() => togglePanel("playlists")}>
    <Icon name="plus" size={scaled(16)} />
    <span>{t("playlists")}</span>
  </button>
  <button style:--k={3} role="menuitem" onclick={() => togglePanel("settings")}>
    <Icon name="settings" size={scaled(16)} />
    <span>{t("settings")}</span>
  </button>
</div>

<style>
  @keyframes item-in {
    from {
      opacity: 0;
      transform: translate3d(0, 8px, 0) scale(0.96);
      filter: blur(4px);
    }
  }

  @keyframes check-in {
    from {
      transform: scale(0) rotate(-120deg);
    }
  }

  .menu {
    display: grid;
    gap: calc(2 * var(--u, 1px));
    width: calc(200 * var(--u, 1px));
    padding: calc(6 * var(--u, 1px));
  }

  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: calc(11 * var(--u, 1px));
    height: calc(38 * var(--u, 1px));
    padding: 0 calc(12 * var(--u, 1px));
    border: 0;
    border-radius: calc(13 * var(--u, 1px));
    background: transparent;
    color: var(--np-light);
    font: inherit;
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    isolation: isolate;
    animation: item-in 380ms var(--ease-out) both;
    animation-delay: calc(60ms + var(--k) * 38ms);
  }

  button::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.18), rgba(255, 255, 255, 0.08));
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.3);
    opacity: 0;
    transform: scale(0.82, 0.7);
    transition:
      opacity 200ms var(--ease-out),
      transform 380ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  button:hover::before {
    opacity: 1;
    transform: none;
  }

  button :global(svg) {
    transition: transform 380ms cubic-bezier(0.34, 1.7, 0.5, 1);
  }

  button:hover > :global(svg) {
    transform: scale(1.15) rotate(-8deg);
  }

  button:active {
    transform: scale(0.97);
  }

  span {
    flex: 1;
  }

  .check {
    flex: none;
    display: grid;
    place-items: center;
    width: calc(20 * var(--u, 1px));
    height: calc(20 * var(--u, 1px));
    border-radius: 50%;
    background: oklch(from var(--np-accent) 0.82 max(c, 0.14) h);
    color: #111116;
    animation: check-in 420ms cubic-bezier(0.34, 1.6, 0.5, 1) both;
  }
</style>
