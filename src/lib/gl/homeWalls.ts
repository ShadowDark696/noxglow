import chrome from "@/assets/walls/chrome.webp";
import chromeSmall from "@/assets/walls/chrome-small.webp";
import copper from "@/assets/walls/copper.webp";
import copperSmall from "@/assets/walls/copper-small.webp";
import ember from "@/assets/walls/ember.webp";
import emberSmall from "@/assets/walls/ember-small.webp";
import jade from "@/assets/walls/jade.webp";
import jadeSmall from "@/assets/walls/jade-small.webp";
import ocean from "@/assets/walls/ocean.webp";
import oceanSmall from "@/assets/walls/ocean-small.webp";
import pearl from "@/assets/walls/pearl.webp";
import pearlSmall from "@/assets/walls/pearl-small.webp";

export const SYSTEM_WALL = "system";

export const homeWalls = [
  { id: "ember", label: "Ember", url: ember, preview: emberSmall },
  { id: "ocean", label: "Ocean", url: ocean, preview: oceanSmall },
  { id: "jade", label: "Jade", url: jade, preview: jadeSmall },
  { id: "chrome", label: "Chrome", url: chrome, preview: chromeSmall },
  { id: "copper", label: "Copper", url: copper, preview: copperSmall },
  { id: "pearl", label: "Pearl", url: pearl, preview: pearlSmall },
];

export function homeWallUrl(id: string | undefined): string | null {
  if (id === SYSTEM_WALL) return null;
  return homeWalls.find((wall) => wall.id === id)?.url ?? ember;
}
