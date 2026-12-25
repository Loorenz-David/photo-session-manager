/**
 * DS14·C6 — "Dimensions to take" on the phone's measuring row (book 10I MC-MT20, rule 21). The item drawer's measuring
 * row follows the session feed's `dimensions_to_take` (the Mac derives it; the phone only follows it) and starts the
 * sequence on Dimensions. The phone runs for real against the fake Mac (`helpers.ts`).
 */
import { screen, within } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { advance, chairSession, macChanges, phoneEnv } from './helpers';
import { API, measuringPhone, postsTo, runOf, SESSION, stepOf } from './mt4_helpers';

const drawer = () => screen.getByTestId('item-drawer');
const session12 = (toTake: string[]) => chairSession(session => {
  session.id = SESSION;
  session.dimensions_to_take = toTake;
});
/** The drawer's measuring row (the last solid button of its actions). */
const measuringRow = () => within(drawer()).getByRole('button', { name: /^(Dimensions to take|Fill item properties)$/ });

async function openDrawer(): Promise<void> {
  screen.getByRole('button', { name: 'Item' }).click();
  await advance(0);
}

describe('DS14·C6 Dimensions to take in the item drawer', () => {
  test('ds14_c6_the_row_reads_dimensions_to_take_while_depth_is_missing_then_as_today_and_starts_dimensions', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { open: false });
    await macChanges(env, session12(['Depth']));
    await openDrawer();
    expect(measuringRow().textContent).toBe('Dimensions to take');
    expect(measuringRow().getAttribute('data-to-take')).toBe('true');

    // The value arrived (however): the feed lists none, and the row is as today.
    await macChanges(env, session12([]));
    expect(measuringRow().textContent).toBe('Fill item properties');
    expect(measuringRow().getAttribute('data-to-take')).toBeNull();

    // Missing again: a tap starts the sequence on Dimensions, once.
    await macChanges(env, session12(['Depth']));
    const snapshot = runOf({
      origin: 'new_session', page: 'dimensions', phase: 'ready', position: { key: 'depth', entry: null }, empty_count: 1, blocking: ['Depth'],
      steps: [stepOf({ index: 0, label: 'Depth', required: true, blocks: true })],
    }, 3000);
    env.mac.answer(`POST ${API}/sessions/${SESSION}/sequence`, 200, { page: 'dimensions', measuring: snapshot, rev: 600, session: session12(['Depth']) });
    env.mac.answer(`GET ${API}/measuring`, 200, snapshot);
    measuringRow().click();
    await advance(0);
    const sent = postsTo(env, `/sessions/${SESSION}/sequence`);
    expect(sent.map(post => post.body)).toEqual([{ from: 'dimensions_to_take' }]);
    expect(sent[0].request).not.toBeNull();
    expect(postsTo(env, '/measuring/open')).toEqual([]);
    expect(screen.getByTestId('measuring-dimensions')).toBeTruthy();
    expect(within(screen.getByTestId('measuring-card')).getByText('Depth')).toBeTruthy();
    expect(within(screen.getByTestId('measuring-dimensions')).getByRole('button', { name: 'Open session' })).toBeTruthy();
  });

  test('ds14_c6_without_missing_values_the_row_opens_the_page_as_today', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { open: false });
    await macChanges(env, session12([]));
    await openDrawer();
    measuringRow().click();
    await advance(0);
    expect(postsTo(env, `/sessions/${SESSION}/sequence`)).toEqual([]);
    expect(postsTo(env, '/measuring/open').map(post => post.body)).toEqual([{ session_id: SESSION }]);
  });
});
