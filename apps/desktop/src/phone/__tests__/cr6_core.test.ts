// CR6·U3 — the playout buffer (master_plan_corrections §5 PB; core mechanism `Playout`): rows CR6·C9(a)–(d).
// `push(frame, now)` for every frame arriving at a whole ms, then `take(now)` at that ms.
import { expect, test } from 'vitest';
import { PLAYOUT_DELAY_MS, Playout } from '../playout';
import type { Frame } from '../socket';

/** A frame of `gen` with sequence `seq`, stamped `c` by the Mac. */
const frame = (seq: number, c: number, gen = 1): Frame => ({ seq, gen, width: 1024, height: 680, capturedAtMs: c, jpeg: new Uint8Array() });
type Arrival = { at: number; frame: Frame };
/** Runs every ms from `from` to `to`: the frames arriving then are pushed, then one `take`. Returns `[ms, seq]` of each frame taken. */
function run(playout: Playout, arrivals: Arrival[], from: number, to: number): [number, number][] {
  const taken: [number, number][] = [];
  for (let now = from; now <= to; now += 1) {
    for (const arrival of arrivals.filter(a => a.at === now)) playout.push(arrival.frame, now);
    const out = playout.take(now);
    if (out) taken.push([now, out.seq]);
  }
  return taken;
}
const A: Arrival[] = [[1, 0, 1000], [2, 50, 1010], [3, 100, 1160], [4, 150, 1165], [5, 200, 1170], [6, 250, 1250]]
  .map(([seq, c, at]) => ({ at, frame: frame(seq, c) }));
const B: Arrival[] = [
  ...[7, 8, 9, 10, 11, 12].map(seq => ({ at: 2600, frame: frame(seq, 300 + 50 * (seq - 7)) })),
  { at: 2610, frame: frame(13, 600) },
];
const C: Arrival[] = Array.from({ length: 16 }, (_, i) => ({ at: 650 + 50 * i + 2010, frame: frame(14 + i, 650 + 50 * i) }));
/** No frame is released more than `PLAYOUT_DELAY_MS` after its arrival. */
function withinBound(arrivals: Arrival[], taken: [number, number][]): boolean {
  return taken.every(([at, seq]) => at - arrivals.find(a => a.frame.seq === seq)!.at <= PLAYOUT_DELAY_MS);
}

test('cr6_c9a_frames_are_shown_at_their_capture_spacing_the_first_at_once_none_held_over_150_ms', () => {
  const playout = new Playout();
  const taken = run(playout, A, 1000, 1400);
  expect(taken).toEqual([[1000, 1], [1160, 2], [1210, 3], [1260, 4], [1310, 5], [1360, 6]]);
  expect(withinBound(A, taken)).toBe(true);
});

test('cr6_c9b_after_a_stall_the_newest_due_frame_wins_and_a_late_frame_shows_on_arrival', () => {
  const playout = new Playout();
  run(playout, A, 1000, 1400);
  expect(run(playout, B, 2600, 2610)).toEqual([[2600, 12], [2610, 13]]);
  // seq 7–11 never come out later either.
  expect(run(playout, [], 2611, 5000)).toEqual([]);
});

test('cr6_c9c_after_the_network_got_slower_the_hold_rebases_and_never_exceeds_150_ms', () => {
  const playout = new Playout();
  run(playout, A, 1000, 1400);
  run(playout, B, 2600, 2610);
  const taken = run(playout, C, 2611, 3600);
  expect(taken).toEqual(C.map(({ at, frame: f }) => [at <= 3210 ? at : at + 150, f.seq]));
  expect(taken.some(([, seq]) => seq < 14)).toBe(false);
  expect(withinBound(C, taken)).toBe(true);
});

test('cr6_c9d_a_new_generation_empties_the_buffer_and_its_first_frame_shows_at_once', () => {
  const playout = new Playout();
  playout.push(frame(1, 0), 0);
  expect(playout.take(0)?.seq).toBe(1);
  playout.push(frame(2, 50), 20);
  playout.push(frame(3, 100), 60);
  playout.push(frame(1, 120, 2), 100);
  const first = playout.take(100);
  expect([first?.gen, first?.seq]).toEqual([2, 1]);
  expect(playout.take(170)).toBeNull();
  expect(playout.take(210)).toBeNull();
});
