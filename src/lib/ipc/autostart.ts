import { invoke, isTauri } from "@tauri-apps/api/core";

let previewValue = false;

export async function readAutostart(): Promise<boolean> {
  return isTauri() ? invoke<boolean>("plugin:autostart|is_enabled") : previewValue;
}

export async function writeAutostart(on: boolean): Promise<boolean> {
  if (!isTauri()) {
    previewValue = on;
    return on;
  }
  await invoke(on ? "plugin:autostart|enable" : "plugin:autostart|disable");
  return readAutostart();
}
