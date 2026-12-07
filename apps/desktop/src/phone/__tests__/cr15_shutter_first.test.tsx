// CR15·U4 — the shutter lane on the phone (master_plan_corrections §5 SF5, SF6, the v9 amendments of SY3 (4), PL2, PL4,
// PL5 (b); book 10J LV-D24 (1), (6)): rows CR15·C11–C13. Fixture (helpers `chairSession`): shots in shooting order
// B "02 · Back" (photo 201), A "01 · Front" (empty, current), C "03 · Container 3" (empty); extra 202 ("04"); condition
// 203. Dock tile centres x: "02" 44 · "01" 108 · "03" 172 · "04" 236 · Free 300; y 742. "Held" = the Mac has not
// answered yet (`FakeMac.hold`). The move in flight is the extra 202 dropped onto B (a swap: the current shot stays A).
import { fireEvent, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import type { PhoneSession } from '../api';
import { A, advance, C, chairSession, lift, type PhoneEnv, phoneEnv, press, slide, startPhone } from './helpers';

const X = { b: 44, a: 108, c: 172, extra: 236, free: 300 };
const Y = 742;
const CAPTURE = 'POST /api/phone/v1/capture';
const CURRENT = 'POST /api/phone/v1/current';
const dock = () => screen.getByTestId('dock');
const tile = (label: string) => dock().querySelector(`[aria-label="${label}"]`) as HTMLElement;
const incoming = (label: string) => tile(label).hasAttribute('data-incoming');
const current = () => dock().querySelector('[aria-current="true"]')?.getAttribute('aria-label') ?? null;
const shutter = () => screen.getByRole('button', { name: 'Capture' });

afterEach(() => {
  vi.restoreAllMocks();
});

async function start(session: PhoneSession = chairSession()): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, session);
  env.mac.requests.length = 0;
  return env;
}
async function shoot(): Promise<void> {
  fireEvent.pointerDown(shutter(), { pointerId: 3 });
  fireEvent.pointerUp(shutter(), { pointerId: 3 });
  await advance(0);
}
/** The extra 202 dropped onto B: a move, held by the Mac. */
async function moveInFlight(env: PhoneEnv): Promise<void> {
  env.mac.hold();
  press(dock(), X.extra, Y);
  await advance(400);
  slide(dock(), X.b, Y);
  lift(dock(), X.b, Y);
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/photos/202/move', { session_id: 7, target: { kind: 'container', container_id: 12 } }]]);
}
async function tapDock(x: number): Promise<void> {
  press(dock(), x, Y);
  lift(dock(), x, Y);
  await advance(0);
}
/** The bodies of the capture requests sent. */
const captures = (env: PhoneEnv) => env.mac.posts('/capture') as { shot: unknown; tapped_at: unknown; wait_ms: unknown }[];

// ---- CR15·C11: sent at once, naming its shot ----

test('cr15_c11a_the_shutter_is_sent_while_a_move_waits_for_its_answer', async () => {
  const env = await start();
  await moveInFlight(env);
  await shoot();
  // The move's answer is still held: the capture went out beside it.
  expect(captures(env)).toHaveLength(1);
  expect(captures(env)[0].shot).toEqual({ container_id: A });
  expect(env.mac.allPosts().map(([path]) => path)).toEqual(['/photos/202/move', '/capture']);
});

test('cr15_c11b_a_shot_chosen_but_not_sent_is_carried_by_the_capture', async () => {
  const env = await start();
  env.mac.answer(CAPTURE, 200, { capture_id: 'c1', rev: 12 });
  await moveInFlight(env);
  await tapDock(X.c);
  // The choice waits behind the move (one at a time).
  expect(env.mac.posts('/current')).toEqual([]);
  expect(current()).toBe('03 · Container 3');
  await shoot();
  expect(captures(env)[0].shot).toEqual({ container_id: C });
  await env.mac.release();
  await advance(2000);
  expect(env.mac.posts('/current')).toEqual([]);
  // CR19 AX2 (declared change of behaviour; was "the current shot is A"): with no report yet C shows it is being taken
  // and stays current.
  expect(incoming('03 · Container 3')).toBe(true);
  expect(incoming('01 · Front')).toBe(false);
  expect(current()).toBe('03 · Container 3');
});

test('cr15_c11c_a_shutter_in_free_names_no_shot', async () => {
  const env = await start(chairSession(s => {
    s.current = { kind: 'free' };
  }));
  env.mac.hold();
  await shoot();
  expect(captures(env)[0].shot).toEqual({ container_id: null });
});

// ---- CR15·C12: no read after the answer; a carried choice refused says nothing ----

test('cr15_c12a_the_capture_answer_starts_no_read_and_the_capture_stays_until_the_mac_has_it', async () => {
  const env = await start();
  env.mac.answer(CAPTURE, 200, { capture_id: 'c1', rev: 12 });
  await shoot();
  await advance(0);
  expect(captures(env)).toHaveLength(1);
  expect(env.mac.gets('/session')).toEqual([]);
  expect(incoming('01 · Front')).toBe(true);
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
  await advance(0);
  expect(env.mac.gets('/session')).toEqual([]);
  // A view older than the capture's revision does not end it.
  env.mac.view = { session: chairSession(), rev: 11 };
  await env.socket().text({ type: 'session', session_id: 7, rev: 11 });
  await advance(0);
  expect(incoming('01 · Front')).toBe(true);
  // The Mac's view at 12 holds it: its own state shows (A's photo already arrived there).
  env.mac.view = {
    session: chairSession(s => {
      s.shots[1].photo = { photo_id: 300, revision: 1, ratio: 1, preview: 'k0' };
      s.current = { kind: 'shot', container_id: C };
    }),
    rev: 12,
  };
  await env.socket().text({ type: 'session', session_id: 7, rev: 12 });
  await advance(0);
  expect(incoming('01 · Front')).toBe(false);
  expect(current()).toBe('03 · Container 3');
});

test('cr15_c12b_a_refused_choice_the_capture_carries_shows_no_notice', async () => {
  const env = await start();
  env.mac.answer(CURRENT, 409, { error: { code: 'shot_filled', message: 'shot_filled' } });
  env.mac.hold();
  await tapDock(X.c);
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: C }]);
  await shoot();
  expect(captures(env)[0].shot).toEqual({ container_id: C });
  await env.mac.releaseOne(CURRENT);
  await advance(0);
  expect(screen.queryByText('That shot already has a photo')).toBeNull();
  expect(incoming('03 · Container 3')).toBe(true);
});

// ---- CR15·C13: the tap time ----

test('cr15_c13a_the_tap_time_is_in_the_macs_clock', async () => {
  const env = await start();
  // The socket's clock sample: sent at t, answered 100 ms later with the Mac's t + 300 → offset 300 − 50 = 250 (CK2).
  const request = env.socket().sent.map(text => JSON.parse(text)).filter(m => m.type === 'clock').at(-1);
  const t = request.t as number;
  vi.setSystemTime(t + 100);
  await env.socket().text({ type: 'clock', t, mac_ms: t + 300 });
  env.mac.hold();
  fireEvent.pointerDown(shutter(), { pointerId: 3 });
  // The press (the shutter's release) at 5 000 on the phone's clock. SF6 sends the request in the same instant, so the
  // phone's wait is 0 here (the plan's 12 ms needs a wait this lane no longer has).
  vi.setSystemTime(5_000);
  fireEvent.pointerUp(shutter(), { pointerId: 3 });
  await advance(0);
  expect(captures(env)[0].tapped_at).toBe(5_250);
  expect(captures(env)[0].wait_ms).toBe(0);
});

test('cr15_c13b_no_offset_yet_sends_no_tap_time', async () => {
  const env = await start();
  env.mac.hold();
  await shoot();
  expect(captures(env)[0].tapped_at).toBeNull();
  const wait = captures(env)[0].wait_ms as number;
  expect(typeof wait).toBe('number');
  expect(wait).toBeGreaterThanOrEqual(0);
});
