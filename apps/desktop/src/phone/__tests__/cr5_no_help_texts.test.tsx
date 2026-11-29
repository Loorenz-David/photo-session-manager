// CR5·U2 — no help texts over the live preview (master_plan_corrections §5 NH1): rows CR5·C8, C9.
import { cleanup, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, chairSession, lift, phoneEnv, press, slide, sortSession, startPhone } from './helpers';

const viewport = () => screen.getByTestId('viewport');
const notice = () => screen.queryByTestId('camera-notice')?.textContent ?? null;
const camera = (over: object) => ({ type: 'camera', status: 'connected', live: 'live', reason: null, exposure: null, ...over });
const HINTS = [
  'Hold for live · slide up to lock · slide sideways for overlay',
  'Tap to focus · double-tap to unlock',
  'No template · each capture adds a condition image',
  'No template · each capture adds an extra image',
];
const free = (session: PhoneSession) => {
  session.current = { kind: 'free' };
};

function noHint(state: string): void {
  expect(screen.queryByTestId('hint'), state).toBeNull();
  for (const text of HINTS) expect(document.body.textContent, `${state}: ${text}`).not.toContain(text);
}
/** A phone on `session` with the camera connected and live. */
async function connectedPhone(session: PhoneSession): Promise<void> {
  const env = phoneEnv();
  await startPhone(env, session);
  await env.socket().text(camera({}));
}

test('cr5_c8a_the_live_screen_shows_no_hint_line_in_any_state', async () => {
  await connectedPhone(chairSession());
  noHint('on the template');
  press(viewport(), 195, 405);
  noHint('holding');
  slide(viewport(), 197, 390);
  slide(viewport(), 195, 350);
  lift(viewport(), 195, 350);
  expect(screen.getByTestId('mode-pill').textContent).toBe('LIVE · LOCKED');
  noHint('locked');
  cleanup();
  await connectedPhone(chairSession(free));
  noHint('Free shot in a templated session');
  cleanup();
  await connectedPhone(chairSession(session => {
    free(session);
    session.templated = false;
  }));
  noHint('an untemplated session');
});

test('cr5_c8b_the_camera_notice_shows_only_while_it_lasts', async () => {
  let env = phoneEnv();
  await startPhone(env);
  await env.socket().text(camera({ status: 'busy' }));
  press(viewport(), 195, 305);
  expect(notice()).toBe('Camera busy');
  await env.socket().text(camera({}));
  expect(notice()).toBeNull();
  cleanup();
  env = phoneEnv();
  await startPhone(env);
  await env.socket().text(camera({ status: 'disconnected', live: 'off' }));
  press(viewport(), 195, 305);
  expect(notice()).toBe('Camera not connected');
  lift(viewport(), 195, 305);
  await advance(0);
  expect(notice()).toBeNull();
});

test('cr5_c8c_the_notice_takes_none_of_the_pictures_space', async () => {
  const env = phoneEnv();
  await startPhone(env);
  await env.socket().text(camera({}));
  press(viewport(), 195, 305);
  const live = [viewport().style.width, viewport().style.height];
  await env.socket().text(camera({ status: 'busy' }));
  expect(notice()).toBe('Camera busy');
  expect([viewport().style.width, viewport().style.height]).toEqual(live);
  expect(live.every(size => parseFloat(size) > 0)).toBe(true);
});

test('cr5_c9a_the_photo_drawer_has_no_hold_hint', async () => {
  const env = phoneEnv();
  await startPhone(env, sortSession());
  // Shot B's photo (final 02) is the first tile of the strip.
  press(screen.getByTestId('dock'), 44, 742);
  lift(screen.getByTestId('dock'), 44, 742);
  await advance(0);
  within(screen.getByTestId('preview')).getByRole('button', { name: 'Photo details' }).click();
  await advance(0);
  const sheet = within(screen.getByTestId('photo-drawer'));
  expect(sheet.queryByText('Hold to view template · slide sideways for overlay')).toBeNull();
  expect(sheet.getByTestId('ratio-chip').textContent).toBe('1:1');
  expect(sheet.getByRole('button', { name: 'Retake' })).toBeTruthy();
});
