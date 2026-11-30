import { mount, type Component } from "svelte";
import { windowLabel } from "@/lib/ipc/client";
import "@fontsource/inter/400.css";
import "@fontsource/inter/600.css";
import "@fontsource/inter/800.css";
import "@fontsource/oswald/200.css";
import "@fontsource/oswald/400.css";
import "@fontsource/bebas-neue/400.css";
import "@/styles/tokens.css";
import "@/styles/motion.css";
import "@/lib/lyrics/lookFonts";

type RouteLoader = () => Promise<{ default: Component }>;

const routes: Record<string, RouteLoader> = {
  edge: () => import("@/routes/Edge.svelte"),
  desktop: () => import("@/routes/Desktop.svelte"),
  wallpaper: () => import("@/routes/Wallpaper.svelte"),
  curtain: () => import("@/routes/Curtain.svelte"),
  settings: () => import("@/routes/Settings.svelte"),
  tray: () => import("@/routes/Tray.svelte"),
  tv: () => import("@/routes/Tv.svelte"),
};

function routeKey(label: string): string {
  return label.startsWith("edge") ? "edge" : label;
}

async function start(): Promise<void> {
  const load = routes[routeKey(windowLabel())] ?? routes.desktop;
  const target = document.getElementById("app");
  if (!load || !target) return;
  const route = await load();
  mount(route.default, { target });
}

start();
