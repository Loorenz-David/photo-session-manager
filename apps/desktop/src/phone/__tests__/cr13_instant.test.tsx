// CR13·U3 — instant actions on the phone (master_plan_corrections §5 PL1, PL4–PL6, §6 v8; book 10J LV-D23 (1), (2)):
// rows CR13·C7–C14. The fixture session (helpers `chairSession`): shots in shooting order B (final 02, "Back", photo
// 201), A (01, "Front", empty, current), C (03, empty); extra 202 (Main 04); condition 203 (C1). Tile centres x:
// "02" 44 · "01" 108 · "03" 172 · "04" 236 · Free 300 · "C1" 383 (· "C2" 447 in `sortSession`); y 742. The Preview's
// picture is 390 × 390 in a 390 × 610 stage: centre (195, 305). "Held" = the Mac has not answered yet (`FakeMac.hold`).
// The plan's "B" (an empty shot to tap) is C here, the last empty shot in shooting order of this fixture.
import { screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { composedLayout } from '@/features/compose/composed';
import { exampleUrl } from '../api';
import { resetValues } from '../reframe';
import {
  A, advance, C, chairSession, composed45Session, composedSession, K_FRAME, lift, type PhoneEnv, phoneEnv, press, slide, sortSession, startPhone, TOKEN,
} from './helpers';

const X = { b: 44, a: 108, c: 172, extra: 236, free: 300, c1: 383 };
const Y = 742;
const CURRENT = 'POST /api/phone/v1/current';
const dock = () => screen.getByTestId('dock');
const keys = (within_: HTMLElement = dock()) => Array.from(within_.querySelectorAll<HTMLElement>('[data-dock-k]')).map(tile => tile.dataset.dockK);
/** The live screen's current tile (the one the dock outlines). */
const current = () => dock().querySelector<HTMLElement>('[aria-current="true"]')?.dataset.dockK ?? null;
const toast = () => screen.getByTestId('toast').textContent;
const rows = () => Object.fromEntries(Array.from(screen.getByTestId('item-drawer').querySelectorAll('.ph-row'))
  .map(row => [row.querySelector('dt')!.textContent, row.querySelector('dd')!.textContent]));
const preview = () => screen.queryByTestId('preview');
const kicker = () => preview()?.getAttribute('aria-label') ?? null;
const viewport = () => screen.getByTestId('preview-viewport');
const editor = () => screen.queryByTestId('reframe-editor');
const composedLeft = () => within(screen.getByTestId('preview-photo')).getByTestId('composed-frame').style.left;
const image = (photo_id: number) => ({ photo_id, revision: 1, ratio: 1, preview: 'k0' });
const refusal = (env: PhoneEnv, key: string, status: number, code: string) => env.mac.answer(key, status, { error: { code, message: code } });

function tap(x: number, on: HTMLElement = dock()): void {
  press(on, x, Y);
  lift(on, x, Y);
}
/** One finger from the Preview picture's centre to `(dx, dy)` away and off. */
function swipe(dx: number, dy: number): void {
  press(viewport(), 195, 305);
  slide(viewport(), 195 + dx, 305 + dy);
  lift(viewport(), 195 + dx, 305 + dy);
}
async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
/** A paired phone on `session`; what happened before is forgotten. */
async function start(session = chairSession(), env = phoneEnv()): Promise<PhoneEnv> {
  await startPhone(env, session);
  env.mac.requests.length = 0;
  env.vibrate.mockClear();
  return env;
}
/** The Preview of the photo under `x` is open. */
async function open(x: number): Promise<void> {
  tap(x);
  await advance(0);
  expect(preview()).not.toBeNull();
}
/** The photo drawer of the open Preview. */
async function details() {
  await click(within(preview()!).getByRole('button', { name: 'Photo details' }));
  return within(screen.getByTestId('photo-drawer'));
}

// ---- CR13·C7: every reader shows the action at once ----

test('cr13_c7a_the_dock_the_next_button_and_the_item_drawer_show_the_chosen_shot_before_the_answer', async () => {
  const env = await start();
  expect(current()).toBe('s11');
  env.mac.hold();
  tap(X.c);
  await advance(0);
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: C }]);
  // The Mac has not answered.
  expect(current()).toBe('s13');
  expect(screen.getByTestId('next').getAttribute('aria-label')).toBe('Free shot');
  expect(rows()['Current shot']).toBe('03/03 · 1:1');
  expect(rows()['Angle']).toBe('Container 3');
});

test('cr13_c7b_the_template_layer_and_the_viewport_show_the_chosen_shot_before_the_answer', async () => {
  const env = await start(chairSession(s => {
    s.shots[2].ratio = 0.8;
  }));
  const layer = () => screen.getByTestId('template-layer').querySelector('img')!.getAttribute('src');
  const ratio = () => parseFloat(screen.getByTestId('viewport').style.width) / parseFloat(screen.getByTestId('viewport').style.height);
  expect(layer()).toBe(exampleUrl(TOKEN, A));
  expect(ratio()).toBeCloseTo(1, 6);
  env.mac.hold();
  tap(X.c);
  await advance(0);
  expect(layer()).toBe(exampleUrl(TOKEN, C));
  expect(ratio()).toBeCloseTo(0.8, 6);
});

test('cr13_c7c_a_swipe_to_condition_shows_in_the_strip_the_current_shot_and_the_counts_before_the_answer', async () => {
  const env = await start();
  expect(rows()['Images']).toBe('2 main · 1 condition');
  await open(X.b);
  env.mac.hold();
  swipe(0, -120);
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/photos/201/classify', { session_id: 7, to: 'condition' }]]);
  // Before the answer: 201 is the last Condition image, its shot B is empty and current.
  const strip = screen.getByTestId('preview-strip');
  expect(keys(strip)).toEqual(['s12', 's11', 's13', 'p202', 'free', 'p203', 'p201']);
  expect(current()).toBe('s12');
  expect(rows()['Images']).toBe('1 main · 2 condition');
});

// ---- CR13·C8: choose and Next go out at once, with their id ----

test('cr13_c8a_a_tapped_shot_is_current_at_once_and_its_answer_costs_no_read', async () => {
  const env = await start();
  const reads = env.mac.gets('/session').length;
  env.mac.answer(CURRENT, 200, { ok: true, rev: 5, session: chairSession(s => {
    s.current = { kind: 'shot', container_id: C };
  }) });
  env.mac.hold();
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  const sent = env.mac.requests.filter(r => r.method === 'POST');
  expect(sent.map(r => [r.path, r.body])).toEqual([['/api/phone/v1/current', { session_id: 7, container_id: C }]]);
  expect(sent[0].request).toMatch(/^[a-z0-9]{8}-[1-9][0-9]*$/);
  await env.mac.release();
  expect(current()).toBe('s13');
  expect(env.mac.gets('/session')).toHaveLength(reads);
});

test('cr13_c8b_next_makes_its_shot_current_at_once', async () => {
  const env = await start();
  env.mac.hold();
  await click(screen.getByTestId('next'));
  expect(current()).toBe('s13');
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: C }]);
});

// ---- CR13·C9: retake ----

/** The chair session with a photo (204) in shot A and C current. */
const filledA = () => chairSession(s => {
  s.shots[1].photo = image(204);
  s.current = { kind: 'shot', container_id: C };
  s.counts.main = 3;
});

test('cr13_c9a_retake_from_the_drawer_closes_the_preview_and_reopens_the_shot_before_the_answer', async () => {
  const env = await start(filledA());
  await open(X.a);
  const drawer = await details();
  env.mac.hold();
  await click(drawer.getByRole('button', { name: 'Retake' }));
  expect(env.mac.allPosts()).toEqual([['/retake', { session_id: 7, container_id: A }]]);
  expect(preview()).toBeNull();
  expect(keys()).toEqual(['p201', 's11', 's13', 'p202', 'free', 'p203']);
  expect(current()).toBe('s11');
  expect(toast()).toBe('Shot 01 reopened');
});

test('cr13_c9b_retake_by_swipe_shows_the_next_photo_and_the_empty_current_shot_before_the_answer', async () => {
  const env = await start(filledA());
  await open(X.a);
  env.mac.hold();
  swipe(-120, 0);
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/retake', { session_id: 7, container_id: A }]]);
  expect(kicker()).toBe('IMAGE 04 · EXTRA');
  expect(keys(screen.getByTestId('preview-strip'))).toEqual(['p201', 's11', 's13', 'p202', 'free', 'p203']);
  expect(current()).toBe('s11');
});

// ---- CR13·C10: the current shot moves on as the Mac's would; delete ----

test('cr13_c10a_a_drop_onto_the_empty_current_shot_moves_the_current_shot_on', async () => {
  const env = await start(sortSession(), phoneEnv({ stage: { width: 800, height: 610 } }));
  expect(rows()['Images']).toBe('2 main · 2 condition');
  env.mac.hold();
  press(dock(), X.extra, Y);
  await advance(400);
  slide(dock(), X.a, Y);
  lift(dock(), X.a, Y);
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/photos/202/move', { session_id: 7, target: { kind: 'container', container_id: A } }]]);
  // Before the answer: A shows 202, and the current shot is the next one not taken after A (CS1 `resolve`): C.
  expect(keys()).toEqual(['p201', 'p202', 's13', 'free', 'p203', 'p207']);
  expect(current()).toBe('s13');
  expect(rows()['Images']).toBe('2 main · 2 condition');
});

test('cr13_c10b_a_deleted_extra_is_gone_and_counted_before_the_answer', async () => {
  const env = await start();
  await open(X.extra);
  env.mac.hold();
  swipe(-120, 0);
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/photos/202/delete', { session_id: 7 }]]);
  expect(keys()).toEqual(['p201', 's11', 's13', 'free', 'p203']);
  expect(rows()['Images']).toBe('1 main · 1 condition');
});

// ---- CR13·C11: reframe Done and Reset ----

async function openEditor(session = composedSession()): Promise<PhoneEnv> {
  const env = await start(session);
  await open(X.b);
  await click((await details()).getByRole('button', { name: 'Reframe' }));
  expect(editor()).not.toBeNull();
  env.mac.requests.length = 0;
  return env;
}

test('cr13_c11a_done_closes_the_editor_and_the_preview_draws_the_new_framing_before_the_answer', async () => {
  const env = await openEditor();
  const stage = screen.getByTestId('reframe-stage');
  press(stage, 195, 260);
  slide(stage, 229.2, 260);
  lift(stage, 229.2, 260);
  env.mac.hold();
  await click(within(editor()!).getByRole('button', { name: 'Done' }));
  const posts = env.mac.allPosts();
  expect(posts.map(([path]) => path)).toEqual(['/photos/201/composition']);
  const sent = (posts[0][1] as { values: Parameters<typeof composedLayout>[0] }).values;
  expect(editor()).toBeNull();
  expect(composedLeft()).toBe(composedLayout(sent, K_FRAME).frame.left);
  expect(composedLeft()).not.toBe(composedLayout(composedSession().shots[0].photo!.composition!, K_FRAME).frame.left);
});

test('cr13_c11b_reset_then_done_draws_the_default_framing_before_the_answer', async () => {
  const env = await openEditor(composed45Session());
  await click(within(editor()!).getByRole('button', { name: 'Reset' }));
  env.mac.hold();
  await click(within(editor()!).getByRole('button', { name: 'Done' }));
  expect(env.mac.allPosts().map(([path]) => path)).toEqual(['/photos/201/composition/reset']);
  expect(editor()).toBeNull();
  const reset = resetValues(K_FRAME, '1:1');
  expect(composedLeft()).toBe(composedLayout(reset, K_FRAME).frame.left);
  expect(composedLeft()).not.toBe(composedLayout(composed45Session().shots[0].photo!.composition!, K_FRAME).frame.left);
});

// ---- CR13·C12: a refusal undoes its action and what was stacked on it, with a notice ----

test('cr13_c12a_a_refusal_undoes_only_its_action', async () => {
  const env = await start();
  refusal(env, CURRENT, 409, 'shot_filled');
  env.mac.hold();
  tap(X.c);
  await advance(0);
  await open(X.c1);
  swipe(120, 0);
  await advance(0);
  // Both shown, one sent (one at a time).
  expect(current()).toBe('s13');
  expect(keys()).toEqual(['p201', 's11', 's13', 'p202', 'p203', 'free']);
  expect(env.mac.allPosts()).toEqual([['/current', { session_id: 7, container_id: C }]]);
  await env.mac.releaseOne(CURRENT);
  expect(current()).toBe('s11');
  expect(keys()).toEqual(['p201', 's11', 's13', 'p202', 'p203', 'free']);
  expect(env.mac.allPosts()).toEqual([['/current', { session_id: 7, container_id: C }], ['/photos/203/classify', { session_id: 7, to: 'main' }]]);
  expect(toast()).toBe('That shot already has a photo');
});

test('cr13_c12b_what_was_stacked_on_a_refused_action_leaves_unsent', async () => {
  // While an action is pending nothing lifts (PL1), so the action stacked on the swipe is a tap of the shot it emptied.
  const env = await start();
  refusal(env, 'POST /api/phone/v1/photos/201/classify', 400, 'invalid_value');
  await open(X.b);
  env.mac.hold();
  swipe(0, -120);
  await advance(0);
  // Free in the Preview's strip: Free is current and the Preview closes; then B, empty now, in the dock.
  tap(X.free, screen.getByTestId('preview-strip'));
  await advance(0);
  expect(preview()).toBeNull();
  tap(X.b);
  await advance(0);
  // Shown: 201 in Condition, B empty and current again (chosen after Free).
  expect(keys()).toEqual(['s12', 's11', 's13', 'p202', 'free', 'p203', 'p201']);
  expect(current()).toBe('s12');
  await env.mac.releaseOne('POST /api/phone/v1/photos/201/classify');
  // The swipe is refused: 201 is back in B; choosing B (now filled) left unsent; choosing Free stays.
  expect(keys()).toEqual(['p201', 's11', 's13', 'p202', 'free', 'p203']);
  expect(current()).toBe('free');
  await env.mac.release();
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: null }]);
  expect(toast()).toBe('That move is not possible');
});

test('cr13_c12c_each_refusal_code_has_its_notice', async () => {
  const env = await start();
  const notices: [number, string, string][] = [
    [409, 'session_changed', 'Session changed on the Mac'],
    [409, 'shot_filled', 'That shot already has a photo'],
    [409, 'not_in_template', 'That shot changed on the Mac'],
    [409, 'no_template', 'This session has no template'],
    [404, 'not_found', 'That photo is no longer in the session'],
    [400, 'invalid_value', 'That move is not possible'],
    [409, 'frame_unknown', "The photo's picture is not ready yet"],
    [409, 'composition_changed', 'Framing changed on the Mac. Open Reframe again.'],
    [400, 'composition_invalid', 'That framing could not be saved.'],
    [409, 'camera_not_connected', 'Camera not connected'],
    [409, 'nothing_to_shift', 'That did not work. Try again.'],
  ];
  for (const [status, code, notice] of notices) {
    refusal(env, CURRENT, status, code);
    tap(X.c);
    await advance(0);
    expect(current(), code).toBe('s11');
    expect(toast(), code).toBe(notice);
  }
  env.mac.answers.set(CURRENT, { status: 500, body: undefined });
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s11');
  expect(toast()).toBe('That did not work. Try again.');
  expect(env.mac.posts('/current')).toHaveLength(notices.length + 1);
});

// ---- CR13·C13: the shown action outlives older views ----

const currentC = () => chairSession(s => {
  s.current = { kind: 'shot', container_id: C };
});

test('cr13_c13a_an_older_view_after_the_answer_does_not_bring_the_shot_back', async () => {
  const env = await start();
  env.mac.answer(CURRENT, 200, { ok: true, rev: 10, session: currentC() });
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  // A read answered with an older view of the Mac (rev 9, current A).
  env.mac.view = { session: chairSession(), rev: 9 };
  await env.socket().text({ type: 'session', session_id: 7 });
  expect(env.mac.gets('/session').length).toBeGreaterThan(0);
  expect(current()).toBe('s13');
});

test('cr13_c13b_the_macs_view_before_it_includes_the_action_keeps_the_action_shown', async () => {
  // A `session` message while an action is in flight starts no read (SY3 (2)): the read is started first.
  const env = await start();
  env.mac.hold();
  env.mac.view = { session: chairSession(), rev: 9 };
  await env.socket().text({ type: 'session', session_id: 7, rev: 9 });
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  await env.mac.releaseOne('GET /api/phone/v1/session');
  // The Mac's view (rev 9, current A) does not include the action yet: C stays.
  expect(current()).toBe('s13');
  env.mac.answer(CURRENT, 200, { ok: true, rev: 10, session: currentC() });
  await env.mac.releaseOne(CURRENT);
  expect(current()).toBe('s13');
  // Nothing is pending any more: the next view (rev 11) shows the Mac's current shot alone.
  await env.mac.release();
  env.mac.view = { session: chairSession(), rev: 11 };
  await env.socket().text({ type: 'session', session_id: 7, rev: 11 });
  expect(current()).toBe('s11');
});

// ---- CR13·C14: no answer ----

test('cr13_c14a_an_action_without_an_http_answer_is_sent_again_with_its_id_when_the_socket_opens', async () => {
  const env = await start();
  env.mac.reject(CURRENT);
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  // The Mac will have acted on it by the time the phone reads again.
  env.mac.view = { session: currentC() };
  await env.socket().drop();
  expect(current()).toBe('s13');
  await advance(500);
  await env.socket().accept();
  const sent = env.mac.requests.filter(r => r.method === 'POST' && r.path === '/api/phone/v1/current');
  expect(sent.map(r => r.body)).toEqual([{ session_id: 7, container_id: C }, { session_id: 7, container_id: C }]);
  expect(sent[0].request).not.toBeNull();
  expect(sent[1].request).toBe(sent[0].request);
  expect(current()).toBe('s13');
});

test('cr13_c14b_an_action_unanswered_for_8_s_leaves_with_one_read_and_no_notice', async () => {
  const env = await start();
  env.mac.hold();
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  await advance(7999);
  expect(current()).toBe('s13');
  expect(env.mac.gets('/session')).toHaveLength(0);
  await advance(1);
  expect(current()).toBe('s11');
  expect(env.mac.gets('/session')).toHaveLength(1);
  expect(toast()).toBe('');
});

test('cr13_c14c_after_the_mac_relaunched_an_unanswered_action_is_not_sent_again', async () => {
  const env = await start();
  env.mac.reject(CURRENT);
  tap(X.c);
  await advance(0);
  expect(current()).toBe('s13');
  await env.socket().drop();
  env.mac.hello = { ...env.mac.hello, boot: '0123456789abcdef' };
  await advance(500);
  await env.socket().accept();
  expect(env.mac.posts('/current')).toHaveLength(1);
  expect(current()).toBe('s11');
});
