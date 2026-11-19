import type { Settings } from "@shared/contract";
import { getSettings, listen } from "@/lib/ipc/client";

export const settingsState = $state<{ current: Settings | null }>({ current: null });

export async function startSettings() {
  settingsState.current = await getSettings();
  return listen("settings", (payload) => {
    settingsState.current = payload;
  });
}
