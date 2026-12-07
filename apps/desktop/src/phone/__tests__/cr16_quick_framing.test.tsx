// CR16·U2 — the phone frames on the quick picture of a shot on its way (master_plan_corrections §5 QF7, PL2 v9; book
// 10J LV-D24 (4) "framing opens on the quick picture at once, on the phone"): rows CR16·C8–C10.
// Fixture Q (helpers `waitingSession`): shot A ("01 · Front") on its way too, with the Mac's quick picture of exposure
// 51 (`v` "q1", revision 0, the default 1:1 framing of the 1024 × 680 live frame); the current shot is Free. Dock
// centres x: "02" 44 · "01" 108 · "03" 172; y 742. The editor's stage is 390 × 520: a 1:1 frame box is 342 px, so a
// 34.2 px pan moves the rect left by a tenth of its width.
import { screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { composedLayout } from '@/features/compose/composed';
import type { PhoneComposition, PhoneSession, QuickRef } from '../api';
import { advance, chairSession, lift, type PhoneEnv, phoneEnv, press, slide, startPhone, TOKEN, waitingSession } from './helpers';

const X_A = 44 + 64;
const X_FREE = 300;
const Y = 742;
const FRAME = { w: 1024, h: 680 };
/** The default 1:1 framing of the live frame: `680 / 1024 = 0.6640625` wide, centred. */
const START = { kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: { x: 0.16796875, y: 0, w: 0.6640625, h: 1 } };
/** A framing saved earlier (C10): 1:1, 0.4 high, at (0.3, 0.1). */
const SAVED = { ...START, rect: { x: 0.3, y: 0.1, w: 0.4 * 680 / 1024, h: 0.4 } };
const TENTH = START.rect.w / 10;
const SAVE = 'POST /api/phone/v1/exposures/51/composition';

const composition = (values: typeof START): PhoneComposition => ({ ...values, rect: { ...values.rect }, frame: { ...FRAME }, state: 'ok' });
const quick = (revision = 0, values = START): QuickRef => ({ exposure_id: 51, v: 'q1', revision, composition: composition(values) });
/** Fixture Q: A on its way with `ref` (or none). */
const quickSession = (ref: QuickRef | null = quick()) => waitingSession(s => {
  s.default_shape = '1:1';
  s.current = { kind: 'free' };
  s.shots[1].incoming = true;
  s.shots[1].quick = ref;
});

const dock = () => screen.getByTestId('dock');
const editor = () => screen.queryByTestId('reframe-editor');
const stage = () => screen.getByTestId('reframe-stage');
const toast = () => screen.getByTestId('toast').textContent;

async function start(session: PhoneSession = quickSession()): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, session);
  env.mac.requests.length = 0;
  return env;
}
async function tap(x: number): Promise<void> {
  press(dock(), x, Y);
  lift(dock(), x, Y);
  await advance(0);
}
async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
/** One finger 34.2 px to the right in the editor: the rect moves left by a tenth of its width. */
function pan(): void {
  press(stage(), 195, 260);
  slide(stage(), 229.2, 260);
  lift(stage(), 229.2, 260);
}
const done = () => click(within(editor()!).getByRole('button', { name: 'Done' }));
/** Reframe on A's quick picture: a pan, then Done. */
async function reframeA(): Promise<void> {
  await tap(X_A);
  expect(editor()).not.toBeNull();
  pan();
  await done();
}
type Body = { session_id: number; revision: number; values: typeof START };
const bodies = (env: PhoneEnv) => env.mac.allPosts().filter(([path]) => path === '/exposures/51/composition').map(([, body]) => body as Body);
const close = (a: number, b: number) => Math.abs(a - b) < 1e-6;

// ---- CR16·C8: a tap on a waiting tile opens Reframe on its quick picture (QF7) ----

test('cr16_c8a_a_tap_on_a_shot_on_its_way_opens_reframe_on_its_quick_picture', async () => {
  const env = await start();
  await tap(X_A);
  expect(editor()).not.toBeNull();
  const picture = screen.getByTestId('reframe-picture').querySelector('img')!;
  expect(picture.getAttribute('src')).toBe(`/api/phone/v1/exposures/51/quick?pair=${TOKEN}&v=q1`);
  expect(env.mac.allPosts()).toEqual([]);
  expect(screen.queryByTestId('preview')).toBeNull();
});

test('cr16_c8b_without_a_quick_picture_a_tap_opens_nothing', async () => {
  const env = await start(quickSession(null));
  await tap(X_A);
  expect(editor()).toBeNull();
  expect(screen.queryByTestId('preview')).toBeNull();
  expect(env.mac.allPosts()).toEqual([]);
});

// ---- CR16·C9: Done before the photo, re-aimed, refused (QF7, PL2 v9, PL5) ----

test('cr16_c9a_done_shows_the_framing_at_once_and_saves_it_on_the_exposure', async () => {
  const env = await start();
  env.mac.hold();
  await reframeA();
  expect(editor()).toBeNull();
  expect(toast()).toBe('Framing saved');
  // At once (the Mac has not answered): A's quick picture holds the new framing at revision 1 — Reframe opens on it
  // and a second Done builds on it.
  await reframeA();
  await env.mac.release();
  await advance(0);
  const sent = bodies(env);
  expect(sent).toHaveLength(2);
  expect([sent[0].session_id, sent[0].revision, sent[1].revision]).toEqual([7, 0, 1]);
  expect(close(sent[0].values.rect.x, START.rect.x - TENTH)).toBe(true);
  expect(close(sent[1].values.rect.x, START.rect.x - 2 * TENTH)).toBe(true);
});

test('cr16_c9b_a_photo_that_arrives_before_the_send_shows_the_framing_and_the_save_still_goes_to_the_exposure', async () => {
  // Fixture Q on the chair session (C empty): an action ahead of Done is in flight (Free chosen, its answer held).
  const env = await start(chairSession(s => {
    s.default_shape = '1:1';
    s.current = { kind: 'shot', container_id: 13 };
    s.shots[1].incoming = true;
    s.shots[1].quick = quick();
  }));
  env.mac.hold();
  await tap(X_FREE);
  expect(env.mac.allPosts().map(([path]) => path)).toEqual(['/current']);
  await reframeA();
  expect(bodies(env)).toEqual([]);
  // The Mac's view: A holds photo 9 of exposure 51 at revision 4 (its quick picture, the start framing). It reaches
  // the phone with the answer to the action in flight (SY3: no read starts while an action is out).
  const arrived = chairSession(s => {
    s.default_shape = '1:1';
    s.current = { kind: 'free' };
    s.shots[1].photo = { photo_id: 9, revision: 4, ratio: 1, preview: 'p9', composition: composition(START), quick: true, exposure_id: 51 };
    s.counts.main = 3;
  });
  env.mac.view = { session: arrived, rev: 8 };
  env.mac.answer('POST /api/phone/v1/current', 200, { ok: true, rev: 8, session: arrived });
  await env.mac.releaseOne('POST /api/phone/v1/current');
  // At once: photo 9 shows the new framing (predicted on the photo, QF4 (d)).
  const moved = { ...START, rect: { ...START.rect, x: START.rect.x - TENTH } };
  const frame = within(dock().querySelector('[aria-label="01 · Front"]') as HTMLElement).getByTestId('composed-frame');
  expect(Number.parseFloat(frame.style.left)).toBeCloseTo(Number.parseFloat(composedLayout(moved, FRAME).frame.left), 4);
  // Its revision is 5: a Reset then Done on photo 9 carries it.
  await tap(X_A);
  await click(within(screen.getByTestId('preview')).getByRole('button', { name: 'Photo details' }));
  await click(within(screen.getByTestId('photo-drawer')).getByRole('button', { name: 'Reframe' }));
  await click(within(editor()!).getByRole('button', { name: 'Reset' }));
  await done();
  await env.mac.release();
  await advance(0);
  await env.mac.release();
  await advance(0);
  const posts = env.mac.allPosts();
  const quickSave = posts.find(([path]) => path === '/exposures/51/composition');
  expect(quickSave?.[1]).toMatchObject({ session_id: 7, revision: 0 });
  expect(close((quickSave![1] as Body).values.rect.x, START.rect.x - TENTH)).toBe(true);
  expect(posts.filter(([path]) => path === '/photos/9/composition/reset')).toEqual([['/photos/9/composition/reset', { session_id: 7, revision: 5 }]]);
});

test('cr16_c9c_a_refused_framing_comes_back_with_the_macs_framing_and_says_so', async () => {
  const env = await start();
  env.mac.answer(SAVE, 409, { error: { code: 'composition_changed', message: 'composition_changed' } });
  await reframeA();
  await advance(0);
  expect(toast()).toBe('Framing changed on the Mac. Open Reframe again.');
  // A's quick picture is the Mac's again: Reframe opens on revision 0 and the start framing.
  env.mac.answers.delete(SAVE);
  env.mac.requests.length = 0;
  await reframeA();
  await advance(0);
  const sent = bodies(env);
  expect(sent.map(body => body.revision)).toEqual([0]);
  expect(close(sent[0].values.rect.x, START.rect.x - TENTH)).toBe(true);
});

// ---- CR16·C10: Reset on the quick picture (QF4, PH12) ----

test('cr16_c10a_reset_then_done_asks_the_mac_for_its_reset_and_shows_the_default_framing', async () => {
  const env = await start(quickSession(quick(1, SAVED)));
  env.mac.hold();
  await tap(X_A);
  await click(within(editor()!).getByRole('button', { name: 'Reset' }));
  await done();
  expect(env.mac.allPosts()).toEqual([['/exposures/51/composition/reset', { session_id: 7, revision: 1 }]]);
  // At once: the default framing at revision 2 (a pan from it, then Done, builds on it).
  await reframeA();
  await env.mac.release();
  await advance(0);
  const sent = bodies(env);
  expect(sent.map(body => body.revision)).toEqual([2]);
  expect(close(sent[0].values.rect.x, START.rect.x - TENTH)).toBe(true);
  expect(sent[0].values.rect.w).toBeCloseTo(START.rect.w, 6);
});
