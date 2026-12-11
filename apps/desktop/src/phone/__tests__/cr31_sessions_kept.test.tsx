// CR31·U2 (`plans/CR31_phone_reads_one_client.md` rows CR31·C5, C6; `master_plan_corrections.md` §5 QC9 (e)–(g); book 10J
// LV-D26): the Sessions screen's page and searches kept in the phone's client; a new item's SKU never kept. The screen
// shows while no session is the target; it is left by tapping a row (the target becomes that session) and shown again
// with ‹ (the target is none again). "Held" = the Mac has not answered yet (`FakeMac.hold`).
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { SessionRow } from '../api';
import { advance, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const API = '/api/phone/v1';
const SESSIONS = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions'];
const STARTING = [...SESSIONS, 'start_session'];
const row = (id: number, sku: string, title: string): SessionRow =>
  ({ id, sku, title, item_type: 'Chair', photos: 1, published: false, arranged: false, cover: null });
const A = row(43, 'PSM-4413', 'Oak table');
const A2 = row(43, 'PSM-4413', 'Oak table, oiled');
const B = row(44, 'PSM-4414', 'Stool');

const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const titles = () => Array.from(screen.getByTestId('sessions-screen').querySelectorAll('.ph-session-title')).map(title => title.textContent);
const back = () => screen.getByRole('button', { name: 'Sessions' });
const pageReads = (env: PhoneEnv) => env.mac.gets('/sessions?page=1').length;

async function start(features: string[]): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [A, B], page: 1, pages: 1 });
  await startPhone(env, null);
  return env;
}
async function type(text: string): Promise<void> {
  fireEvent.change(box(), { target: { value: text } });
  await advance(0);
}
/** Leaves the Sessions screen (a row tapped: that session is the target) and comes back to it (‹). */
async function leaveAndComeBack(): Promise<void> {
  screen.getAllByTestId('session-row')[0].click();
  await advance(0);
  expect(screen.queryByTestId('sessions-screen')).toBeNull();
  back().click();
  await advance(0);
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
}

// ---- CR31·C5: the Sessions screen shown at once and read again ----

test('cr31_c5a_the_sessions_screen_again_shows_the_kept_page_at_once_and_reads_it_once_more', async () => {
  const env = await start(SESSIONS);
  expect(titles()).toEqual(['Oak table', 'Stool']);
  const before = pageReads(env);
  env.mac.hold();
  await leaveAndComeBack();
  // The read of this opening is held: the kept page shows.
  expect(titles()).toEqual(['Oak table', 'Stool']);
  expect(pageReads(env)).toBe(before + 1);
});

test('cr31_c5b_the_page_read_again_replaces_what_differs', async () => {
  const env = await start(SESSIONS);
  env.mac.hold();
  await leaveAndComeBack();
  expect(titles()).toEqual(['Oak table', 'Stool']);
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [A2, B], page: 1, pages: 1 });
  await env.mac.releaseOne(`GET ${API}/sessions?page=1`);
  expect(titles()).toEqual(['Oak table, oiled', 'Stool']);
});

// ---- CR31·C6: a search kept per text; a new item never kept ----

test('cr31_c6a_a_text_searched_before_shows_its_answers_after_the_debounce', async () => {
  const env = await start(SESSIONS);
  env.mac.answer(`GET ${API}/sessions/search?q=ab`, 200, { rows: [B] });
  await type('ab');
  await advance(75);
  expect(titles()).toEqual(['Stool']);
  await type('');
  expect(titles()).toEqual(['Oak table', 'Stool']);
  const before = env.mac.gets('/sessions/search?q=ab').length;
  env.mac.hold();
  await type('ab');
  await advance(75);
  // Read again, and held: the answers kept for "ab" show.
  expect(env.mac.gets('/sessions/search?q=ab')).toHaveLength(before + 1);
  expect(titles()).toEqual(['Stool']);
});

test('cr31_c6b_each_new_item_reads_its_own_sku', async () => {
  const env = await start(STARTING);
  const skus = ['PSM-0502', 'PSM-0503'];
  env.mac.answers.set(`GET ${API}/items/new`, () => ({ status: 200, body: { sku: skus[env.mac.gets('/items/new').length - 1], types: ['Tables'], types_failed: false } }));
  await type('oak');
  await advance(300);
  expect(screen.getByRole('button', { name: 'New item · PSM-0502' })).toBeTruthy();
  await type('');
  env.mac.hold();
  await leaveAndComeBack();
  await env.mac.release();
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  await type('oak');
  await advance(300);
  expect(env.mac.gets('/items/new')).toHaveLength(2);
  expect(screen.getByRole('button', { name: 'New item · PSM-0503' })).toBeTruthy();
});
