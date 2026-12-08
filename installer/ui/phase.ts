export function litPath(fraction: number, radius: number): string {
  const lit = Math.max(0, Math.min(1, fraction));
  if (lit <= 0) return "";
  if (lit >= 1) {
    return `M0 ${-radius}A${radius} ${radius} 0 1 1 0 ${radius}A${radius} ${radius} 0 1 1 0 ${-radius}Z`;
  }
  const bulge = Math.abs(1 - 2 * lit) * radius;
  const sweep = lit < 0.5 ? 0 : 1;
  return `M0 ${-radius}A${radius} ${radius} 0 0 1 0 ${radius}A${bulge.toFixed(3)} ${radius} 0 0 ${sweep} 0 ${-radius}Z`;
}

export function roman(index: number): string {
  return ["I", "II", "III", "IV", "V", "VI"][index] ?? String(index + 1);
}
