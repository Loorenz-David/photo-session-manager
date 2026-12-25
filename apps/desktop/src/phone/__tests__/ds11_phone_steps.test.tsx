/**
 * DS11 (`plans/DS11_steps_by_key.md` C4, A10; book 10I MC-MT17): the phone names a dimension by its field, and says so
 * when the field it tapped has just left the list. The phone runs for real against the fake Mac (`helpers.ts`).
 */
import { screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { advance, phoneEnv } from './helpers';
import { API, measuringPhone, postsTo, RUN, runOf, stepOf } from './mt4_helpers';

const cardName = () => screen.getByTestId('measuring-card').querySelector('.pm-card-name')!.textContent;
const row = (name: string) => Array.from(document.querySelectorAll<HTMLButtonElement>('.pm-row'))
  .find(candidate => candidate.querySelector('.pm-row-name')!.textContent === name)!;

describe('DS11·C4 a dimension that left the list', () => {
  test('ds11_c4_a_tapped_row_that_is_gone_is_said_and_the_list_is_read_again', async () => {
    const env = phoneEnv();
    const [width, depth, seat] = [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 1, label: 'Seat' })];
    const at = { page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, empty_count: 2 } as const;
    await measuringPhone(env, { snapshot: runOf({ ...at, steps: [width, depth] }, 10) });
    env.mac.answer(`POST ${API}/measuring/choose`, 409, { error: { code: 'step_gone' } });
    env.mac.answer(`GET ${API}/measuring`, 200, runOf({ ...at, steps: [width, seat] }, 11));
    row('Depth').click();
    await advance(0);
    expect(postsTo(env, '/measuring/choose').map(post => post.body)).toEqual([{ run_id: RUN, key: 'depth' }]);
    expect(screen.getByTestId('toast').textContent).toBe('The list changed — choose the row again');
    expect(cardName()).toBe('Width');
    expect(row('Seat')).toBeDefined();
    expect(row('Depth')).toBeUndefined();
  });
});
