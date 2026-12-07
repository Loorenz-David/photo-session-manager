import { expect, it } from 'vitest';
import { photoNumbers } from '@/features/form/photoNumbers';
import { FIXTURE_F, photo } from './cr3_fixture';

it('cr3_c1a_photo_numbers_follow_the_display_order', () => {
  const labels = photoNumbers(FIXTURE_F);
  expect(labels).toEqual(new Map([[11, '1'], [10, '2'], [21, '3'], [20, '4'], [31, 'C1'], [30, 'C2']]));
  expect(labels.has(40)).toBe(false);
});

it('cr3_c1b_null_positions_come_last_by_id', () => {
  const labels = photoNumbers([photo(14, 'main', 1), photo(12, 'main', null), photo(13, 'main', null)]);
  expect(labels).toEqual(new Map([[14, '1'], [12, '2'], [13, '3']]));
});
