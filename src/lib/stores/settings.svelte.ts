import type { Settings } from "@shared/contract";
import { getSettings, listen, setSettings } from "@/lib/ipc/client";

type Patch = Parameters<typeof setSettings>[0];
type Bag = Record<string, unknown>;

const FLUSH_MS = 70;

export const settingsState = $state<{ current: Settings | null }>({ current: null });

let pending: Bag = {};
let timer: ReturnType<typeof setTimeout> | null = null;

function isBag(value: unknown): value is Bag {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function sameList(left: unknown[], right: unknown[]): boolean {
  return left.length === right.length && left.every((item, index) => item === right[index]);
}

function mergeInto(target: object, source: object): void {
  for (const key of Object.keys(target)) {
    if (!(key in source)) Reflect.deleteProperty(target, key);
  }
  for (const [key, value] of Object.entries(source)) {
    const current: unknown = Reflect.get(target, key);
    if (isBag(value) && isBag(current)) {
      mergeInto(current, value);
    } else if (Array.isArray(value) && Array.isArray(current) && sameList(current, value)) {
      continue;
    } else if (current !== value) {
      Reflect.set(target, key, value);
    }
  }
}

function apply(next: Settings): void {
  if (!settingsState.current) {
    settingsState.current = next;
    return;
  }
  mergeInto(settingsState.current, next);
}

function flush(): void {
  timer = null;
  const patch = pending;
  pending = {};
  if (Object.keys(patch).length > 0) void setSettings(patch as Patch);
}

export function patchSettings(group: keyof Settings, values: Bag): void {
  const current: unknown = settingsState.current?.[group];
  if (!isBag(current)) return;
  mergeInto(current, { ...current, ...values });
  pending[group] = { ...(isBag(pending[group]) ? pending[group] : {}), ...$state.snapshot(current) };
  timer ??= setTimeout(flush, FLUSH_MS);
}

export async function startSettings() {
  apply(await getSettings());
  return listen("settings", (payload) => {
    if (timer === null) apply(payload);
  });
}
