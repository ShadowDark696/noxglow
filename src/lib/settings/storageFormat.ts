import type { StorageUsage } from "@shared/contract";

export function formatBytes(bytes: number): string {
  const safe = Number.isFinite(bytes) && bytes > 0 ? bytes : 0;
  if (safe >= 1_000_000_000) return `${(safe / 1_000_000_000).toFixed(1)} GB`;
  if (safe >= 1_000_000) return `${(safe / 1_000_000).toFixed(1)} MB`;
  if (safe >= 1000) return `${Math.round(safe / 1000)} KB`;
  return `${Math.round(safe)} B`;
}

export function totalBytes(usage: StorageUsage): number {
  return usage.database + usage.artwork + usage.lyrics + usage.logs + usage.clips;
}
