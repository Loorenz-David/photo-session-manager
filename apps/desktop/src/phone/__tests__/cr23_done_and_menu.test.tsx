// CR23·U4 — Done and the Menu (master_plan_corrections §5 PS3, PS4, PS7, PS8, §6 v13; book 10J LV-D26 (2)): rows
// CR23·C15–C16. Fixture: as U3 (`hello.features` with "sessions" unless the row says otherwise), shooting the chair
// session (id 7, SKU `PSM-4412`; shots in shooting order B 12, A 11, C 13). "One shot left": B and A have photos, C is
// current and empty. "Every shot taken": C has a photo too and the current shot is Free. The Mac answers
// `POST /capture` with `{capture_id: 'c1', rev: 12}`; "exposed" is the camera's `capture` report for it.
import { fireEvent, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, C, chairSession, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions'];
const API = '/api/phone/v1';
const image = (photo_id: number) => ({ photo_id, revision: 1, ratio: 1, preview: 'k0' });
const oneLeft = (change: (session: PhoneSession) => void = () => undefined) => chairSession(session => {
  session.item.sku = 'PSM-4412';
  session.shots[1].photo = image(204);
  session.current = { kind: 'shot', container_id: C };
  session.counts = { main: 3, condition: 1 };
  change(session);
});
const allTaken = (change: (session: PhoneSession) => void = () => undefined) => oneLeft(session => {
  session.shots[2].photo = image(205);
  session.current = { kind: 'free' };
  session.counts = { main: 4, condition: 1 };
  change(session);
});

const next = () => screen.getByTestId('next');
const label = () => next().parentElement!.querySelector('.ph-next-label')!.textContent;
const shutter = () => screen.getByRole('button', { name: 'Capture' });
const controls = () => Array.from(document.querySelector('.ph-controls')!.children).map(child => child.className);
const toast = () => screen.getByTestId('toast').textContent;
const drawer = () => screen.getByTestId('item-drawer');

const urlStatics = URL as unknown as Record<string, unknown>;
beforeEach(() => {
  Object.defineProperty(urlStatics, 'createObjectURL', { configurable: true, writable: true, value: () => 'blob:frame' });
  Object.defineProperty(urlStatics, 'revokeObjectURL', { configurable: true, writable: true, value: () => undefined });
});
afterEach(() => {
  delete urlStatics.createObjectURL;
  delete urlStatics.revokeObjectURL;
});

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
async function shoot(): Promise<void> {
  fireEvent.pointerDown(shutter(), { pointerId: 3 });
  fireEvent.pointerUp(shutter(), { pointerId: 3 });
  await advance(0);
}
async function exposed(env: PhoneEnv): Promise<void> {
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
}
/** A paired phone with the `sessions` feature (or `features`), on `session`; what happened before is forgotten. */
async function start(session: PhoneSession, features: string[] = FEATURES): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features };
  env.mac.answer('GET /api/phone/v1/sessions?page=1', 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c1', rev: 12 });
  await startPhone(env, session);
  env.mac.requests.length = 0;
  return env;
}
const finishes = (env: PhoneEnv) => env.mac.requests.filter(request => request.method === 'POST' && request.path === `${API}/session/finish`);

// ---- C15: the control bar ----

test('cr23_c15a_done_on_the_same_button_after_the_last_exposure', async () => {
  const env = await start(oneLeft());
  const button = next();
  const className = button.className;
  const style = button.getAttribute('style');
  const before = controls();
  expect(button.getAttribute('aria-label')).toBe('Free shot');
  await shoot();
  // The capture is being taken (no report yet): not Done.
  expect(next().getAttribute('aria-label')).toBe('Free shot');
  env.mac.view = { session: allTaken() };
  await exposed(env);
  expect(next()).toBe(button);
  expect(button.className).toBe(className);
  expect(button.getAttribute('style')).toBe(style);
  expect(button.getAttribute('aria-label')).toBe('Done');
  expect(label()).toBe('Done');
  expect(controls()).toEqual(before);
});

test('cr23_c15b_a_shot_not_taken_is_not_done', async () => {
  await start(oneLeft());
  // As today: the last shot not taken is current; the step after it is Free shot.
  expect(next().getAttribute('aria-label')).toBe('Free shot');
  expect(label()).toBe('Free shot');
});

test('cr23_c15c_a_session_without_a_template_is_never_done', async () => {
  await start(chairSession(session => {
    session.templated = false;
    session.shots = [];
    session.current = null;
  }));
  expect(next().getAttribute('aria-label')).not.toBe('Done');
  expect(screen.queryByText('Done')).toBeNull();
});

test('cr23_c15d_an_older_mac_shows_no_done', async () => {
  await start(allTaken(), FEATURES.filter(feature => feature !== 'sessions'));
  // As today: every shot taken, the current shot is Free and the step is off.
  expect(next().getAttribute('aria-label')).toBe('Next shot');
  expect(next().style.opacity).toBe('0.3');
  expect(screen.queryByText('Done')).toBeNull();
});

// ---- C16: Done, the Menu ----

test('cr23_c16a_done_finishes_and_opens_the_sessions_screen_focused', async () => {
  const env = await start(allTaken());
  expect(label()).toBe('Done');
  env.mac.hold();
  await click(next());
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(document.activeElement).toBe(screen.getByPlaceholderText('SKU, title or barcode'));
  expect(finishes(env).map(request => request.body)).toEqual([{ session_id: 7 }]);
  expect(finishes(env)[0].request).toMatch(/^[0-9a-z]{8}-\d+$/);
});

test('cr23_c16b_the_menu_starts_with_arranged_next_then_sessions', async () => {
  const env = await start(oneLeft());
  await click(screen.getByRole('button', { name: 'Item' }));
  const names = within(drawer()).getAllByRole('button').map(button => button.getAttribute('aria-label') ?? button.textContent).filter(name => name !== 'Close');
  expect(names.slice(0, 3)).toEqual(['Arranged — next', 'Sessions', 'Off']);
  env.mac.hold();
  await click(within(drawer()).getByRole('button', { name: 'Arranged — next' }));
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(env.mac.posts('/session/finish')).toEqual([{ session_id: 7 }]);
  expect(env.mac.posts('/session/leave')).toEqual([]);
});

test('cr23_c16b_the_menus_sessions_leaves', async () => {
  const env = await start(oneLeft());
  await click(screen.getByRole('button', { name: 'Item' }));
  env.mac.hold();
  await click(within(drawer()).getByRole('button', { name: 'Sessions' }));
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(env.mac.posts('/session/leave')).toEqual([{ session_id: 7 }]);
  expect(env.mac.posts('/session/finish')).toEqual([]);
});

test('cr23_c16c_a_refused_finish_shows_what_the_mac_says', async () => {
  const env = await start(allTaken());
  env.mac.answer(`POST ${API}/session/finish`, 409, { error: { code: 'session_changed', message: 'changed' } });
  env.mac.view = { session: chairSession(session => {
    session.id = 8;
    session.item.sku = 'PSM-4413';
  }) };
  await click(next());
  await advance(0);
  expect(toast()).toBe('Session changed on the Mac');
  expect(screen.queryByTestId('sessions-screen')).toBeNull();
  expect(screen.getByRole('button', { name: 'Sessions' }).textContent).toBe('‹ PSM-4413');
});

test('cr23_c16d_finish_waits_for_the_captures_exposure', async () => {
  const env = await start(allTaken());
  await shoot();
  expect(env.mac.posts('/capture')).toHaveLength(1);
  expect(label()).toBe('Done');
  await click(next());
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(finishes(env)).toHaveLength(0);
  await exposed(env);
  expect(finishes(env).map(request => request.body)).toEqual([{ session_id: 7 }]);
});
