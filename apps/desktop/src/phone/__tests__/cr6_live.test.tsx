// CR6·U3 — the live picture on the phone (master_plan_corrections §5 PB, CK, LM6a, RV): rows CR6·C10(a) (frames
// paced on the canvas), CR6·C11(c) (each drawn frame's age in the report) and CR6·C12(a)–(b) (a socket shown
// again is probed and replaced when silent).
import { cleanup, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { ClientStatsMessage } from '../stats';
import { advance, chairSession, type FakeSocket, frameBytes, mountPhone, type PhoneEnv, phoneEnv, press, TOKEN } from './helpers';

const parsed = (socket: FakeSocket) => socket.sent.map(text => JSON.parse(text));
const reports = (socket: FakeSocket): ClientStatsMessage[] => parsed(socket).filter(m => m.type === 'client_stats');
const clocks = (socket: FakeSocket): { type: string; t: number }[] => parsed(socket).filter(m => m.type === 'clock');

/** A paired phone whose socket the test accepts now; returns t₀ = the fake clock then. */
async function connected(env: PhoneEnv): Promise<number> {
  env.mac.view = { session: chairSession() };
  window.localStorage.setItem('psm.phone.token', TOKEN);
  await mountPhone();
  await env.socket().accept();
  return Date.now();
}
/** Holds the picture (Live demanded); returns the demand's generation. */
function hold(env: PhoneEnv): number {
  press(screen.getByTestId('viewport'), 195, 305);
  return env.socket().demands().at(-1)!.gen;
}
/** Moves the fake clock to `t`. */
const until = (t: number) => advance(t - Date.now());

// ---- CR6·C10: the canvas shows a clump at its capture spacing ----

test('cr6_c10a_a_burst_of_frames_is_drawn_at_its_capture_spacing', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  const gen = hold(env);
  const K = 1_764_150_000_000;
  await env.socket().binary(frameBytes({ seq: 1, gen, capturedAtMs: K }));
  expect(env.drawImage).toHaveBeenCalledTimes(1);
  await until(t0 + 200);
  for (const seq of [2, 3, 4]) await env.socket().binary(frameBytes({ seq, gen, capturedAtMs: K + 50 * (seq - 1) }));
  expect(env.drawImage).toHaveBeenCalledTimes(2);
  await advance(49);
  expect(env.drawImage).toHaveBeenCalledTimes(2);
  await advance(1);
  expect(env.drawImage).toHaveBeenCalledTimes(3);
  await advance(50);
  expect(env.drawImage).toHaveBeenCalledTimes(4);
});

// ---- CR6·C11(c): the age of each drawn frame, by the Mac's clock ----

test('cr6_c11c_the_report_carries_the_age_of_the_drawn_frames_when_the_clock_is_known', async () => {
  const M = 1_764_150_123_456;
  // Phone A: the Mac answers the clock request sent on open.
  const envA = phoneEnv();
  const a0 = await connected(envA);
  expect(clocks(envA.socket())).toEqual([{ type: 'clock', t: a0 }]);
  await until(a0 + 40);
  await envA.socket().text({ type: 'clock', t: a0, mac_ms: M });
  const genA = hold(envA);
  await until(a0 + 200);
  await envA.socket().binary(frameBytes({ seq: 1, gen: genA, capturedAtMs: M + 100 }));
  await until(a0 + 10_000);
  expect(reports(envA.socket())[0]).toMatchObject({ frames_drawn: 1, age_ms_avg: 80, age_ms_max: 80 });
  cleanup();
  // Phone B: no clock answer, so no age.
  const envB = phoneEnv();
  const b0 = await connected(envB);
  expect(clocks(envB.socket())).toEqual([{ type: 'clock', t: b0 }]);
  const genB = hold(envB);
  await until(b0 + 200);
  await envB.socket().binary(frameBytes({ seq: 1, gen: genB, capturedAtMs: M + 100 }));
  await until(b0 + 10_000);
  expect(reports(envB.socket())[0]).toMatchObject({ frames_drawn: 1, age_ms_avg: null, age_ms_max: null });
});

// ---- CR6·C12: shown again over an open socket ----

test('cr6_c12a_a_socket_that_stays_silent_after_the_probe_is_replaced_at_once', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  const first = env.socket();
  await until(t0 + 1_000);
  await env.setVisibility('hidden');
  await until(t0 + 5_000);
  const before = clocks(first).length;
  await env.setVisibility('visible');
  expect(clocks(first).length).toBe(before + 1);
  expect(clocks(first).at(-1)).toEqual({ type: 'clock', t: t0 + 5_000 });
  await until(t0 + 7_999);
  expect(env.sockets).toHaveLength(1);
  await until(t0 + 8_000);
  expect(env.sockets).toHaveLength(2);
  expect(first.readyState).toBe(3);
  await until(t0 + 8_100);
  await env.socket().accept();
  await until(t0 + 18_100);
  expect(reports(env.socket())[0].reconnects).toEqual([{ code: 4000, reason: 'stale', down_ms: 100 }]);
});

test('cr6_c12b_a_socket_that_answers_the_probe_is_kept', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  await until(t0 + 1_000);
  await env.setVisibility('hidden');
  await until(t0 + 5_000);
  await env.setVisibility('visible');
  await until(t0 + 5_500);
  await env.socket().text({ type: 'clock', t: t0 + 5_000, mac_ms: 1_764_150_000_000 });
  await until(t0 + 10_000);
  expect(env.sockets).toHaveLength(1);
  expect(reports(env.socket())[0].reconnects).toEqual([]);
});
