// CR5·U1 — the phone's own report (master_plan_corrections §5 LM7): rows CR5·C7(a)–(e).
import { cleanup, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import { ClientStatsCollector, type ClientStatsMessage } from '../stats';
import { advance, chairSession, type FakeSocket, frameBytes, mountPhone, type PhoneEnv, phoneEnv, press, TOKEN } from './helpers';

const reports = (socket: FakeSocket): ClientStatsMessage[] =>
  socket.sent.map(text => JSON.parse(text)).filter(m => m.type === 'client_stats');

afterEach(() => {
  delete (navigator as { connection?: unknown }).connection;
});

/** A paired phone whose socket the test accepts now (t₀ = the fake clock at return). */
async function connected(env: PhoneEnv): Promise<number> {
  env.mac.view = { session: chairSession() };
  window.localStorage.setItem('psm.phone.token', TOKEN);
  await mountPhone();
  await env.socket().accept();
  return Date.now();
}
/** Holds the picture (Live demanded) and delivers `n` frames of the current generation. */
async function holdAndDraw(env: PhoneEnv, n: number): Promise<void> {
  press(screen.getByTestId('viewport'), 195, 305);
  const gen = env.socket().demands().at(-1)!.gen;
  for (let seq = 1; seq <= n; seq += 1) await env.socket().binary(frameBytes({ seq, gen }));
}

test('cr5_c7a_one_report_per_10_s_while_open_with_counts_that_restart', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  // CR6 PB: frames stamped 50 ms apart and delivered 50 ms apart; the playout shows each within 150 ms.
  press(screen.getByTestId('viewport'), 195, 305);
  const gen = env.socket().demands().at(-1)!.gen;
  for (let seq = 1; seq <= 3; seq += 1) {
    if (seq > 1) await advance(50);
    await env.socket().binary(frameBytes({ seq, gen, capturedAtMs: 1_764_150_000_000 + 50 * seq }));
  }
  await advance(150);
  expect(env.drawImage).toHaveBeenCalledTimes(3);
  await advance(t0 + 9_999 - Date.now());
  expect(reports(env.socket())).toEqual([]);
  await advance(1);
  expect(reports(env.socket())).toHaveLength(1);
  expect(reports(env.socket())[0]).toMatchObject({
    type: 'client_stats', v: 1, window_ms: 10_000, frames_rx: 3, frames_drawn: 3, hidden_ms: 0, reconnects: [], net: null,
  });
  await advance(10_000);
  const second = reports(env.socket())[1];
  expect(reports(env.socket())).toHaveLength(2);
  expect(second).toMatchObject({ frames_rx: 0, frames_drawn: 0, gap_ms_avg: null, draw_ms_avg: null });
});

test('cr5_c7b_a_close_is_reported_on_the_next_open_socket_with_its_code_and_time_down', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  await holdAndDraw(env, 1);
  await advance(10_000);
  const first = env.socket();
  expect(reports(first)).toHaveLength(1);
  await advance(2_000);
  await first.drop(1006);
  expect(Date.now() - t0).toBe(12_000);
  await advance(1_000);
  expect(env.sockets).toHaveLength(2);
  expect(reports(first)).toHaveLength(1);
  expect(reports(env.socket())).toEqual([]);
  await env.socket().accept();
  await advance(9_999);
  expect(reports(env.socket())).toEqual([]);
  await advance(1);
  expect(Date.now() - t0).toBe(23_000);
  const [report] = reports(env.socket());
  expect(report.window_ms).toBe(13_000);
  expect(report.reconnects).toEqual([{ code: 1006, reason: '', down_ms: 1_000 }]);
  expect(reports(first)).toHaveLength(1);
});

test('cr5_c7b_a_retry_that_never_opened_keeps_the_drop_and_adds_no_entry', async () => {
  const env = phoneEnv();
  const t0 = await connected(env);
  await advance(12_000);
  await env.socket().drop(4408);
  await advance(500);
  expect(env.sockets).toHaveLength(2);
  await advance(3_000);
  // The retry fails before the Mac accepts it (no Wi-Fi): the browser closes it with 1006.
  await env.socket().drop(1006);
  expect(Date.now() - t0).toBe(15_500);
  await advance(1_000);
  expect(env.sockets).toHaveLength(3);
  await advance(500);
  await env.socket().accept();
  await advance(10_000);
  const [report] = reports(env.socket());
  expect(report.reconnects).toEqual([{ code: 4408, reason: '', down_ms: 5_000 }]);
});

test('cr5_c7c_time_hidden_is_reported', async () => {
  const env = phoneEnv();
  await connected(env);
  await advance(2_000);
  await env.setVisibility('hidden');
  await advance(4_000);
  await env.setVisibility('visible');
  // CR6 RV1: a socket shown again keeps going only if the Mac answers within 3 s.
  await env.socket().text({ type: 'demand_ack', gen: env.socket().demands().at(-1)!.gen });
  await advance(4_000);
  expect(reports(env.socket()).map(r => r.hidden_ms)).toEqual([4_000]);
});

async function firstNet(connection: unknown): Promise<ClientStatsMessage['net']> {
  Object.defineProperty(navigator, 'connection', { configurable: true, value: connection });
  const env = phoneEnv();
  await connected(env);
  await advance(10_000);
  return reports(env.socket())[0].net;
}

test('cr5_c7d_the_connection_type_and_downlink_when_offered', async () => {
  expect(await firstNet({ type: 'wifi', downlink: 9.5 })).toEqual({ type: 'wifi', downlink_mbps: 9.5 });
  cleanup();
  expect(await firstNet({ effectiveType: '4g', downlink: 12 })).toEqual({ type: null, downlink_mbps: 12 });
});

test('cr5_c7e_collector_gap_and_draw_arithmetic_reasons_and_the_last_8_reconnects', () => {
  const stats = new ClientStatsCollector();
  stats.opened(0);
  [[0, 10], [40, 12], [100, 14], [280, 8]].forEach(([at, drawMs]) => stats.drawn(drawMs, at));
  for (let i = 0; i < 9; i += 1) {
    stats.closed(4001 + i, 'going away!', 10 + 100 * i);
    stats.opened(110 + 100 * i);
  }
  const report = stats.report(1_000, null);
  expect(report).toMatchObject({ frames_drawn: 4, gap_ms_avg: 93.3, gap_ms_max: 180, draw_ms_avg: 11, draw_ms_max: 14 });
  expect(report.reconnects).toEqual(
    Array.from({ length: 8 }, (_, i) => ({ code: 4002 + i, reason: 'going_away_', down_ms: 100 })),
  );
});
