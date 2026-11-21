import type { PlayerDesign } from "@shared/contract";
import type { Component } from "svelte";

type DesignLoader = () => Promise<{ default: Component }>;

export const designLoaders: Record<PlayerDesign, DesignLoader> = {
  albums: () => import("./Albums.svelte"),
  "albums-dark": () => import("./AlbumsDark.svelte"),
  arc: () => import("./Arc.svelte"),
  pearl: () => import("./Pearl.svelte"),
  dial: () => import("./Dial.svelte"),
  studio: () => import("./Studio.svelte"),
  spotlight: () => import("./Spotlight.svelte"),
  vision: () => import("./Vision.svelte"),
  tile: () => import("./Tile.svelte"),
  showcase: () => import("./Showcase.svelte"),
  pocket: () => import("./Pocket.svelte"),
  stage: () => import("./Stage.svelte"),
};

export const floatingDesigns: PlayerDesign[] = ["tile", "pocket"];
