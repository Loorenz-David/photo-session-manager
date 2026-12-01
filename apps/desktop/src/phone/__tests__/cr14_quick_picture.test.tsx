// CR14·U3 — the phone shows the quick picture, frames on it, and its shutter shows its own last frame and moves on
// at once (master_plan_corrections §5 QP3–QP5, QP7, QP8; book 10J LV-D23 (3)): rows CR14·C10–C13.
// Fixtures (helpers): the chair session (shots in shooting order B "02 · Back" with photo 201, A "01 · Front" empty
// and current, C "03 · Container 3" empty), `waitingSession` (a shot on its way to C), `composedSession` (201 composed).
// `URL.createObjectURL` / `revokeObjectURL` are not in jsdom: stubbed here (`blob:frame-<n>`, revocations recorded).
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readFileSync } from 'node:fs';
import { fireEvent, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import {
  advance, chairSession, composedSession, frameBytes, lift, type PhoneEnv, phoneEnv, press, slide, startPhone, TOKEN, waitingSession,
} from './helpers';

const X_B = 44;
const Y = 742;
const dock = () => screen.getByTestId('dock');
const strip = () => screen.getByTestId('preview-strip');
const tile = (label: string, within_: HTMLElement = dock()) => within_.querySelector(`[aria-label="${label}"]`) as HTMLElement;
const front = () => tile('01 · Front');
const current = () => dock().querySelector('[aria-current="true"]')?.getAttribute('aria-label') ?? null;
const shutter = () => screen.getByRole('button', { name: 'Capture' });
const toast = () => screen.getByTestId('toast');
const quickSrc = (exposure: number, v: string) => `/api/phone/v1/exposures/${exposure}/quick?pair=${TOKEN}&v=${v}`;
const sources = (element: Element) => Array.from(element.querySelectorAll('img')).map(img => img.getAttribute('src'));
const over = (element: Element) => element.querySelectorAll('.ph-photo-wait[data-over]').length;
const waits = (element: Element) => element.querySelectorAll('.ph-photo-wait').length;

// ---- the object URLs ----
let made = 0;
let revoked: string[] = [];
const urlStatics = URL as unknown as Record<string, unknown>;
beforeEach(() => {
  made = 0;
  revoked = [];
  Object.defineProperty(urlStatics, 'createObjectURL', { configurable: true, writable: true, value: () => `blob:frame-${++made}` });
  Object.defineProperty(urlStatics, 'revokeObjectURL', { configurable: true, writable: true, value: (url: string) => { revoked.push(url); } });
});
afterEach(() => {
  delete urlStatics.createObjectURL;
  delete urlStatics.revokeObjectURL;
});

async function start(session: PhoneSession = chairSession()): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, session);
  env.mac.requests.length = 0;
  return env;
}
async function tapDock(x: number): Promise<void> {
  press(dock(), x, Y);
  lift(dock(), x, Y);
  await advance(0);
}
/** Holds for live and lets one frame of that demand be drawn. */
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
/** C11(a): current A, live shown, a frame drawn, the shutter pressed within 1 000 ms; the capture's answer held. */
async function shotWithLive(): Promise<PhoneEnv> {
  const env = await start();
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c1' });
  await liveFrame(env);
  await advance(400);
  env.mac.hold();
  await shoot();
  return env;
}
/** The Mac applies a view with its revision, announced on the socket. */
async function macView(env: PhoneEnv, session: PhoneSession, rev: number): Promise<void> {
  env.mac.view = { session, rev };
  await env.socket().text({ type: 'session', session_id: session.id, rev });
}

// ---- CR14·C10: the dock and the Preview show the quick picture under the sweep (QP3, QP4, QP8) ----

test('cr14_c10a_a_shot_on_its_way_shows_its_quick_picture_under_the_sweep', async () => {
  await start(waitingSession(s => { s.shots[2].quick = { exposure_id: 51, v: 'q1' }; }));
  const shot = tile('03 · Container 3');
  expect(sources(shot)).toEqual([quickSrc(51, 'q1')]);
  expect(over(shot)).toBe(1);
  expect(waits(shot)).toBe(1);
  // The same in the Preview's strip (one `Dock` serves both, SW1).
  await tapDock(X_B);
  const inStrip = tile('03 · Container 3', strip());
  expect(sources(inStrip)).toEqual([quickSrc(51, 'q1')]);
  expect(over(inStrip)).toBe(1);
});

const onQuick = (quick: boolean, preview: string) => chairSession(s => {
  s.shots[0].photo = { photo_id: 201, revision: 1, ratio: 1, preview, quick };
});
/** The `<img>`s of photo 201 in the dock tile and the Preview picture. */
const pictures = () => [tile('02 · Back').querySelector('img')!, screen.getByTestId('preview-photo') as HTMLImageElement];

test('cr14_c10b_a_photo_on_its_quick_picture_keeps_the_sweep_after_it_loads', async () => {
  await start(onQuick(true, 'p1'));
  await tapDock(X_B);
  for (const img of pictures()) fireEvent.load(img);
  await advance(0);
  expect(over(tile('02 · Back'))).toBe(1);
  expect(over(screen.getByTestId('preview-zoom'))).toBe(1);
});

test('cr14_c10c_capture_ones_preview_ends_the_sweep_once_loaded', async () => {
  const env = await start(onQuick(true, 'p1'));
  await tapDock(X_B);
  for (const img of pictures()) fireEvent.load(img);
  await macView(env, onQuick(false, 'p2'), 5);
  for (const img of pictures()) {
    expect(img.getAttribute('src')).toContain('v=p2');
    fireEvent.load(img);
  }
  await advance(0);
  expect(waits(tile('02 · Back'))).toBe(0);
  expect(waits(screen.getByTestId('preview-zoom'))).toBe(0);
});

// ---- CR14·C11: the shutter's own frame and the advance (QP7) ----

// CR19 AX2 (declared change of behaviour; was "moves on at once"): the shot shows the phone's own frame at the press
// and stays current until the camera's report.
test('cr14_c11a_the_shutter_shows_the_phones_own_frame_and_stays_until_the_report', async () => {
  const env = await shotWithLive();
  expect(sources(front())).toEqual(['blob:frame-1']);
  expect(over(front())).toBe(1);
  expect(current()).toBe('01 · Front');
  // CR15 SF6: the capture names the shot shown as current (A), with the tap time (no clock offset yet) and its wait.
  expect(env.mac.posts('/capture')).toEqual([{ session_id: 7, shot: { container_id: 11 }, tapped_at: null, wait_ms: 0 }]);
});

test('cr14_c11b_without_a_live_frame_the_shot_shows_the_sweep_alone', async () => {
  const env = await start();
  env.mac.hold();
  await shoot();
  expect(sources(front())).toEqual([]);
  expect(waits(front())).toBe(1);
  expect(over(front())).toBe(0);
  // CR19 AX2 (declared change of behaviour; was Container 3): the current shot stays until the camera's report.
  expect(current()).toBe('01 · Front');
  expect(made).toBe(0);
});

test('cr14_c11c_the_camera_refuses_and_the_shot_comes_back', async () => {
  const env = await start();
  const before = front().innerHTML;
  env.mac.answer('POST /api/phone/v1/capture', 200, { capture_id: 'c1' });
  await liveFrame(env);
  env.mac.hold();
  await shoot();
  expect(sources(front())).toEqual(['blob:frame-1']);
  await env.mac.release();
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'failed' });
  await advance(0);
  expect(front().innerHTML).toBe(before);
  expect(current()).toBe('01 · Front');
  // CR19 AX3 (§6 v11): the notice's new words.
  expect(toast().textContent).toBe('The camera did not take the picture');
});

test('cr14_c11d_the_macs_quick_picture_replaces_the_phones_own_frame_once_loaded', async () => {
  const env = await shotWithLive();
  await env.mac.release();
  await env.socket().text({ type: 'capture', capture_id: 'c1', state: 'exposed', rev: 12 });
  // The Mac's own view of the exposure (rev 12): A on its way with its quick picture; the Mac's current shot is Free.
  await macView(env, chairSession(s => {
    s.shots[1].incoming = true;
    s.shots[1].quick = { exposure_id: 51, v: 'q1' };
    s.current = { kind: 'free' };
  }), 12);
  const img = front().querySelector('img')!;
  expect(img.getAttribute('src')).toBe(quickSrc(51, 'q1'));
  expect(revoked).toEqual([]);
  fireEvent.load(img);
  expect(revoked).toEqual(['blob:frame-1']);
  expect(current()).toBe('Free shot');
});

// ---- CR14·C12: Reframe on the quick picture (QP5) ----

test('cr14_c12a_reframe_works_on_a_photo_showing_its_quick_picture', async () => {
  const env = await start(composedSession(s => { s.shots[0].photo!.quick = true; }));
  await tapDock(X_B);
  (within(screen.getByTestId('preview')).getByRole('button', { name: 'Photo details' }) as HTMLButtonElement).click();
  await advance(0);
  const reframe = within(screen.getByTestId('photo-drawer')).getByRole('button', { name: 'Reframe' }) as HTMLButtonElement;
  expect(reframe.disabled).toBe(false);
  reframe.click();
  await advance(0);
  const stage = screen.getByTestId('reframe-stage');
  press(stage, 195, 260);
  slide(stage, 229.2, 260);
  lift(stage, 229.2, 260);
  (within(screen.getByTestId('reframe-editor')).getByRole('button', { name: 'Done' }) as HTMLButtonElement).click();
  await advance(0);
  expect(env.mac.allPosts().map(post => post[0])).toEqual(['/photos/201/composition']);
});

// ---- CR14·C13: the sweep over a picture (QP8) ----

/** The phone's stylesheet as shipped, without its comments and its `@media` blocks. */
const CSS = (readFileSync('src/phone/phone.css', 'utf8') as string).replace(/\/\*[\s\S]*?\*\//g, '').replace(/@media[^{]*\{(?:[^{}]*\{[^{}]*\})*\s*\}/g, '');
function body(selector: string): string {
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  const bodies: string[] = [];
  for (let match = pattern.exec(CSS); match; match = pattern.exec(CSS)) if (match[1].trim() === selector) bodies.push(match[2]);
  expect(bodies).toHaveLength(1);
  return bodies[0];
}
const declared = (declarations: string, property: string): string | undefined =>
  new RegExp(`(?:^|[;\\s])${property}:\\s*([^;]+);`).exec(declarations)?.[1].trim();

test('cr14_c13a_over_a_picture_the_sweep_has_no_base_and_the_same_band', () => {
  const overRule = body('.ph-photo-wait[data-over]');
  expect(declared(overRule, 'background')).toBe('transparent');
  expect(declared(overRule, 'pointer-events')).toBe('none');
  const band = body('.ph-photo-wait::before');
  expect(declared(band, 'background')).toBe('linear-gradient(100deg, transparent 15%, var(--ph-white) 50%, transparent 85%)');
  expect(declared(band, 'animation')).toBe('ph-photo-sweep 1.4s ease-in-out infinite');
  expect(declared(band, 'pointer-events')).toBe('none');
});
