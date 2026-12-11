import type { Outline } from '@/services/viewSetup';

export type Point = { x: number; y: number };

/** The owner's reach when a line's end snaps: 9 display px (SN.3); divide by the display scale for outline px. */
export const SNAP_DISPLAY_PX = 9;

function opaque(outline: Outline, column: number, row: number): boolean {
  return (outline.rows[row] ?? []).some(([start, end]) => start <= column && column <= end);
}

/** SN.2: the x values a point on this row can snap to: every opaque run's start and end. */
function xCandidates(outline: Outline, y: number): number[] {
  return (outline.rows[Math.round(y)] ?? []).flatMap(([start, end]) => [start, end]);
}

/** SN.2: the y values a point in this column can snap to: the column's first opaque row, every opaque row with an
 *  empty one under it (the underside of a part above an opening; the last of them is the bottom edge) and the
 *  outline's bottom row (the floor line). */
function yCandidates(outline: Outline, x: number): number[] {
  const column = Math.round(x);
  const found: number[] = [];
  let first = true;
  for (let row = 0; row < outline.height; row += 1) {
    if (!opaque(outline, column, row)) continue;
    if (first) { found.push(row); first = false; }
    if (!opaque(outline, column, row + 1)) found.push(row);
  }
  found.push(outline.height - 1);
  return found;
}

/** The candidate nearest to `value` within `radius` (a tie goes to the smaller), else `value` itself. */
function nearest(value: number, candidates: readonly number[], radius: number): number {
  let best = value;
  let reach = Infinity;
  for (const candidate of candidates) {
    const distance = Math.abs(candidate - value);
    if (distance > radius) continue;
    if (distance < reach || (distance === reach && candidate < best)) { best = candidate; reach = distance; }
  }
  return best;
}

/**
 * SN (MC-VA4; master_plan_settings.md §5 SN.2–SN.3): a line's end, in outline px, snapped to the example drawing's
 * outline and normalised (x ÷ width, y ÷ height). x snaps to the nearest edge of the piece on the point's row, y to the
 * nearest edge in the point's column, each on its own, within `radius` outline px; `alt` (⌥ held) snaps nothing. The
 * same rules as research's `setup::snap_end` (VA4a); both are asserted by `crates/illustrate/fixtures/snap_cases.json`.
 */
export function snapEnd(point: Point, outline: Outline, radius: number, alt: boolean): Point {
  const x = alt ? point.x : nearest(point.x, xCandidates(outline, point.y), radius);
  const y = alt ? point.y : nearest(point.y, yCandidates(outline, point.x), radius);
  return { x: x / outline.width, y: y / outline.height };
}
