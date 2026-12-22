export type Unit = "percent" | "px" | "times" | "seconds" | "count";

export function showValue(value: number, unit: Unit, offLabel: string): string {
  if (unit === "percent") return `${Math.round(value * 100)}%`;
  if (unit === "px") return `${Number(value.toFixed(1))} px`;
  if (unit === "times") return `${value.toFixed(1)}×`;
  if (unit === "seconds") return value === 0 ? offLabel : `${Number((value / 1000).toFixed(1))} s`;
  return String(Math.round(value));
}
