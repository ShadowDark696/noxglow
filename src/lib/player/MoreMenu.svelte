<script lang="ts">
  import { setShuffle, wallpaperOtherClip } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { recording, toggleRecording } from "@/lib/lyrics/recorder.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { showsOwnWallpaper } from "@/lib/stores/ownWallpaper";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { togglePanel } from "@/lib/stores/ui.svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  const wallpaper = $derived(settingsState.current?.wallpaper);
  const clipWall = $derived(
    Boolean(showsOwnWallpaper() && wallpaper?.useMusicVideo && !wallpaper.customVideo),
  );
  let clipState = $state<"idle" | "busy" | "none">("idle");

  async function otherClip(): Promise<void> {
    if (clipState === "busy") return;
    clipState = "busy";
    const found = await wallpaperOtherClip().catch(() => false);
    clipState = found ? "idle" : "none";
  }
</script>

<div class="menu" use:glass={{ radius: scaled(20), variant: "menu" }} role="menu">
  <button
    class="nx-item nx-hover"
    style:--k={0}
    role="menuitemcheckbox"
    aria-checked={nowPlaying.shuffle}
    onclick={() => setShuffle(!nowPlaying.shuffle)}
  >
    <Icon name="shuffle" size={scaled(16)} />
    <span>{t("shuffle")}</span>
    {#if nowPlaying.shuffle}<span class="nx-check"><Icon name="check" size={scaled(13)} /></span>{/if}
  </button>
  <button class="nx-item nx-hover" style:--k={1} role="menuitem" onclick={() => togglePanel("queue")}>
    <Icon name="queue" size={scaled(16)} />
    <span>{t("queue")}</span>
  </button>
  <button class="nx-item nx-hover" style:--k={2} role="menuitem" onclick={() => togglePanel("playlists")}>
    <Icon name="plus" size={scaled(16)} />
    <span>{t("playlists")}</span>
  </button>
  <button class="nx-item nx-hover" style:--k={3} role="menuitem" onclick={() => togglePanel("history")}>
    <Icon name="refresh" size={scaled(16)} />
    <span>{t("history")}</span>
  </button>
  <button class="nx-item nx-hover" style:--k={3} role="menuitem" onclick={() => togglePanel("lyric-search")}>
    <Icon name="lyrics" size={scaled(16)} />
    <span>{t("lyricSearch")}</span>
  </button>
  {#if clipWall && nowPlaying.track}
    <button
      class="nx-item nx-hover"
      style:--k={4}
      role="menuitem"
      disabled={clipState === "busy"}
      onclick={otherClip}
    >
      <Icon name="refresh" size={scaled(16)} />
      <span>
        {clipState === "busy"
          ? t("otherClipBusy")
          : clipState === "none"
            ? t("otherClipNone")
            : t("otherClip")}
      </span>
    </button>
  {/if}
  <button class="nx-item nx-hover" style:--k={4} role="menuitem" onclick={() => void toggleRecording()}>
    <Icon name="lyrics" size={scaled(16)} />
    <span>{recording.isActive ? t("recordStop") : t("recordLyrics")}</span>
    {#if recording.isActive}<span class="nx-check"><Icon name="check" size={scaled(13)} /></span>{/if}
  </button>
  <button class="nx-item nx-hover" style:--k={4} role="menuitem" onclick={() => togglePanel("settings")}>
    <Icon name="settings" size={scaled(16)} />
    <span>{t("settings")}</span>
  </button>
</div>

<style>
  .menu {
    display: grid;
    gap: calc(2 * var(--u, 1px));
    width: calc(200 * var(--u, 1px));
    padding: calc(6 * var(--u, 1px));
  }

  button {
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
  }

  button :global(svg) {
    transition: transform 380ms var(--spring);
  }

  button:hover > :global(svg) {
    transform: scale(1.15) rotate(-8deg);
  }

  span:not(.nx-check) {
    flex: 1;
  }
</style>
