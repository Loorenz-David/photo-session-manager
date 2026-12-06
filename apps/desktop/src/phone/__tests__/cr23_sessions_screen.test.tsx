// CR23·U3 — the phone's Sessions screen and ‹ SKU (master_plan_corrections §5 PS1–PS6, §6 v13; book 10J LV-D26 (1),
// (3), (7), (8)): rows CR23·C10–C14, and `targetOf` (PS2) on its own. Fixture: `hello.features` = the five of today and
// "sessions" (unless the row says otherwise); `GET /session` answers no session or `chairSession()` with SKU
// `PSM-4412` (id 7); `GET /sessions?page=1` answers two rows (`PSM-4413` "Oak table", cover "c1"; `PSM-4414` "Stool",
// no cover), `pages: 1`. "Held" = the Mac has not answered yet (`FakeMac.hold`).
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PhoneSession, SessionRow } from '../api';
import type { PendingAction } from '../predict';
import { targetOf } from '../sessions';
import { TEXT } from '../state';
import { advance, chairSession, lift, type PhoneEnv, phoneEnv, press, slide, startPhone, TOKEN } from './helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions'];
const API = '/api/phone/v1';
const OAK = 43;
const STOOL = 44;
const row = (id: number, sku: string, title: string, photos: number, cover: string | null, change: Partial<SessionRow> = {}): SessionRow =>
  ({ id, sku, title, item_type: 'Chair', photos, published: false, arranged: false, cover, ...change });
const OPEN_ROWS = [row(OAK, 'PSM-4413', 'Oak table', 3, 'c1'), row(STOOL, 'PSM-4414', 'Stool', 1, null)];
const chair = () => chairSession(session => {
  session.item.sku = 'PSM-4412';
});

const shutter = () => screen.queryByRole('button', { name: 'Capture' });
const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const toast = () => screen.getByTestId('toast').textContent;
const rowsShown = (within_: HTMLElement = screen.getByTestId('sessions-screen')) =>
  within(within_).queryAllByTestId('session-row').map(element => element.querySelector('.ph-session-sku')!.textContent);
const back = () => screen.queryByRole('button', { name: 'Sessions' });

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
async function type(text: string): Promise<void> {
  fireEvent.change(box(), { target: { value: text } });
  await advance(0);
}
/** A paired phone with the `sessions` feature (or `features`), on `session`; what happened before is forgotten. */
async function start(session: PhoneSession | null, features: string[] = FEATURES): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features };
  env.mac.answer('GET /api/phone/v1/sessions?page=1', 200, { rows: OPEN_ROWS, page: 1, pages: 1 });
  await startPhone(env, session);
  return env;
}
const sessionReads = (env: PhoneEnv) => env.mac.gets('/sessions?page=1').length;

// ---- PS2: `targetOf` ----

const pending = (...actions: PendingAction['action'][]): PendingAction[] =>
  actions.map((action, index) => ({ request_id: `p-${index + 1}`, action, sent: false, first_sent_at: null, answered_rev: null }));

test('cr23_ps2_target_is_the_last_open', () => {
  expect(targetOf(7, pending({ kind: 'classify', session_id: 7, photo_id: 201, to: 'main' }, { kind: 'leave', session_id: 7 }, { kind: 'open', session_id: OAK, sku: 'PSM-4413' }))).toBe(OAK);
});

test('cr23_ps2_target_after_a_leave_or_a_finish_is_none', () => {
  expect(targetOf(7, pending({ kind: 'leave', session_id: 7 }))).toBeNull();
  expect(targetOf(7, pending({ kind: 'open', session_id: OAK, sku: 'PSM-4413' }, { kind: 'finish', session_id: OAK }))).toBeNull();
});

test('cr23_ps2_target_without_a_session_action_is_the_macs', () => {
  expect(targetOf(7, pending({ kind: 'current', session_id: 7, container_id: null }))).toBe(7);
  expect(targetOf(null, [])).toBeNull();
});

// ---- C10: the Sessions screen, and an older Mac ----

test('cr23_c10a_no_active_session_shows_the_sessions_screen', async () => {
  await start(null);
  expect(box().placeholder).toBe('SKU, title or barcode');
  expect(screen.getByText('Open sessions')).toBeTruthy();
  expect(shutter()).toBeNull();
  expect(document.querySelector('[aria-label="Capture"]')).toBeNull();
});

test('cr23_c10b_without_the_feature_the_phone_is_as_today', async () => {
  const env = await start(null, FEATURES.filter(feature => feature !== 'sessions'));
  expect(screen.getByText(TEXT.noSession)).toBeTruthy();
  expect(env.mac.requests.filter(request => request.path.startsWith(`${API}/sessions`))).toEqual([]);
  expect(screen.queryByTestId('sessions-screen')).toBeNull();
});

// ---- C11: the open sessions ----

test('cr23_c11a_the_open_sessions_in_order_with_their_cover', async () => {
  await start(null);
  expect(rowsShown()).toEqual(['PSM-4413', 'PSM-4414']);
  const [oak, stool] = screen.getAllByTestId('session-row');
  expect(within(oak).getByText('Oak table')).toBeTruthy();
  expect(within(oak).getByText('3 photos')).toBeTruthy();
  expect(within(stool).getByText('Stool')).toBeTruthy();
  expect(within(stool).getByText('1 photo')).toBeTruthy();
  expect(oak.querySelector('img')!.getAttribute('src')).toBe(`${API}/sessions/${OAK}/cover?v=c1&pair=${TOKEN}`);
  expect(stool.querySelector('img')).toBeNull();
});

test('cr23_c11b_read_once_per_showing_and_once_per_new_rev', async () => {
  const env = await start(null);
  expect(sessionReads(env)).toBe(1);
  await advance(60_000);
  expect(sessionReads(env)).toBe(1);
  await env.socket().text({ type: 'session', session_id: null, rev: 50 });
  expect(sessionReads(env)).toBe(2);
  await env.socket().text({ type: 'session', session_id: null, rev: 50 });
  expect(sessionReads(env)).toBe(2);
});

test('cr23_c11c_show_more_reads_the_next_page_and_appends_it', async () => {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer('GET /api/phone/v1/sessions?page=1', 200, { rows: OPEN_ROWS, page: 1, pages: 2 });
  env.mac.answer('GET /api/phone/v1/sessions?page=2', 200, { rows: [row(45, 'PSM-4415', 'Lamp', 0, null)], page: 2, pages: 2 });
  await startPhone(env, null);
  expect(env.mac.gets('/sessions?page=2')).toHaveLength(0);
  await click(screen.getByRole('button', { name: 'Show more' }));
  expect(env.mac.gets('/sessions?page=2')).toHaveLength(1);
  expect(rowsShown()).toEqual(['PSM-4413', 'PSM-4414', 'PSM-4415']);
  expect(screen.queryByRole('button', { name: 'Show more' })).toBeNull();
});

// ---- C12: the search ----

test('cr23_c12a_the_search_waits_75_ms_without_typing', async () => {
  const env = await start(null);
  env.mac.answer('GET /api/phone/v1/sessions/search?q=4412', 200, { rows: [row(7, 'PSM-4412', 'Oak Lounge Chair', 4, null)] });
  await type('44');
  await advance(40);
  await type('4412');
  await advance(75);
  expect(env.mac.gets('/sessions/search?q=44')).toHaveLength(0);
  expect(env.mac.gets('/sessions/search?q=4412')).toHaveLength(1);
  const found = screen.getByTestId('sessions-found');
  expect(screen.getByText('Sessions')).toBeTruthy();
  expect(rowsShown(found)).toEqual(['PSM-4412']);
});

test('cr23_c12b_a_stale_answer_is_dropped', async () => {
  const env = await start(null);
  env.mac.answer('GET /api/phone/v1/sessions/search?q=44', 200, { rows: OPEN_ROWS });
  env.mac.answer('GET /api/phone/v1/sessions/search?q=4412', 200, { rows: [row(7, 'PSM-4412', 'Oak Lounge Chair', 4, null)] });
  env.mac.hold();
  await type('44');
  await advance(75);
  await type('4412');
  await advance(75);
  expect(env.mac.gets('/sessions/search?q=44')).toHaveLength(1);
  expect(env.mac.gets('/sessions/search?q=4412')).toHaveLength(1);
  expect(screen.getByText('Searching…')).toBeTruthy();
  await env.mac.releaseOne('GET /api/phone/v1/sessions/search?q=4412');
  await env.mac.releaseOne('GET /api/phone/v1/sessions/search?q=44');
  expect(rowsShown(screen.getByTestId('sessions-found'))).toEqual(['PSM-4412']);
});

test('cr23_c12c_a_published_hit_says_so', async () => {
  const env = await start(null);
  env.mac.answer('GET /api/phone/v1/sessions/search?q=4413', 200, { rows: [row(OAK, 'PSM-4413', 'Oak table', 3, 'c1', { published: true })] });
  await type('4413');
  await advance(75);
  const [hit] = within(screen.getByTestId('sessions-found')).getAllByTestId('session-row');
  expect(within(hit).getByText(/Published/)).toBeTruthy();
});

// ---- C13: open ----

test('cr23_c13a_open_shows_the_session_at_the_tap', async () => {
  const env = await start(null);
  env.mac.hold();
  await click(screen.getAllByTestId('session-row')[0]);
  expect(back()?.textContent).toBe('‹ PSM-4413');
  const skeleton = screen.getByTestId('dock-skeleton');
  expect(skeleton.querySelectorAll('[data-dock-k]')).toHaveLength(0);
  expect(skeleton.querySelectorAll('.ph-photo-wait').length).toBeGreaterThan(0);
  expect(shutter()?.getAttribute('aria-disabled')).toBe('true');
  const opens = env.mac.requests.filter(request => request.method === 'POST' && request.path === `${API}/sessions/${OAK}/open`);
  expect(opens).toHaveLength(1);
  expect(opens[0].request).toMatch(/^[0-9a-z]{8}-\d+$/);
});

test('cr23_c13b_a_session_seen_before_shows_its_last_view', async () => {
  const env = await start(chair());
  env.mac.answer('GET /api/phone/v1/sessions?page=1', 200, { rows: [row(7, 'PSM-4412', 'Oak Lounge Chair', 4, null), ...OPEN_ROWS], page: 1, pages: 1 });
  env.mac.view = { session: null };
  await click(back()!);
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(rowsShown()).toEqual(['PSM-4412', 'PSM-4413', 'PSM-4414']);
  env.mac.hold();
  await click(screen.getAllByTestId('session-row')[0]);
  const tiles = Array.from(screen.getByTestId('dock').querySelectorAll<HTMLElement>('[data-dock-k]')).map(tile => tile.dataset.dockK);
  expect(tiles).toEqual(['p201', 's11', 's13', 'p202', 'free', 'p203']);
  expect(back()?.textContent).toBe('‹ PSM-4412');
  expect(shutter()?.getAttribute('aria-disabled')).toBe('true');
});

test('cr23_c13c_a_refused_open_goes_back_with_the_notice', async () => {
  const env = await start(null);
  env.mac.answer(`POST ${API}/sessions/${OAK}/open`, 409, { error: { code: 'remote_item', message: 'remote' } });
  await click(screen.getAllByTestId('session-row')[0]);
  await advance(0);
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(toast()).toBe('Bring this item back on the Mac to shoot it');
});

// ---- C14: ‹ SKU ----

test('cr23_c14a_back_leaves_at_the_tap', async () => {
  const env = await start(chair());
  env.mac.requests.length = 0;
  env.mac.hold();
  expect(back()?.textContent).toBe('‹ PSM-4412');
  await click(back()!);
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(shutter()).toBeNull();
  const leaves = env.mac.requests.filter(request => request.method === 'POST' && request.path === `${API}/session/leave`);
  expect(leaves.map(request => request.body)).toEqual([{ session_id: 7 }]);
  expect(leaves[0].request).toMatch(/^[0-9a-z]{8}-\d+$/);
});

test('cr23_c14b_the_leave_goes_after_the_action_before_it', async () => {
  const env = await start(chair());
  env.mac.requests.length = 0;
  // The Preview of photo 201 (shot B, tile x 44), swiped up to Condition with the Mac holding.
  const dock = screen.getByTestId('dock');
  press(dock, 44, 742);
  lift(dock, 44, 742);
  await advance(0);
  env.mac.hold();
  const viewport = screen.getByTestId('preview-viewport');
  press(viewport, 195, 305);
  slide(viewport, 195, 185);
  lift(viewport, 195, 185);
  await advance(0);
  await click(screen.getByRole('button', { name: 'Close' }));
  await click(back()!);
  expect(env.mac.allPosts()).toEqual([['/photos/201/classify', { session_id: 7, to: 'condition' }]]);
  await env.mac.releaseOne(`POST ${API}/photos/201/classify`);
  expect(env.mac.allPosts()).toEqual([['/photos/201/classify', { session_id: 7, to: 'condition' }], ['/session/leave', { session_id: 7 }]]);
});

test('cr23_c14c_no_back_in_the_simplified_view', async () => {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  window.localStorage.setItem('psm.phone.simpleView', 'on');
  await startPhone(env, chair());
  expect(screen.getByRole('button', { name: 'Capture' })).toBeTruthy();
  expect(back()).toBeNull();
  expect(screen.queryByText('‹ PSM-4412')).toBeNull();
});
