// CR12·U2 (`plans/CR12_fewer_trips_and_fixes.md`; `master_plan_corrections.md` §5 SY3, SY4): rows
// CR12·C7–C10. The fixture session (helpers): shots in shooting order B (final 02, "Back"), A (01,
// "Front", current), C (03, "Container 3"); B is made empty here where a row taps it. Dock tile
// centres, x: "02" 44 · "01" 108 · "03" 172; y 742.
import { act, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import type { PhoneSession } from '../api';
import { advance, B, C, chairSession, lift, mountPhone, type PhoneEnv, phoneEnv, press, settle, startPhone, TOKEN } from './helpers';

const dock = () => screen.getByTestId('dock');
/** The label of the dock's current tile. */
const currentTile = () => dock().querySelector('[aria-current="true"]')?.getAttribute('aria-label') ?? null;
const reads = (env: PhoneEnv) => env.mac.gets('/session').length;
function tapB(): void {
  press(dock(), 44, 742);
  lift(dock(), 44, 742);
}
const at = (container_id: number) => (s: PhoneSession) => {
  s.current = { kind: 'shot', container_id };
};
/** B empty (the shot the person taps), A current. */
const emptyB = (change: (s: PhoneSession) => void = () => undefined) => chairSession(s => {
  s.shots[0].photo = null;
  change(s);
});
/** A started phone whose shown view has `rev` 9. */
async function startAt9(env: PhoneEnv, session: PhoneSession = chairSession()): Promise<void> {
  await startPhone(env, session);
  env.mac.view = { session, rev: 9 };
  await env.socket().text({ type: 'session', session_id: session.id, rev: 9 });
  env.mac.view = { session };
}
async function message(env: PhoneEnv, rev: number): Promise<void> {
  await env.socket().text({ type: 'session', session_id: 7, rev });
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

// ---- CR12·C7: a view never replaced by an older one ----

test('cr12_c7a_an_older_read_answered_last_does_not_replace_the_newer_view', async () => {
  const env = phoneEnv();
  window.localStorage.setItem('psm.phone.token', TOKEN);
  const answers = heldReads(env);
  await mountPhone();
  await env.socket().accept();
  // The first load's read and the socket open's read are both in flight.
  expect(answers).toHaveLength(2);
  await answers[1]({ session: chairSession(at(C)), rev: 9 });
  await answers[0]({ session: chairSession(at(B)), rev: 7 });
  await advance(400);
  expect(currentTile()).toBe('03 · Container 3');
});

test('cr12_c7b_after_a_reconnect_a_lower_revision_is_applied', async () => {
  const env = phoneEnv();
  await startAt9(env, chairSession(at(C)));
  expect(currentTile()).toBe('03 · Container 3');
  env.mac.view = { session: emptyB(at(B)), rev: 3 };
  await env.socket().drop();
  await advance(500);
  await env.socket().accept();
  await advance(0);
  expect(currentTile()).toBe('02 · Back');
});

test('cr12_c7c_a_view_without_rev_is_applied', async () => {
  const env = phoneEnv();
  await startAt9(env, chairSession(at(C)));
  env.mac.view = { session: emptyB(at(B)) };
  await message(env, 10);
  expect(currentTile()).toBe('02 · Back');
});

// ---- CR12·C8: one read for several messages; none for the phone's own actions ----

test('cr12_c8a_messages_already_shown_start_no_read', async () => {
  const env = phoneEnv();
  await startAt9(env);
  const before = reads(env);
  await message(env, 8);
  await message(env, 9);
  await advance(0);
  expect(reads(env)).toBe(before);
});

test('cr12_c8b_a_burst_during_a_read_costs_one_more_read', async () => {
  const env = phoneEnv();
  await startAt9(env);
  const before = reads(env);
  // The read the burst's first message starts answers `rev` 11; any later one the Mac's 13.
  let answered = 0;
  env.mac.answers.set('GET /api/phone/v1/session', () => {
    answered += 1;
    return { status: 200, body: { session: chairSession(), rev: answered === 1 ? 11 : 13 } };
  });
  env.mac.hold();
  await message(env, 10);
  await message(env, 11);
  await message(env, 12);
  await message(env, 13);
  await env.mac.release();
  await advance(0);
  expect(reads(env) - before).toBe(2);
});

test('cr12_c8c_messages_during_an_action_start_no_read_when_the_answer_carries_them', async () => {
  const env = phoneEnv();
  await startAt9(env, emptyB());
  const before = reads(env);
  env.mac.answer('POST /api/phone/v1/current', 200, { ok: true, rev: 11, session: emptyB(at(B)) });
  env.mac.hold();
  tapB();
  await advance(0);
  await message(env, 10);
  await message(env, 11);
  await env.mac.release();
  await advance(0);
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: B }]);
  expect(reads(env)).toBe(before);
});

test('cr12_c8d_an_answer_older_than_a_message_costs_one_read', async () => {
  const env = phoneEnv();
  await startAt9(env, emptyB());
  const before = reads(env);
  env.mac.answer('POST /api/phone/v1/current', 200, { ok: true, rev: 10, session: emptyB(at(B)) });
  env.mac.hold();
  tapB();
  await advance(0);
  await message(env, 10);
  await message(env, 11);
  env.mac.view = { session: emptyB(at(B)), rev: 11 };
  await env.mac.release();
  await advance(0);
  expect(reads(env) - before).toBe(1);
});

test('cr12_c8e_an_answer_without_a_session_costs_one_read', async () => {
  const env = phoneEnv();
  await startAt9(env, emptyB());
  const before = reads(env);
  env.mac.view = { session: emptyB(at(B)) };
  tapB();
  await advance(0);
  expect(env.mac.posts('/current')).toEqual([{ session_id: 7, container_id: B }]);
  expect(reads(env) - before).toBe(1);
});

// ---- CR12·C9: the answer is applied ----

test('cr12_c9a_the_answers_session_shows_without_a_read', async () => {
  const env = phoneEnv();
  await startAt9(env, emptyB());
  expect(currentTile()).toBe('01 · Front');
  const before = reads(env);
  env.mac.answer('POST /api/phone/v1/current', 200, { ok: true, rev: 10, session: emptyB(at(B)) });
  tapB();
  await advance(0);
  expect(currentTile()).toBe('02 · Back');
  expect(reads(env)).toBe(before);
});

// ---- CR12·C10: the example's URL carries its version ----

test('cr12_c10a_the_example_url_carries_its_version', async () => {
  const env = phoneEnv();
  // A (current) has `example_version` "ex1"; C has none.
  await startPhone(env, chairSession(s => {
    s.shots[1].example_version = 'ex1';
  }));
  const layer = () => screen.getByTestId('template-layer').querySelector('img')!.getAttribute('src')!;
  expect(layer().endsWith('&v=ex1')).toBe(true);
  await startOther(env);
  expect(layer()).not.toContain('&v=');
});

/** The Mac made C (no `example_version`) current. */
async function startOther(env: PhoneEnv): Promise<void> {
  env.mac.view = { session: chairSession(s => {
    s.shots[1].example_version = 'ex1';
    s.current = { kind: 'shot', container_id: C };
  }) };
  await message(env, 50);
}
