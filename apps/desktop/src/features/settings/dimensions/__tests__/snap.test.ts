// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import type { Outline } from '@/services/viewSetup';
import { snapEnd } from '../snap';

// VA3b·C7 (plan VA3b_views_by_hand; master_plan_settings.md §5 SN.2–SN.3, MC-VA4): `snapEnd` on every case of the table
// it shares with research's `setup::snap_end` (VA4a), `crates/illustrate/fixtures/snap_cases.json`.

type Case = { name: string; outline: string; point: [number, number]; radius: number; alt: boolean; expected: [number, number] };
// The tests run from `apps/desktop`; the table lives with the illustrate crate's fixtures.
const table = JSON.parse(readFileSync('../../crates/illustrate/fixtures/snap_cases.json', 'utf8')) as {
  tolerance: number;
  outlines: Record<string, Outline>;
  cases: Case[];
};
const snapped = (entry: Case) => snapEnd({ x: entry.point[0], y: entry.point[1] }, table.outlines[entry.outline], entry.radius, entry.alt);

it('va3b_c7a_every_shared_case_snaps_as_the_table_says', () => {
  expect(table.cases.length).toBeGreaterThanOrEqual(12);
  for (const entry of table.cases) {
    const point = snapped(entry);
    expect(Math.abs(point.x - entry.expected[0]), `${entry.name}: x ${point.x}`).toBeLessThanOrEqual(table.tolerance);
    expect(Math.abs(point.y - entry.expected[1]), `${entry.name}: y ${point.y}`).toBeLessThanOrEqual(table.tolerance);
  }
});

it('va3b_c7b_the_option_key_never_snaps', () => {
  const held = table.cases.filter(entry => entry.alt);
  expect(held.length).toBeGreaterThan(0);
  for (const entry of held) {
    const outline = table.outlines[entry.outline];
    // The same point without the key does snap; with it the point comes back only normalised.
    expect(snapEnd({ x: entry.point[0], y: entry.point[1] }, outline, entry.radius, false)).not.toEqual(snapped(entry));
    expect(snapped(entry)).toEqual({ x: entry.point[0] / outline.width, y: entry.point[1] / outline.height });
  }
});
