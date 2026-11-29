// CR7·U3 — the phone shows a template shot's moved crop (master_plan_corrections §5 FP4; book 10G §3 "Frame
// position", A10): rows CR7·C10. The current shot (A, `shots[1]`) is 1:1 with zoom 20; the viewport is 390 × 390
// at (0, 110), the live frame 1024 × 680.
import { cleanup, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, chairSession, frameBytes, lift, type PhoneEnv, phoneEnv, press, slide, startPhone } from './helpers';

const viewport = () => screen.getByTestId('viewport');
const lastDemand = (env: PhoneEnv) => env.socket().demands().at(-1)!;
const at = (frame_position: { x: number; y: number }) => chairSession((s: PhoneSession) => {
  s.shots[1].zoom = 20;
  s.shots[1].frame_position = frame_position;
});
const templateImage = () => screen.getByTestId('template-layer').querySelector('img') as HTMLImageElement;
const live = () => screen.getByTestId('live-layer');

async function heldOn(session: PhoneSession): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, session);
  press(viewport(), 195, 305);
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
  return env;
}

test('cr7_c10a_the_template_and_live_pictures_are_cut_to_the_moved_crop', async () => {
  await heldOn(at({ x: 0, y: 100 }));
  expect(live().style.opacity).toBe('1');
  expect([templateImage().style.transform, templateImage().style.transformOrigin]).toEqual(['scale(1.25)', '0% 100%']);
  expect([live().style.transform, live().style.transformOrigin]).toEqual(['scale(1.25)', '0% 100%']);
  cleanup();
  await heldOn(at({ x: 50, y: 50 }));
  expect(templateImage().style.transformOrigin).toBe('50% 50%');
  expect(live().style.transformOrigin).toBe('50% 50%');
});

test('cr7_c10b_a_tap_to_focus_lands_where_it_was_tapped_in_the_moved_crop', async () => {
  const env = phoneEnv();
  await startPhone(env, at({ x: 0, y: 100 }));
  // Slide up 55 px and let go: live is locked.
  press(viewport(), 195, 405);
  slide(viewport(), 197, 390);
  slide(viewport(), 195, 350);
  lift(viewport(), 195, 350);
  await env.socket().binary(frameBytes({ seq: 1, gen: lastDemand(env).gen }));
  press(viewport(), 195, 305);
  lift(viewport(), 195, 305);
  await advance(260);
  const bodies = env.mac.posts('/focus') as { session_id: number; x: number; y: number }[];
  expect(bodies).toHaveLength(1);
  // About (0, 390): (156, 234) of the viewport; the 1024 × 680 frame covers it 587.3 px wide.
  expect(bodies[0].x).toBeCloseTo(0.43359, 4);
  expect(bodies[0].y).toBeCloseTo(0.6, 4);
  const reticle = screen.getByTestId('reticle');
  expect([reticle.style.left, reticle.style.top]).toEqual(['50%', '50%']);
});
