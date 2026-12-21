// SC10 — arming the wide plate from the phone (book 10L SR17, N14; 10M MC-SR7 §1, §3): rows SC10·C2(a)–(c), SC10·C5(b).
// Fixture: the chair session (id 7; shooting order B "02 · Back" with a photo, A "01 · Front" empty and current,
// C "03 · Container 3" empty), `hello.features` with "plates", the set's wide plate present at 09:12 on this phone's
// clock. The Mac's views carry `rev`; `POST /plates/arm` and `/plates/cancel` answer `{ok: true}` (no session, so the
// phone reads the feed); `POST /capture` answers `{capture_id: 'c1', rev: 12}`.
import { fireEvent, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, chairSession, type PhoneEnv, phoneEnv, startPhone, stripFrame } from './helpers';

const PLATES = ['live', 'capture', 'focus', 'current_shot', 'move', 'plates'];
const API = '/api/phone/v1';
const AT_0912 = new Date(2026, 11, 21, 9, 12).getTime();
const AT_0930 = new Date(2026, 11, 21, 9, 30).getTime();
type Plate = NonNullable<PhoneSession['wide_plate']>;
const present: Plate = { state: 'present', taken_at: AT_0912, armed: false };
const armed: Plate = { state: 'present', taken_at: AT_0912, armed: true };
const withPlate = (plate: Plate) => chairSession(session => {
  session.wide_plate = plate;
});

const drawer = () => screen.getByTestId('item-drawer');
const row = () => within(drawer()).getByTestId('wide-plate-row');
const line = () => row().querySelector('[role="status"]')!.textContent;
const buttons = () => Array.from(row().querySelectorAll('button')).map(button => button.textContent);
const button = (name: string) => Array.from(row().querySelectorAll('button')).find(candidate => candidate.textContent === name)!;
/** What the drawer's rows say (SKU, Current shot, Angle, Set, Images). */
const facts = () => Array.from(drawer().querySelectorAll('.ph-row')).map(fact => fact.textContent);
const dock = () => screen.getByTestId('dock');
const current = () => dock().querySelector('[aria-current="true"]')?.getAttribute('aria-label') ?? null;
/** The dock's tiles (key and picture) and how many show a photo on its way. */
const tiles = () => [stripFrame('dock'), dock().querySelectorAll('.ph-photo-wait').length];
const plates = (env: PhoneEnv) => env.mac.requests.filter(request => request.method === 'POST' && request.path.startsWith(`${API}/plates`));

const urlStatics = URL as unknown as Record<string, unknown>;
beforeEach(() => {
  Object.defineProperty(urlStatics, 'createObjectURL', { configurable: true, writable: true, value: () => 'blob:frame' });
  Object.defineProperty(urlStatics, 'revokeObjectURL', { configurable: true, writable: true, value: () => undefined });
});
afterEach(() => {
  delete urlStatics.createObjectURL;
  delete urlStatics.revokeObjectURL;
});

async function start(plate: Plate): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: PLATES };
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c1', rev: 12 });
  await startPhone(env, withPlate(plate));
  env.mac.view = { session: withPlate(plate), rev: 10 };
  env.mac.requests.length = 0;
  return env;
}
async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
async function openMenu(): Promise<void> {
  await click(screen.getByRole('button', { name: 'Item' }));
}
/** The Mac changed the session at `rev` (an arm, a cancel, the plate's arrival): a `session` message. */
async function macChanges(env: PhoneEnv, session: PhoneSession, rev: number): Promise<void> {
  env.mac.view = { session, rev };
  await env.socket().text({ type: 'session', session_id: session.id, rev });
}

// ---- C2(a): Retake wide plate asks the Mac once and changes nothing by itself ----

test('sc10_c2a_retake_calls_plate_arm_once_and_changes_nothing_until_the_feed_says_armed', async () => {
  const env = await start(present);
  await openMenu();
  env.mac.hold();
  await click(button('Retake wide plate'));
  expect(plates(env).map(request => [request.path, request.body])).toEqual([[`${API}/plates/arm`, { session_id: 7 }]]);
  // The Mac has not answered: the row is as the feed last said.
  expect(line()).toBe('Wide plate · 09:12');
  expect(buttons()).toEqual(['Retake wide plate']);
  // The Mac answers `{ok: true}` and its feed still says not armed: still nothing changes on the phone.
  await env.mac.release();
  await advance(0);
  expect(line()).toBe('Wide plate · 09:12');
  expect(buttons()).toEqual(['Retake wide plate']);
  expect(plates(env)).toHaveLength(1);
});

// ---- C2(b): the feed says armed; Cancel ----

test('sc10_c2b_the_feed_says_armed_the_row_reads_next_shot_and_cancel_calls_plate_cancel_once', async () => {
  const env = await start(present);
  await openMenu();
  env.mac.view = { session: withPlate(armed), rev: 11 };
  await click(button('Retake wide plate'));
  // The answer carried no session: the phone read the feed, which says armed.
  expect(line()).toBe('Next shot is the wide plate…');
  expect(buttons()).toEqual(['Cancel']);
  await click(button('Cancel'));
  expect(plates(env).map(request => [request.path, request.body])).toEqual([[`${API}/plates/arm`, { session_id: 7 }], [`${API}/plates/cancel`, undefined]]);
});

// ---- C2(c): the plate arrives; the shots do not move ----

test('sc10_c2c_the_plate_arrives_with_a_new_time_and_the_shot_count_and_current_shot_are_unchanged', async () => {
  const env = await start(armed);
  await openMenu();
  expect(line()).toBe('Next shot is the wide plate…');
  const before = facts();
  const currentBefore = current();
  const tilesBefore = tiles();
  expect(before).toContain('Current shot01/03 · 1:1');
  expect(before).toContain('Images2 main · 1 condition');
  expect(currentBefore).toBe('01 · Front');
  // The plate exposure, fired from the phone's shutter: pressed, then the camera's report.
  await click(screen.getByRole('button', { name: 'Close' }));
  fireEvent.pointerDown(screen.getByRole('button', { name: 'Capture' }), { pointerId: 3 });
  fireEvent.pointerUp(screen.getByRole('button', { name: 'Capture' }), { pointerId: 3 });
  await advance(0);
  expect(env.mac.posts('/capture')).toHaveLength(1);
  expect(facts()).toEqual(before);
  expect(current()).toBe(currentBefore);
  expect(tiles()).toEqual(tilesBefore);
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
  await advance(0);
  expect(facts()).toEqual(before);
  expect(current()).toBe(currentBefore);
  expect(tiles()).toEqual(tilesBefore);
  // The Mac's feed: the arm ended, the wide plate is new; the session's photos are unchanged.
  await macChanges(env, withPlate({ state: 'present', taken_at: AT_0930, armed: false }), 12);
  await advance(0);
  expect(line()).toBe('Wide plate · 09:30');
  expect(buttons()).toEqual(['Retake wide plate']);
  expect(facts()).toEqual(before);
  expect(current()).toBe(currentBefore);
  expect(tiles()).toEqual(tilesBefore);
});

// ---- C5(b): a change on the Mac (its own Retake wide plate) re-reads the feed once ----

test('sc10_c5b_a_studio_change_notice_from_the_mac_reads_the_feed_once_and_the_row_follows', async () => {
  const env = await start(present);
  await openMenu();
  await macChanges(env, withPlate(armed), 11);
  await advance(0);
  expect(env.mac.gets('/session')).toHaveLength(1);
  expect(line()).toBe('Next shot is the wide plate…');
  expect(buttons()).toEqual(['Cancel']);
  expect(plates(env)).toEqual([]);
});
