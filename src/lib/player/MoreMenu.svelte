<script lang="ts">
  import { openSettings, setShuffle } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { togglePanel } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
</script>

<div class="menu" use:glass={{ radius: scaled(18), variant: "menu" }} role="menu">
  <button
    role="menuitemcheckbox"
    aria-checked={nowPlaying.shuffle}
    onclick={() => setShuffle(!nowPlaying.shuffle)}
  >
    <Icon name="shuffle" size={scaled(16)} />
    <span>Shuffle</span>
    {#if nowPlaying.shuffle}<Icon name="check" size={scaled(14)} />{/if}
  </button>
  <button role="menuitem" onclick={() => togglePanel("queue")}>
    <Icon name="queue" size={scaled(16)} />
    <span>{t("queue")}</span>
  </button>
  <button role="menuitem" onclick={() => togglePanel("playlists")}>
    <Icon name="plus" size={scaled(16)} />
    <span>{t("playlists")}</span>
  </button>
  <button role="menuitem" onclick={() => openSettings()}>
    <Icon name="settings" size={scaled(16)} />
    <span>{t("settings")}</span>
  </button>
</div>

<style>
  .menu {
    display: grid;
    gap: calc(2 * var(--u, 1px));
    width: calc(190 * var(--u, 1px));
    padding: calc(6 * var(--u, 1px));
  }

  button {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u, 1px));
    height: calc(34 * var(--u, 1px));
    padding: 0 calc(10 * var(--u, 1px));
    border: 0;
    border-radius: calc(11 * var(--u, 1px));
    background: transparent;
    color: var(--np-light);
    font: inherit;
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  span {
    flex: 1;
  }
</style>
