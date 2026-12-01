// CR19·U3 — the phone moves on at the exposure (master_plan_corrections §5 AX2–AX4; book 10J LV-D25 (3)): row CR19·C8.
// Fixture (helpers, as `cr14_quick_picture.test.tsx`): the chair session (shooting order B "02 · Back" with a photo,
// A "01 · Front" empty and current, C "03 · Container 3" empty; the next not taken after Front is Container 3); the
// Mac answers `POST /capture` with `{capture_id: 'c1', rev: 12}`. `URL.createObjectURL` is stubbed (`blob:frame-<n>`).
import { fireEvent, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { A, advance, chairSession, frameBytes, type PhoneEnv, phoneEnv, press, startPhone } from './helpers';

const NOTICE = 'The camera did not take the picture';
const dock = () => screen.getByTestId('dock');
const tile = (label: string) => dock().querySelector(`[aria-label="${label}"]`) as HTMLElement;
const front = () => tile('01 · Front');
const current = () => dock().querySelector('[aria-current="true"]')?.getAttribute('aria-label') ?? null;
const shutter = () => screen.getByRole('button', { name: 'Capture' });
const toast = () => screen.getByTestId('toast');
const sources = (element: Element) => Array.from(element.querySelectorAll('img')).map(img => img.getAttribute('src'));
const over = (element: Element) => element.querySelectorAll('.ph-photo-wait[data-over]').length;
const conditionWaiting = () => dock().querySelectorAll('[data-dock-k^="wcondition"]').length;

const urlStatics = URL as unknown as Record<string, unknown>;
let made = 0;
beforeEach(() => {
  made = 0;
  Object.defineProperty(urlStatics, 'createObjectURL', { configurable: true, writable: true, value: () => `blob:frame-${++made}` });
  Object.defineProperty(urlStatics, 'revokeObjectURL', { configurable: true, writable: true, value: () => undefined });
});
afterEach(() => {
  delete urlStatics.createObjectURL;
  delete urlStatics.revokeObjectURL;
});

async function start(session: PhoneSession = chairSession()): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, session);
  env.mac.requests.length = 0;
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c1', rev: 12 });
  return env;
}
async function liveFrame(env: PhoneEnv): Promise<void> {
  press(screen.getByTestId('viewport'), 195, 305);
  const gen = env.socket().demands().at(-1)!.gen;
  await env.socket().binary(frameBytes({ seq: 1, gen }));
  expect(env.drawImage).toHaveBeenCalledTimes(1);
}
async function shoot(): Promise<void> {
  fireEvent.pointerDown(shutter(), { pointerId: 3 });
  fireEvent.pointerUp(shutter(), { pointerId: 3 });
  await advance(0);
}
/** C8(a): live shown, a frame drawn, one press; the Mac's answer arrives (no camera report yet). */
async function pressed(): Promise<{ env: PhoneEnv; before: string }> {
  const env = await start();
  const before = front().innerHTML;
  await liveFrame(env);
  await advance(400);
  await shoot();
  return { env, before };
}

test('cr19_c8a_the_press_shows_the_frame_and_keeps_the_shot', async () => {
  const { env } = await pressed();
  expect(env.mac.posts('/capture').map(body => (body as { shot: unknown }).shot)).toEqual([{ container_id: A }]);
  expect(sources(front())).toEqual(['blob:frame-1']);
  expect(over(front())).toBe(1);
  expect(current()).toBe('01 · Front');
});

test('cr19_c8b_the_exposure_moves_the_shot_on_at_once', async () => {
  const { env } = await pressed();
  const reads = env.mac.gets('/session').length;
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
  await advance(0);
  expect(current()).toBe('03 · Container 3');
  expect(env.mac.gets('/session')).toHaveLength(reads);
});

test('cr19_c8c_the_camera_did_not_fire', async () => {
  const { env, before } = await pressed();
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'failed' });
  await advance(0);
  expect(front().innerHTML).toBe(before);
  expect(current()).toBe('01 · Front');
  expect(toast().textContent).toBe(NOTICE);
});

test('cr19_c8d_no_report_within_the_bound', async () => {
  const { env, before } = await pressed();
  const reads = env.mac.gets('/session').length;
  await advance(8000);
  expect(front().innerHTML).toBe(before);
  expect(current()).toBe('01 · Front');
  expect(toast().textContent).toBe(NOTICE);
  expect(env.mac.gets('/session')).toHaveLength(reads + 1);
});

test('cr19_c8e_a_second_press_while_taking_names_the_same_shot', async () => {
  const { env } = await pressed();
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c2', rev: 12 });
  await shoot();
  const shots = env.mac.posts('/capture').map(body => (body as { shot: unknown }).shot);
  expect(shots).toEqual([{ container_id: A }, { container_id: A }]);
  expect(current()).toBe('01 · Front');
});

test('cr19_c8f_free_waits_at_condition_and_moves_on_at_the_exposure', async () => {
  const env = await start(chairSession(s => { s.current = { kind: 'free' }; }));
  const waitingBefore = conditionWaiting();
  await shoot();
  expect(conditionWaiting()).toBe(waitingBefore + 1);
  expect(current()).toBe('Free shot');
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
  await advance(0);
  expect(current()).toBe('01 · Front');
});
