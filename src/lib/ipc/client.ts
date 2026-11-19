import type { CommandMap, EventMap } from "@shared/contract";
import { invoke as tauriInvoke, isTauri } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { mockInvoke, mockListen } from "./mock";

export type Unlisten = () => void;

type CommandArgs<K extends keyof CommandMap> = CommandMap[K]["args"] extends void
  ? []
  : [args: CommandMap[K]["args"]];

const useMock = import.meta.env.VITE_MOCK === "1" || !isTauri();

export function windowLabel(): string {
  if (useMock) return new URLSearchParams(location.search).get("window") ?? "desktop";
  return getCurrentWindow().label;
}

export async function listen<K extends keyof EventMap>(
  event: K,
  handler: (payload: EventMap[K]) => void,
): Promise<Unlisten> {
  if (useMock) return mockListen(event, handler);
  return tauriListen<EventMap[K]>(event, (message) => handler(message.payload));
}

export async function invoke<K extends keyof CommandMap>(
  command: K,
  ...args: CommandArgs<K>
): Promise<CommandMap[K]["result"]> {
  if (useMock) return mockInvoke(command, args[0]);
  return tauriInvoke<CommandMap[K]["result"]>(command, args[0] as Record<string, unknown> | undefined);
}

export const playPause = () => invoke("play_pause");
export const next = () => invoke("next");
export const previous = () => invoke("previous");
export const seek = (positionMs: number) => invoke("seek", { positionMs });
export const setVolume = (volume: number) => invoke("set_volume", { volume });
export const setShuffle = (value: boolean) => invoke("set_shuffle", { value });
export const setRepeat = (value: CommandMap["set_repeat"]["args"]["value"]) =>
  invoke("set_repeat", { value });
export const search = (query: string, source: CommandMap["search"]["args"]["source"]) =>
  invoke("search", { query, source });
export const getSettings = () => invoke("get_settings");
export const setSettings = (patch: CommandMap["set_settings"]["args"]["patch"]) =>
  invoke("set_settings", { patch });
export const getMonitors = () => invoke("monitors");
