import { mount, type Component } from "svelte";
import { windowLabel } from "@/lib/ipc/client";
import "@/styles/tokens.css";

type RouteLoader = () => Promise<{ default: Component }>;

const routes: Record<string, RouteLoader> = {
  edge: () => import("@/routes/Edge.svelte"),
  desktop: () => import("@/routes/Desktop.svelte"),
  wallpaper: () => import("@/routes/Wallpaper.svelte"),
  settings: () => import("@/routes/Settings.svelte"),
  tray: () => import("@/routes/Tray.svelte"),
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
