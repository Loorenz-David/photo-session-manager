// CR31·U1 (`plans/CR31_phone_reads_one_client.md` rows CR31·C1–C4; `master_plan_corrections.md` §5 QC9 (a)–(d), QC1,
// QC4, QC5, SY3): the phone's own query client. The fixture session (helpers `chairSession`): shots in shooting order
// B (final 02, photo 201), A (01, empty, current), C (03, empty); extra 202; condition 203. Dock tile keys `p<photo>` /
// `s<shot>`; the Preview's picture is centred at (195, 305).
import { act, cleanup, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import type { PhoneSession, PhoneSessionView } from '../api';
import { phoneClient, pk, resetPhoneClient } from '../query';
import { advance, chairSession, lift, mountPhone, type PhoneEnv, phoneEnv, press, settle, slide, startPhone, TOKEN } from './helpers';

const dock = () => screen.getByTestId('dock');
const keys = () => Array.from(dock().querySelectorAll<HTMLElement>('[data-dock-k]')).map(tile => tile.dataset.dockK);
const reads = (env: PhoneEnv) => env.mac.gets('/session').length;
const kept = () => phoneClient().getQueryData<PhoneSessionView>(pk.session());
const shown = () => phoneClient().getQueryData<PhoneSession>(pk.shown());
const toast = () => screen.getByTestId('toast').textContent;
/** The chair session with one more Condition photo, `photo_id`. */
const withCondition = (photo_id: number) => chairSession(s => {
  s.condition.push({ photo_id, revision: 1, ratio: 1, preview: 'k0' });
  s.counts.condition += 1;
});

/** A started phone whose shown and kept view is `session` at `rev`. */
async function startAt(env: PhoneEnv, rev: number, session: PhoneSession = chairSession()): Promise<void> {
  await startPhone(env, session);
  env.mac.view = { session, rev };
  await env.socket().text({ type: 'session', session_id: session.id, rev });
  await advance(0);
  expect(kept()?.rev).toBe(rev);
}

/** `GET /session` answers held one by one; the test answers each in the order it chooses. */
function heldReads(env: PhoneEnv): ((body: unknown) => Promise<void>)[] {
  const waiting: ((body: unknown) => Promise<void>)[] = [];
  vi.stubGlobal('fetch', async (input: RequestInfo | URL, init?: RequestInit) => {
    if (String(input).endsWith('/session')) {
      env.mac.requests.push({ method: 'GET', path: String(input), authorization: null, request: null, body: undefined });
      return new Promise<Response>(resolve => {
        waiting.push(async body => {
          await act(async () => {
            resolve({ status: 200, ok: true, json: async () => body } as Response);
            await settle();
          });
        });
      });
    }
    return env.mac.fetch(input, init);
  });
  return waiting;
}

/** One finger up from the Preview picture's centre: the previewed photo to Condition. */
function swipeUp(): void {
  const viewport = screen.getByTestId('preview-viewport');
  press(viewport, 195, 305);
  slide(viewport, 195, 185);
  lift(viewport, 195, 185);
}

// ---- CR31·C1: the session view kept by revision ----

test('cr31_c1a_a_session_message_reads_once_and_the_newer_view_is_shown_and_kept', async () => {
  const env = phoneEnv();
  await startAt(env, 10);
  const before = reads(env);
  env.mac.view = { session: withCondition(204), rev: 11 };
  await env.socket().text({ type: 'session', session_id: 7, rev: 11 });
  await advance(0);
  expect(reads(env)).toBe(before + 1);
  expect(keys()).toContain('p204');
  expect(kept()?.rev).toBe(11);
  expect(kept()?.session?.condition.map(photo => photo.photo_id)).toEqual([203, 204]);
});

test('cr31_c1b_an_older_answer_arriving_last_never_replaces_the_newer_view', async () => {
  const env = phoneEnv();
  window.localStorage.setItem('psm.phone.token', TOKEN);
  const answers = heldReads(env);
  await mountPhone();
  await env.socket().accept();
  // The first load's read and the socket open's read are both in flight.
  expect(answers).toHaveLength(2);
  await answers[1]({ session: withCondition(204), rev: 11 });
  await answers[0]({ session: chairSession(), rev: 10 });
  await advance(400);
  expect(keys()).toContain('p204');
  expect(kept()?.rev).toBe(11);
  expect(kept()?.session?.condition.map(photo => photo.photo_id)).toEqual([203, 204]);
});

// ---- CR31·C2: a socket open starts over ----

test('cr31_c2a_after_a_relaunched_mac_its_lower_revision_is_shown_and_kept', async () => {
  const env = phoneEnv();
  await startAt(env, 50);
  env.mac.hello = { ...env.mac.hello, boot: 'another-start-0001' };
  env.mac.view = { session: withCondition(205), rev: 3 };
  await env.socket().drop();
  await advance(500);
  await env.socket().accept();
  await advance(0);
  expect(keys()).toContain('p205');
  expect(kept()?.rev).toBe(3);
  expect(kept()?.session?.condition.map(photo => photo.photo_id)).toEqual([203, 205]);
});

test('cr31_c2b_after_a_reconnect_to_the_same_mac_one_read_and_the_view_unchanged', async () => {
  const env = phoneEnv();
  await startAt(env, 50);
  const shownBefore = keys();
  const before = reads(env);
  await env.socket().drop();
  await advance(500);
  await env.socket().accept();
  await advance(0);
  expect(reads(env)).toBe(before + 1);
  expect(keys()).toEqual(shownBefore);
  expect(kept()?.rev).toBe(50);
});

// ---- CR31·C3: the shown result in the client ----

test('cr31_c3a_a_pending_classify_is_in_the_shown_session_before_the_answer', async () => {
  const env = phoneEnv();
  await startPhone(env);
  press(dock(), 44, 742);
  lift(dock(), 44, 742);
  await advance(0);
  env.mac.hold();
  swipeUp();
  await advance(0);
  expect(env.mac.allPosts()).toEqual([['/photos/201/classify', { session_id: 7, to: 'condition' }]]);
  // The Mac has not answered: the client's shown session has 201 in Condition, and so does the screen.
  expect(shown()?.condition.map(photo => photo.photo_id)).toEqual([203, 201]);
  expect(shown()?.shots[0].photo).toBeNull();
  expect(keys()).toEqual(['s12', 's11', 's13', 'p202', 'free', 'p203', 'p201']);
});

test('cr31_c3b_a_refusal_rolls_back_only_its_action_in_the_shown_session', async () => {
  const env = phoneEnv();
  await startPhone(env);
  env.mac.answer('POST /api/phone/v1/photos/201/classify', 400, { error: { code: 'invalid_value', message: 'invalid_value' } });
  press(dock(), 44, 742);
  lift(dock(), 44, 742);
  await advance(0);
  env.mac.hold();
  // P1 = 201 to Condition; the Preview moves on to 202; P2 = 202 to Condition.
  swipeUp();
  await advance(0);
  swipeUp();
  await advance(0);
  expect(shown()?.condition.map(photo => photo.photo_id)).toEqual([203, 201, 202]);
  const toasts: string[] = [];
  const observer = new MutationObserver(() => toasts.push(toast() ?? ''));
  observer.observe(screen.getByTestId('toast'), { subtree: true, childList: true, characterData: true });
  await env.mac.releaseOne('POST /api/phone/v1/photos/201/classify');
  observer.disconnect();
  expect(shown()?.condition.map(photo => photo.photo_id)).toEqual([203, 202]);
  expect(shown()?.shots[0].photo?.photo_id).toBe(201);
  expect(toast()).toBe('That move is not possible');
  expect(toasts.filter(text => text === 'That move is not possible')).toHaveLength(1);
  expect(env.mac.allPosts()).toEqual([
    ['/photos/201/classify', { session_id: 7, to: 'condition' }],
    ['/photos/202/classify', { session_id: 7, to: 'condition' }],
  ]);
});

// ---- CR31·C4: offline, and a page load ----

test('cr31_c4a_a_read_goes_out_while_the_phone_reports_offline', async () => {
  const env = phoneEnv();
  await startAt(env, 11);
  const before = reads(env);
  await act(async () => {
    window.dispatchEvent(new Event('offline'));
    await settle();
  });
  env.mac.view = { session: withCondition(206), rev: 12 };
  await env.socket().text({ type: 'session', session_id: 7, rev: 12 });
  await advance(0);
  expect(reads(env)).toBe(before + 1);
  expect(keys()).toContain('p206');
  await act(async () => {
    window.dispatchEvent(new Event('online'));
    await settle();
  });
});

test('cr31_c4b_a_page_load_forgets_and_reads_the_session_as_before', async () => {
  const env = phoneEnv();
  await startAt(env, 20);
  // A reload: the page and its client start over.
  cleanup();
  resetPhoneClient();
  expect(kept()).toBeUndefined();
  env.mac.requests.length = 0;
  env.mac.hold();
  await mountPhone();
  await env.socket().accept();
  // The first `GET /session` is out and unanswered: the connecting overlay of today, no dock.
  expect(reads(env)).toBeGreaterThanOrEqual(1);
  expect(screen.getByTestId('connecting').style.opacity).toBe('1');
  expect(screen.queryByTestId('dock')).toBeNull();
  await env.mac.release();
  await advance(400);
  expect(screen.getByTestId('dock')).not.toBeNull();
  expect(screen.queryByTestId('connecting')).toBeNull();
});
