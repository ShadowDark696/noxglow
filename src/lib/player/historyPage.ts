import type { HistoryEntry } from "@shared/contract";

export const HISTORY_PAGE_SIZE = 40;

function historyKey(entry: HistoryEntry): string {
  return `${entry.track.source}:${entry.track.id}:${entry.playedAt}`;
}

export function normalizeHistoryFilter(value: string): string | undefined {
  const trimmed = value.trim();
  return trimmed ? trimmed : undefined;
}

export function mergeHistoryEntries(current: HistoryEntry[], incoming: HistoryEntry[]): HistoryEntry[] {
  const seen = new Set(current.map(historyKey));
  const merged = [...current];
  for (const entry of incoming) {
    const key = historyKey(entry);
    if (seen.has(key)) continue;
    seen.add(key);
    merged.push(entry);
  }
  return merged;
}
