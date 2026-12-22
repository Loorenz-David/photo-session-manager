// SC12 — framing beyond the edge in the Mac's editor (book `10M` MC-SR13 §2, M-SR14; `10L` §What the photographer
// gets 5): rows SC12·C1(a) (the geometry on the shared case file) and SC12·C3(a)–(c) (the machine through a drag).
import { describe, expect, it } from 'vitest';
// The shared table: one file, run by the Rust unit test (`composition::tests`), `geometry.test.ts` and this one.
import sharedTable from '../../../../../../crates/core/src/mechanisms/composition_cases.json';
import type { Composition, CompositionValues, Frame, Rect } from '@/services/compositions';
import { type Allowance, clampRect, validate, ZERO_ALLOWANCE } from '../geometry';
import { initialState, reduce, type ComposeEvent, type ComposeState, type Effect } from '../machine';
import { refit } from '../refit';
import { SNAP_PX } from '../snapping';

type Case = { id: string; op: string; input: { values: CompositionValues & { allowance?: Allowance }; frame: Frame }; expect: { result: string } };
const rows = (sharedTable as { cases: { op: string }[] }).cases.filter(c => c.op === 'validate') as Case[];
const allowanceOfRow = (c: Case) => c.input.values.allowance ?? ZERO_ALLOWANCE;
/** The answers that say where the rect lies (the others are about its shape, size, turns or angle). */
const POSITION = ['fraction_range', 'rect_outside'];

describe('SC12·C1(a) the Mac geometry answers every validate row of composition_cases.json, with and without an allowance', () => {
  it('the file has rows with an allowance and rows without', () => {
    expect(rows.filter(c => c.input.values.allowance).map(c => c.id)).toEqual(['sc11-left-edge', 'sc11-left-too-far', 'sc11-right-unallowed', 'sc11-turned-left', 'sc11-straighten-in', 'sc11-straighten-out', 'sc11-both-sides']);
    expect(rows.filter(c => !c.input.values.allowance).length).toBe(13);
  });

  for (const c of rows) {
    it(`${c.id}: validate → ${c.expect.result}; the drag's clamp accepts or holds it; refit keeps it acceptable`, () => {
      const allowance = allowanceOfRow(c);
      const { values, frame } = c.input;
      // validate: the file's answer.
      expect(validate(values, frame, allowance) ?? 'ok').toBe(c.expect.result);

      // The clamp of a drag and of a pan (`clampRect`, rule 15): an accepted rect is left exactly where it is; one the
      // file refuses for where it lies is held so that its position is accepted (no position answer any more).
      const inRange = values.quarter_turns <= 3 && Math.abs(values.straighten ?? 0) <= 45;
      if (!inRange) return;
      const clamped = clampRect(values.rect, allowance);
      if (c.expect.result === 'ok') expect(clamped).toEqual(values.rect);
      else if (POSITION.includes(c.expect.result) && (values.straighten ?? 0) === 0) {
        expect(clamped).not.toEqual(values.rect);
        expect(POSITION).not.toContain(validate({ ...values, rect: clamped }, frame, allowance) ?? 'ok');
      }

      // refit with the allowance (the Re-frame proposal): an accepted row stays accepted and one refused for where it
      // lies comes back accepted (the `original` shape with an angle excepted: its re-fit is the whole frame, P32).
      if (c.expect.result !== 'ok' && !POSITION.includes(c.expect.result)) return;
      if (values.shape === 'original' && (values.straighten ?? 0) !== 0) return;
      const proposal = refit(values, { kind: 'reframe' }, frame, allowance);
      expect(validate(proposal, frame, allowance) ?? 'ok').toBe('ok');
      if (c.expect.result === 'ok' && values.shape === 'free') expect(proposal.rect).toEqual(values.rect);
    });
  }

  it('refit inside a smaller allowance: sc11-left-edge (x −0.2) with the left allowance now 0.1 comes back at x −0.1, with none at x 0', () => {
    const row = rows.find(c => c.id === 'sc11-left-edge')!;
    const { values, frame } = row.input;
    expect(refit(values, { kind: 'reframe' }, frame, { ...ZERO_ALLOWANCE, left: 0.1 }).rect).toEqual({ ...values.rect, x: -0.1 });
    expect(refit(values, { kind: 'reframe' }, frame).rect).toEqual({ ...values.rect, x: 0 });
  });
});

// ---- SC12·C3: the machine through a drag ----

const STAGE = { left: 0, top: 0, width: 1000, height: 700 };
const FRAME = { w: 2560, h: 1707 };
const FREE: Rect = { x: 0.2, y: 0.2, w: 0.5, h: 0.5 };
const LEFT_03: Allowance = { left: 0.3, right: 0, top: 0, bottom: 0 };

function composition(over: Partial<Composition> = {}): Composition {
  return { photo_id: 1, kind: 'normal', shape: 'free', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: FREE, frame: FRAME, frame_source: 'preview', origin: 'user', revision: 1, state: 'ok', review_reason: null, updated_at: 0, allowance: LEFT_03, ...over };
}
function run(start: ComposeState, events: ComposeEvent[]): { state: ComposeState; effects: Effect[] } {
  let state = start;
  const effects: Effect[] = [];
  for (const event of events) {
    const step = reduce(state, event);
    state = step.state;
    effects.push(...step.effects);
  }
  return { state, effects };
}
const saves = (effects: Effect[]) => effects.filter((e): e is Extract<Effect, { type: 'Save' }> => e.type === 'Save');
const down = (x: number): ComposeEvent => ({ type: 'PointerDown', pointerId: 1, isPrimary: true, button: 0, point: { x, y: 350 } });
const move = (x: number): ComposeEvent => ({ type: 'PointerMove', pointerId: 1, point: { x, y: 350 } });
const up: ComposeEvent = { type: 'PointerUp', pointerId: 1 };
/** The pointer travel (screen px, to the right: the photo follows it, the rect moves left) that brings the rect from `from` to `to`. */
const travel = (state: ComposeState, from: number, to: number) => (from - to) * state.view.width;
const near = (actual: number, expected: number, tolerance = 1e-9) => expect(Math.abs(actual - expected)).toBeLessThanOrEqual(tolerance);

describe('SC12·C3 a drag with the photo\'s allowance (left 0.3)', () => {
  it('SC12·C3(a) moved left past the edge: to −0.2 it is saved at −0.2; to −0.4 it is held at −0.3 and only that is saved', () => {
    const start = initialState(1, composition(), STAGE)!;
    const first = run(start, [down(100), move(100 + travel(start, 0.2, -0.2)), up]);
    expect(saves(first.effects)).toHaveLength(1);
    near(saves(first.effects)[0].values.rect.x, -0.2);
    expect(saves(first.effects)[0].values.rect).toMatchObject({ y: 0.2, w: 0.5, h: 0.5 });

    const second = run(start, [down(100), move(100 + travel(start, 0.2, -0.4)), up]);
    expect(saves(second.effects)).toHaveLength(1);
    const held = saves(second.effects)[0].values;
    near(held.rect.x, -0.3);
    // The save the Mac would refuse (x −0.4) is never sent: what is sent is accepted with the allowance.
    expect(validate(held, FRAME, LEFT_03)).toBeNull();
  });

  it('SC12·C3(b) a slow drag across the photo\'s left edge snaps to 0 within the snap distance, then leaves it', () => {
    const start = initialState(1, composition(), STAGE)!;
    const snapFraction = SNAP_PX / start.view.width;
    const at = (x: number) => 100 + travel(start, 0.2, x);
    const inside = run(start, [down(100), move(at(snapFraction * 0.6))]);
    expect(inside.state.live.x).toBe(0);
    expect(inside.state.guides.x).toBe('start');
    const across = run(inside.state, [move(at(-snapFraction * 0.6))]);
    expect(across.state.live.x).toBe(0);
    expect(across.state.guides.x).toBe('start');
    const beyond = run(across.state, [move(at(-snapFraction * 1.5))]);
    near(beyond.state.live.x, -snapFraction * 1.5);
    expect(beyond.state.guides.x).toBeNull();
    const released = run(beyond.state, [up]);
    near(saves(released.effects)[0].values.rect.x, -snapFraction * 1.5);
  });

  it('SC12·C3(c) a resize of the right edge, where the right allowance is 0, is held at 1.0 as today', () => {
    const start = initialState(1, composition(), STAGE)!;
    const trimmed = run(start, [
      { type: 'TrimStart', handle: 'e', pointerId: 1, point: { x: 600, y: 350 } },
      { type: 'TrimMove', pointerId: 1, point: { x: 1600, y: 350 } },
      { type: 'TrimEnd', pointerId: 1 },
    ]);
    const saved = saves(trimmed.effects)[0].values.rect;
    near(saved.x + saved.w, 1.0);
    near(saved.x, 0.2);
    // And the same resize with no allowance at all ends at the same place.
    const today = run(initialState(1, composition({ allowance: undefined }), STAGE)!, [
      { type: 'TrimStart', handle: 'e', pointerId: 1, point: { x: 600, y: 350 } },
      { type: 'TrimMove', pointerId: 1, point: { x: 1600, y: 350 } },
      { type: 'TrimEnd', pointerId: 1 },
    ]);
    expect(saves(today.effects)[0].values.rect).toEqual(saved);
  });
});

describe('SC12·C1(a)/C3 Centre with the allowance on one side only (left 0.3, right 0)', () => {
  it('a framing wider than the photo is centred as far as the allowance permits, never past the right edge', () => {
    // Zoomed out past the photo's width: w 1.3 fills the photo plus the whole left allowance (accepted as it stands).
    const values: CompositionValues = { ...composition(), rect: { x: -0.3, y: 0.15, w: 1.3, h: 0.7 } };
    expect(validate(values, FRAME, LEFT_03)).toBeNull();
    const centred = refit(values, { kind: 'centre' }, FRAME, LEFT_03);
    // An even split of the overhang (x −0.15, right edge 1.15) would be refused as `rect_outside`; Centre sends an accepted save.
    expect(validate(centred, FRAME, LEFT_03)).toBeNull();
    near(centred.rect.x, -0.3);
    near(centred.rect.x + centred.rect.w, 1.0);
    near(centred.rect.y, 0.15);
  });
});
