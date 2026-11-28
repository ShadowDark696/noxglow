<script lang="ts">
  import type { Sticker, StickerSpot } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { cutSticker } from "@/lib/ipc/client";
  import Dropdown from "@/lib/ui/Dropdown.svelte";
  import {
    addNewSticker,
    clearAllStickers,
    loadStickers,
    removeStickerById,
    stickers,
  } from "@/lib/stores/stickers.svelte";

  let spot = $state<StickerSpot>("player");
  let isAdding = $state(false);

  const spots: { value: StickerSpot; key: "spotPlayer" | "spotClock" | "spotPlaylist" }[] = [
    { value: "player", key: "spotPlayer" },
    { value: "clock", key: "spotClock" },
    { value: "playlist", key: "spotPlaylist" },
  ];

  onMount(() => {
    if (!stickers.loaded) loadStickers();
  });

  async function add(): Promise<void> {
    isAdding = true;
    await addNewSticker(spot);
    isAdding = false;
  }

  let cutState = $state<"idle" | "busy" | "failed">("idle");
  let cutPath = $state("");

  async function cut(): Promise<void> {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Image", extensions: ["png", "jpg", "jpeg", "webp", "bmp"] }],
    }).catch(() => null);
    if (typeof picked !== "string") return;
    cutState = "busy";
    cutPath = "";
    await cutSticker(picked)
      .then((path) => {
        cutPath = path;
        cutState = "idle";
      })
      .catch(() => (cutState = "failed"));
  }

  function label(sticker: Sticker): string {
    return t(spots.find((entry) => entry.value === sticker.spot)?.key ?? "spotPlayer");
  }
</script>

<div class="block">
  <span class="caption">{t("stickers")}</span>
  <p class="hint">{t("stickersEmpty")}</p>
  {#if stickers.items.length > 0}
    <div class="grid">
      {#each stickers.items as sticker (sticker.id)}
        <div class="tile">
          <img src={stickers.urls[sticker.id] ?? ""} alt="" />
          <span class="spot">{label(sticker)}</span>
          <button
            type="button"
            class="remove"
            aria-label={t("remove")}
            onclick={() => removeStickerById(sticker.id)}
          >
            ×
          </button>
        </div>
      {/each}
    </div>
  {/if}
  <div class="controls">
    <Dropdown
      options={spots.map((entry) => ({ value: entry.value, label: t(entry.key) }))}
      value={spot}
      label={t("stickerSpot")}
      onchange={(next) => (spot = spots.find((entry) => entry.value === next)?.value ?? "player")}
    />
    <button type="button" class="action" disabled={isAdding} onclick={add}>
      {isAdding ? t("working") : t("addSticker")}
    </button>
    <button type="button" class="action" disabled={cutState === "busy"} onclick={cut}>
      {cutState === "busy" ? t("working") : t("cutSticker")}
    </button>
    {#if stickers.items.length > 0}
      <button type="button" class="action" onclick={() => clearAllStickers()}>{t("clearStickers")}</button>
    {/if}
  </div>
  {#if cutPath}
    <p class="hint">{t("cutStickerSaved", { path: cutPath })}</p>
  {:else if cutState === "failed"}
    <p class="hint">{t("cutStickerFailed")}</p>
  {/if}
  <p class="hint">{t("stickersHint")}</p>
</div>

<style>
  .block {
    display: grid;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .hint {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(74px, 1fr));
    gap: 8px;
    padding: 6px 0;
  }

  .tile {
    position: relative;
    display: grid;
    aspect-ratio: 1;
    place-items: center;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.07);
  }

  .tile img {
    max-width: 82%;
    max-height: 82%;
    object-fit: contain;
  }

  .spot {
    position: absolute;
    bottom: 4px;
    left: 6px;
    font-size: 9px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.55);
  }

  .remove {
    position: absolute;
    top: 3px;
    right: 3px;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.55);
    color: #fff;
    font-size: 12px;
    line-height: 1;
    cursor: pointer;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .action {
    padding: 8px 14px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition: background 220ms var(--ease-out);
  }

  .action:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .action:disabled {
    opacity: 0.55;
    cursor: default;
  }
</style>
