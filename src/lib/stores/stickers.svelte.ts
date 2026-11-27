import type { Sticker, StickerSpot } from "@shared/contract";
import {
  addSticker,
  clearStickers,
  listStickers,
  removeSticker,
  stickerUrl,
  updateSticker,
} from "@/lib/ipc/client";

export const stickers = $state<{ items: Sticker[]; urls: Record<string, string>; loaded: boolean }>({
  items: [],
  urls: {},
  loaded: false,
});

async function resolveUrls(items: Sticker[]): Promise<void> {
  const pairs = await Promise.all(
    items.map(async (item) => {
      const url = await stickerUrl(item.id).catch(() => null);
      return [item.id, url] as const;
    }),
  );
  const urls: Record<string, string> = {};
  for (const [id, url] of pairs) {
    if (url) urls[id] = url;
  }
  stickers.urls = urls;
}

async function store(items: Sticker[]): Promise<void> {
  stickers.items = items;
  await resolveUrls(items);
}

export async function loadStickers(): Promise<void> {
  const items = await listStickers().catch(() => []);
  stickers.loaded = true;
  await store(items);
}

export async function addNewSticker(spot: StickerSpot): Promise<void> {
  const added = await addSticker(spot).catch(() => null);
  if (!added) return;
  await store([...stickers.items, added]);
}

export async function saveSticker(sticker: Sticker): Promise<void> {
  const items = await updateSticker(sticker).catch(() => null);
  if (items) await store(items);
}

export async function removeStickerById(id: string): Promise<void> {
  const items = await removeSticker(id).catch(() => null);
  if (items) await store(items);
}

export async function clearAllStickers(): Promise<void> {
  const items = await clearStickers().catch(() => null);
  if (items) await store(items);
}
