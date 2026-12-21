import type { Point, Quad } from '@/features/compose/perspective';
import type { ChartResult } from '@/services/looks';

/** The ColorChecker Classic's 24 patches in chart order (patch 1 "dark skin" first; MC-ND16 §A.1). */
export const PATCH_NAMES = [
  'Dark skin', 'Light skin', 'Blue sky', 'Foliage', 'Blue flower', 'Bluish green',
  'Orange', 'Purplish blue', 'Moderate red', 'Purple', 'Yellow green', 'Orange yellow',
  'Blue', 'Green', 'Red', 'Yellow', 'Magenta', 'Cyan',
  'White 9.5', 'Neutral 8', 'Neutral 6.5', 'Neutral 5', 'Neutral 3.5', 'Black 2',
] as const;

/** §A.2: the sampling window inside each cell, its central 40 % × 40 % (from 30 % to 70 % of the cell). */
const WINDOW: readonly [number, number] = [0.3, 0.7];

/** The bilinear point of the chart at `(u, v)` (corners: patch 1, 6, 24, 19's outer corners, as placed). */
function bilinear([a, b, c, d]: Quad, u: number, v: number): Point {
  const at = (i: 0 | 1) => (1 - u) * (1 - v) * a[i] + u * (1 - v) * b[i] + u * v * c[i] + (1 - u) * v * d[i];
  return [at(0), at(1)];
}

/**
 * MC-ND16 §A.1–§A.2 (NE19 task 2): the 24 sampling squares the chart's corners give, patch 1 first: the 4 × 6 grid by
 * bilinear interpolation of the corners, each square the central 40 % of its cell (its four corners in the order
 * top-left, top-right, bottom-right, bottom-left of the cell). In the corners' own units.
 */
export function patchSquares(corners: Quad): Quad[] {
  return Array.from({ length: 24 }, (_, n) => {
    const [row, column] = [Math.floor(n / 6), n % 6];
    const at = (lu: number, lv: number) => bilinear(corners, (column + lu) / 6, (row + lv) / 4);
    return [at(WINDOW[0], WINDOW[0]), at(WINDOW[1], WINDOW[0]), at(WINDOW[1], WINDOW[1]), at(WINDOW[0], WINDOW[1])];
  });
}

/** A linear-light sRGB value as an 8-bit sRGB-encoded channel (clamped to 0…1 first). */
function encode(linear: number | null): number {
  const v = Math.min(1, Math.max(0, linear ?? 0));
  const encoded = v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055;
  return Math.round(encoded * 255);
}

/** NE19 delegated choice: a swatch is the result's linear sRGB colour, encoded to sRGB and clamped to the screen's range. */
export function swatchColour(rgb: readonly (number | null)[]): string {
  return `rgb(${encode(rgb[0])}, ${encode(rgb[1])}, ${encode(rgb[2])})`;
}

/** ΔE to one decimal ("—" when the measurement has none). */
export function deltaE(value: number | null | undefined): string {
  return value === null || value === undefined ? '—' : value.toFixed(1);
}

const SWATCH = { width: 22, height: 22, borderRadius: 4, boxShadow: 'inset 0 0 0 1px var(--sk-hair-08)' } as const;

/**
 * NE19 task 2, step 3 (MC-ND16 §A.5): the 24 patches in chart order, each as reference | measured (after calibration)
 * with its ΔE2000 to one decimal.
 */
export function ChartPatches({ result }: { result: ChartResult }) {
  return <ol aria-label="Patches" style={{ display: 'grid', gridTemplateColumns: 'repeat(6, minmax(0, 1fr))', gap: 6, margin: 0, padding: 0, listStyle: 'none' }}>
    {PATCH_NAMES.map((name, n) => {
      const reference = result.reference[n];
      const measured = result.measured[n];
      return <li key={name} aria-label={`Patch ${n + 1} ${name}`} className="chart-patch" style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 2 }}>
        <span style={{ display: 'flex' }}>
          <span className="chart-swatch-reference" title={`${name}, reference`} style={{ ...SWATCH, borderRadius: '4px 0 0 4px', background: reference ? swatchColour(reference) : undefined }} />
          <span className="chart-swatch-measured" title={`${name}, measured`} style={{ ...SWATCH, borderRadius: '0 4px 4px 0', background: measured ? swatchColour(measured) : undefined }} />
        </span>
        <span className="chart-patch-delta" style={{ fontSize: 11, fontVariantNumeric: 'tabular-nums' }}>{deltaE(result.per_patch[n])}</span>
      </li>;
    })}
  </ol>;
}
