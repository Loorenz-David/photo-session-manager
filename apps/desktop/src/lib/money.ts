/** USD from integer micro-dollars; real costs smaller than a cent remain visible. */
export function money(microUsd: number): string {
  if (microUsd > 0 && microUsd < 10_000) return '< $0.01';
  return `$${(microUsd / 1_000_000).toFixed(2)}`;
}
