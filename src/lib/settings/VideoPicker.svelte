<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { addWallpaperVideo, removeWallpaperVideo, wallpaperVideos } from "@/lib/ipc/client";

  interface Props {
    value: string | null;
    onchange: (value: string | null) => void;
  }

  let { value, onchange }: Props = $props();

  let videos = $state<string[]>([]);
  let isAdding = $state(false);

  onMount(async () => {
    videos = await wallpaperVideos().catch(() => []);
  });

  function preview(path: string): string {
    try {
      return convertFileSrc(path);
    } catch {
      return "";
    }
  }

  function name(path: string): string {
    return path.split(/[\/]/).pop() ?? path;
  }

  async function add() {
    isAdding = true;
    const added = await addWallpaperVideo().catch(() => null);
    isAdding = false;
    if (!added) return;
    videos = [added, ...videos.filter((path) => path !== added)];
    onchange(added);
  }

  async function remove(path: string) {
    await removeWallpaperVideo(path);
    videos = videos.filter((item) => item !== path);
    if (value === path) onchange(null);
  }
</script>

<div class="picker">
  <button type="button" class="tile none" class:on={!value} onclick={() => onchange(null)}>
    <span>{t("songVideo")}</span>
  </button>
  {#each videos as path (path)}
    <div class="tile" class:on={value === path}>
      <button type="button" class="pick" onclick={() => onchange(path)} title={name(path)}>
        <video src={preview(path)} muted loop autoplay playsinline preload="metadata"></video>
        <span class="label">{name(path)}</span>
      </button>
      <button type="button" class="remove" aria-label={t("remove")} onclick={() => remove(path)}>×</button>
    </div>
  {/each}
  <button type="button" class="tile add" disabled={isAdding} onclick={add}>
    <span class="plus">+</span>
    <span>{isAdding ? "Pick a file in the window that opened" : t("addVideo")}</span>
    <small>MP4, WebM, MOV</small>
  </button>
</div>

<style>
  .picker {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 8px;
  }

  .tile {
    position: relative;
    display: grid;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    border: 2px solid transparent;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    font: inherit;
    font-size: 12px;
    place-items: center;
    cursor: pointer;
  }

  .tile.on {
    border-color: #fff;
  }

  .pick {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }

  video {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .label {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    padding: 3px 6px;
    overflow: hidden;
    background: linear-gradient(transparent, rgba(0, 0, 0, 0.7));
    font-size: 11px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .remove {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 20px;
    height: 20px;
    border: 0;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.6);
    color: #fff;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
  }

  .add {
    align-content: center;
    gap: 2px;
    padding: 6px;
    border-style: dashed;
    border-color: rgba(255, 255, 255, 0.3);
    text-align: center;
    transition:
      background 220ms var(--ease-out),
      border-color 220ms var(--ease-out);
  }

  .add:hover {
    border-color: oklch(from var(--np-accent) 0.8 max(c, 0.14) h);
    background: rgba(255, 255, 255, 0.12);
  }

  .plus {
    font-size: 22px;
    font-weight: 300;
    line-height: 1;
  }

  .add small {
    font-size: 10px;
    color: rgba(255, 255, 255, 0.55);
  }
</style>
