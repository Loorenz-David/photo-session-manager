// CR7·U1 — the simplified view (master_plan_corrections §5 SV; book 10J LV-D22 (1)): rows CR7·C1–C3.
// The fixture session (helpers): the current shot is A (`shots[1]`), 1:1, a 390 × 390 viewport at (0, 110).
import { act, fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, chairSession, frameBytes, lift, type PhoneEnv, phoneEnv, press, slide, startPhone } from './helpers';

const viewport = () => screen.getByTestId('viewport');
const pill = () => screen.queryByTestId('mode-pill')?.textContent ?? null;
const lastDemand = (env: PhoneEnv) => env.socket().demands().at(-1)!;
const camera = (over: object) => ({ type: 'camera', status: 'connected', live: 'live', reason: null, exposure: null, ...over });
const row = () => within(screen.getByTestId('item-drawer')).getByTestId('simple-view-row');
const pressed = () => within(row()).getAllByRole('button').filter(button => button.getAttribute('aria-pressed') === 'true').map(button => button.textContent);

async function click(element: Element): Promise<void> {
  act(() => {
    fireEvent.click(element);
  });
  await advance(0);
}
async function openMenu(): Promise<void> {
  await click(screen.getByRole('button', { name: 'Item' }));
}
/** A phone that kept the simplified view on, started on `session`. */
async function simplePhone(session: PhoneSession = chairSession(), before: () => void = () => undefined): Promise<PhoneEnv> {
  const env = phoneEnv();
  window.localStorage.setItem('psm.phone.simpleView', 'on');
  before();
  await startPhone(env, session);
  return env;
}
/** Slide up 55 px from (195, 405) and let go: live is locked. */
function lock(): void {
  press(viewport(), 195, 405);
  slide(viewport(), 197, 390);
  slide(viewport(), 195, 350);
  lift(viewport(), 195, 350);
}
function tap(x: number, y: number): void {
  press(viewport(), x, y);
  lift(viewport(), x, y);
}

// ---- CR7·C1: the setting ----

test('cr7_c1a_the_item_drawer_switches_the_simplified_view_and_keeps_it', async () => {
  const env = phoneEnv();
  await startPhone(env);
  await openMenu();
  expect(within(screen.getByTestId('item-drawer')).getByRole('group', { name: 'Simplified view' })).toBe(row());
  expect(pressed()).toEqual(['Off']);
  expect(pill()).toBe('TEMPLATE');

  await click(within(row()).getByRole('button', { name: 'On' }));
  expect(window.localStorage.getItem('psm.phone.simpleView')).toBe('on');
  expect(pressed()).toEqual(['On']);
  expect(screen.queryByTestId('mode-pill')).toBeNull();

  await click(within(row()).getByRole('button', { name: 'Off' }));
  expect(window.localStorage.getItem('psm.phone.simpleView')).toBe('off');
  expect(pressed()).toEqual(['Off']);
  expect(pill()).toBe('TEMPLATE');
});

test('cr7_c1b_a_stored_on_is_the_simplified_view_at_start', async () => {
  await simplePhone();
  expect(screen.queryByTestId('mode-pill')).toBeNull();
  await openMenu();
  expect(pressed()).toEqual(['On']);
});

test('cr7_c1c_any_other_stored_value_is_off', async () => {
  const env = phoneEnv();
  window.localStorage.setItem('psm.phone.simpleView', 'true');
  await startPhone(env);
  expect(pill()).toBe('TEMPLATE');
  await openMenu();
  expect(pressed()).toEqual(['Off']);
});

// ---- CR7·C2: what goes ----

test('cr7_c2a_no_mode_pill_exposure_or_af_chip_while_locked_and_focused', async () => {
  const env = await simplePhone();
  env.mac.answer('POST /api/phone/v1/focus', 200, { focus_id: 'f1' });
  await env.socket().text(camera({ exposure: { shutter: '1/125', aperture: 'f/8', iso: 'ISO 100' } }));
  lock();
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
  tap(195, 305);
  await advance(260);
  await env.socket().text({ type: 'focus', focus_id: 'f1', outcome: 'focused', reason: null });
  expect(screen.queryByTestId('mode-pill')).toBeNull();
  expect(screen.queryByText('1/125 · f/8 · ISO 100')).toBeNull();
  expect(screen.queryByTestId('af-chip')).toBeNull();
  expect(screen.queryByRole('button', { name: 'Clear focus' })).toBeNull();
  // Invariant SV: the template layer's own label is text on the picture too.
  expect(screen.queryByText('TEMPLATE · FRONT')).toBeNull();
  expect(screen.getByTestId('live-layer').style.opacity).toBe('1');
});

test('cr7_c2b_a_split_shot_keeps_its_line_and_the_guides_but_not_its_labels', async () => {
  const env = await simplePhone(chairSession(s => {
    s.shots[1].split = true;
    s.shots[1].ratio = 2;
  }), () => window.localStorage.setItem('psm.phone.liveGuides', 'thirds'));
  press(viewport(), 195, 305);
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
  expect(screen.getByTestId('live-layer').style.opacity).toBe('1');
  expect(screen.getByTestId('split-line')).toBeTruthy();
  expect(screen.getByTestId('live-guides').getAttribute('data-guides')).toBe('thirds');
  expect(screen.queryByText('Left · 1:1')).toBeNull();
  expect(screen.queryByText('Right · 1:1')).toBeNull();
  expect(screen.queryByTestId('mode-pill')).toBeNull();
});

test('cr7_c2c_free_shot_shows_live_without_its_label', async () => {
  const env = await simplePhone(chairSession(s => {
    s.current = { kind: 'free' };
  }));
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
  expect(screen.queryByTestId('mode-pill')).toBeNull();
  expect(screen.queryByText('FREE SHOT · LIVE')).toBeNull();
  expect(screen.getByTestId('live-layer').style.opacity).toBe('1');
});

// ---- CR7·C3: what stays ----

test('cr7_c3a_the_overlay_bar_shows_only_its_percentage_while_sliding', async () => {
  await simplePhone();
  press(viewport(), 100, 300);
  slide(viewport(), 120, 303);
  expect(screen.getByTestId('overlay-bar').textContent).toBe('42%');
  lift(viewport(), 120, 303);
  expect(screen.queryByTestId('overlay-bar')).toBeNull();
});

test('cr7_c3b_the_camera_notice_shows_only_while_it_lasts', async () => {
  const env = await simplePhone();
  await env.socket().text(camera({ status: 'busy' }));
  press(viewport(), 195, 305);
  expect(screen.getByTestId('camera-notice').textContent).toBe('Camera busy');
  await env.socket().text(camera({}));
  expect(screen.queryByTestId('camera-notice')).toBeNull();
});

test('cr7_c3c_the_focus_point_shows_until_the_camera_reports_focus', async () => {
  const env = await simplePhone();
  let asked = 0;
  env.mac.answers.set('POST /api/phone/v1/focus', () => ({ status: 200, body: { focus_id: `f${++asked}` } }));
  const reticle = () => screen.queryByTestId('reticle');
  lock();
  tap(195, 305);
  await advance(260);
  expect([reticle()!.style.left, reticle()!.style.top]).toEqual(['50%', '50%']);
  await env.socket().text({ type: 'focus', focus_id: 'f1', outcome: 'focused', reason: null });
  expect(reticle()).toBeNull();

  tap(100, 300);
  await advance(260);
  // (100, 300 − 110) of the 390 px viewport.
  expect(reticle()!.style.left).toBe(`${(100 / 390) * 100}%`);
  expect(reticle()!.style.top).toBe(`${(190 / 390) * 100}%`);
  expect(env.mac.posts('/focus')).toHaveLength(2);
  await env.socket().text({ type: 'focus', focus_id: 'f2', outcome: 'focused', reason: null });
  expect(reticle()).toBeNull();
});

test('cr7_c3d_the_previews_hold_shows_no_pill_and_only_the_percentage', async () => {
  await simplePhone();
  // Tile "02 · Back" (photo 201) in the dock opens the Preview.
  press(screen.getByTestId('dock'), 44, 730);
  lift(screen.getByTestId('dock'), 44, 730);
  await advance(0);
  expect(screen.getByTestId('preview').getAttribute('aria-label')).toContain('02');
  const previewViewport = screen.getByTestId('preview-viewport');
  press(previewViewport, 100, 305);
  await advance(200);
  expect(screen.getByTestId('preview-photo').style.opacity).toBe('0.35');
  expect(screen.queryByTestId('preview-pill')).toBeNull();
  slide(previewViewport, 120, 305);
  expect(within(previewViewport).getByTestId('overlay-bar').textContent).toMatch(/^\d{1,3}%$/);
});
