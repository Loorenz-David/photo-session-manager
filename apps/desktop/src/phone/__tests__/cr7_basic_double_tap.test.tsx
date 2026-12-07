// CR7·U2 — double-tap back to basic (master_plan_corrections §5 DT; book 10J LV-D22 (2)): rows CR7·C4, C5.
// The viewport is 390 × 390 at (0, 110) (shot ratio 1.0); the overlay starts at 35 %.
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { advance, frameBytes, lift, type PhoneEnv, phoneEnv, press, slide, startPhone } from './helpers';

const viewport = () => screen.getByTestId('viewport');
const opacity = () => screen.getByTestId('template-layer').style.opacity;
const lastDemand = (env: PhoneEnv) => env.socket().demands().at(-1)!;
const unlockBuzzes = (env: PhoneEnv) => env.vibrate.mock.calls.filter(call => JSON.stringify(call[0]) === JSON.stringify([20, 30, 20])).length;

function tap(x: number, y: number): void {
  press(viewport(), x, y);
  lift(viewport(), x, y);
}
/** Slide up 55 px from (195, 405) and let go: live is locked. */
function lock(): void {
  press(viewport(), 195, 405);
  slide(viewport(), 197, 390);
  slide(viewport(), 195, 350);
  lift(viewport(), 195, 350);
}
/** Slide sideways 20 px: round(35 + 20 / 390 · 130) = 42 (lv3_c8d). */
function slideTo42(): void {
  press(viewport(), 100, 300);
  slide(viewport(), 120, 303);
  lift(viewport(), 120, 303);
}
/** A press (a hold) and a frame of its demand: the template's opacity is then the overlay's. */
async function held(env: PhoneEnv): Promise<void> {
  press(viewport(), 195, 305);
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
}
async function started(): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env);
  return env;
}

// ---- CR7·C4: a double-tap is basic, locked or not ----

test('cr7_c4a_a_double_tap_while_locked_unlocks_and_resets_the_opacity', async () => {
  const env = await started();
  slideTo42();
  lock();
  tap(195, 305);
  await advance(200);
  tap(215, 305);
  await advance(1000);
  expect(screen.getByTestId('mode-pill').textContent).toBe('TEMPLATE');
  expect(lastDemand(env).live).toBe(false);
  expect(unlockBuzzes(env)).toBe(1);
  expect(env.mac.posts('/focus')).toEqual([]);
  await held(env);
  expect(opacity()).toBe('0.35');
});

test('cr7_c4b_a_double_tap_while_not_locked_shows_the_template_and_resets_the_opacity', async () => {
  const env = await started();
  slideTo42();
  await advance(500);
  tap(195, 305);
  await advance(299);
  tap(244, 305);
  await advance(1000);
  expect(opacity()).toBe('1');
  expect(lastDemand(env).live).toBe(false);
  expect(screen.queryByTestId('lock-control')).toBeNull();
  expect(unlockBuzzes(env)).toBe(1);
  await held(env);
  expect(opacity()).toBe('0.35');
});

// ---- CR7·C5: what is not a double-tap ----

test('cr7_c5a_a_single_unlocked_tap_does_nothing_new', async () => {
  const env = await started();
  slideTo42();
  await advance(500);
  tap(195, 305);
  await advance(1000);
  await held(env);
  expect(opacity()).toBe('0.42');
  expect(unlockBuzzes(env)).toBe(0);
  expect(env.mac.posts('/focus')).toEqual([]);
});

test('cr7_c5b_300_ms_between_the_releases_is_not_a_double_tap', async () => {
  const env = await started();
  slideTo42();
  await advance(500);
  tap(195, 305);
  await advance(300);
  tap(215, 305);
  await advance(1000);
  await held(env);
  expect(opacity()).toBe('0.42');
  expect(unlockBuzzes(env)).toBe(0);
});

test('cr7_c5c_50_px_apart_is_not_a_double_tap', async () => {
  const env = await started();
  slideTo42();
  await advance(500);
  tap(195, 305);
  await advance(100);
  tap(245, 305);
  await advance(1000);
  await held(env);
  expect(opacity()).toBe('0.42');
  expect(unlockBuzzes(env)).toBe(0);
});

test('cr7_c5d_a_slides_release_is_not_a_tap', async () => {
  const env = await started();
  slideTo42();
  await advance(100);
  tap(120, 303);
  await advance(1000);
  await held(env);
  expect(opacity()).toBe('0.42');
  expect(unlockBuzzes(env)).toBe(0);
});
