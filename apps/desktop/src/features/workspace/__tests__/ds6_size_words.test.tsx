import { expect, it } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';
import { wordsOf } from '../DimensionCard';
import { busyWords } from '../drawingWords';

/** DS6 (book 08D MC-DI12): what a view that cannot be sized says, on its card and when an action on it is refused. */

function card(state: string, reason: string | null): IllustrationCard {
  return {
    illustration_id: null, view_id: 1, name: 'Side', shot: 2, detail_of: null, state, approved: false, approved_by_publish: false, reason, webp_path: null,
    other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: 12, style_note: null,
  };
}

it('ds6_c1_card_words', () => {
  expect(wordsOf(card('not_set_up', null))).toBe('Set up this view in Settings › Views');
  expect(wordsOf(card('waiting', null))).toBe('Waiting for shot 2');
  expect(wordsOf(card('waiting_values', 'Height, Depth'))).toBe('Waiting for measurements: Height, Depth');
});

it('ds6_c6_refusal_words', () => {
  const refusal = (state: string, names: string) => ({ code: 'view_not_ready', message: `view_not_ready: ${state}`, data: { state, names } });
  expect(busyWords(refusal('not_set_up', ''))).toBe('Set up this view in Settings › Views');
  expect(busyWords(refusal('waiting_values', 'Depth'))).toBe('Waiting for measurements: Depth');
  expect(busyWords({ code: 'illustration_busy', message: '', data: { state: 'waiting' } })).toBe('Already waiting');
  expect(busyWords({ code: 'other', message: 'x', data: null })).toBeNull();
});
