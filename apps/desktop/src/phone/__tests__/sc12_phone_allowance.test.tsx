// SC12 — framing beyond the edge on the phone (book `10M` MC-SR13 §2, M-SR14; `10L` §Owed 2): rows SC12·C1(b) (the
// phone's bounded moves on the shared case file) and SC12·C5(a)–(b) (the reframe editor). The editor is opened on
// fixture K (helpers `composedSession`: photo 201, the default 1:1 framing of its 2560 × 1707 frame, x 0.1666016) from
// the Preview ("Photo details", "Reframe"); its stage is 390 × 520, so one unit of x is 342 / 0.6667969 = 512.9 px.
import { screen, within } from '@testing-library/react';
import { describe, expect, it, test } from 'vitest';
// The shared table: one file, run by the Rust unit test, the Mac's geometry tests and this one.
import sharedTable from '../../../../../crates/core/src/mechanisms/composition_cases.json';
import { type Allowance, clampRect, validate, ZERO_ALLOWANCE } from '@/features/compose/geometry';
import type { CompositionValues, Frame } from '@/services/compositions';
import { panWithin } from '../reframe';
import { advance, composedSession, K_VALUES, lift, type PhoneEnv, phoneEnv, press, slide, startPhone } from './helpers';

type Case = { id: string; op: string; input: { values: CompositionValues & { allowance?: Allowance }; frame: Frame }; expect: { result: string } };
const rows = (sharedTable as { cases: { op: string }[] }).cases.filter(c => c.op === 'validate') as Case[];

describe('SC12·C1(b) the phone\'s bounded move gives every validate row of composition_cases.json the file\'s answer', () => {
  // A row the phone can reach is one with a valid framing to start from (the row's rect clamped into the extended frame,
  // or centred); a pan from there to the row's rect ends on it when the file accepts it, and stops short (on a framing
  // the file accepts) when the file refuses it.
  const reached: string[] = [];
  const held: string[] = [];
  for (const c of rows) {
    it(`${c.id} → ${c.expect.result}`, () => {
      const allowance = c.input.values.allowance ?? ZERO_ALLOWANCE;
      const { values, frame } = c.input;
      const candidates = [
        { ...values, rect: clampRect(values.rect, allowance) },
        { ...values, rect: { ...values.rect, x: (1 - values.rect.w) / 2, y: (1 - values.rect.h) / 2 } },
      ];
      const start = candidates.find(candidate => validate(candidate, frame, allowance) === null);
      if (!start) {
        // No valid framing has this shape, size, angle or turn: the phone never holds such values.
        expect(c.expect.result).not.toBe('ok');
        return;
      }
      const delta = { x: values.rect.x - start.rect.x, y: values.rect.y - start.rect.y };
      const after = panWithin(start, frame, delta, undefined, allowance);
      expect(validate(after, frame, allowance)).toBeNull();
      const onIt = Math.abs(after.rect.x - values.rect.x) < 1e-12 && Math.abs(after.rect.y - values.rect.y) < 1e-12;
      expect(onIt ? 'ok' : 'refused').toBe(c.expect.result === 'ok' ? 'ok' : 'refused');
      (onIt ? reached : held).push(c.id);
    });
  }
  it('the rows with an allowance were reached or held as the file says', () => {
    expect(reached).toEqual(expect.arrayContaining(['sc11-left-edge', 'sc11-turned-left', 'sc11-straighten-in', 'sc11-both-sides']));
    expect(held).toEqual(expect.arrayContaining(['sc11-left-too-far', 'sc11-right-unallowed', 'sc11-straighten-out']));
  });
});

// ---- SC12·C5: the reframe editor ----

const X_B = 44;
const Y = 742;
const dock = () => screen.getByTestId('dock');
const preview = () => screen.getByTestId('preview');
const editor = () => screen.queryByTestId('reframe-editor');
const stage = () => screen.getByTestId('reframe-stage');
const done = () => within(editor()!).getByRole('button', { name: 'Done' }) as HTMLButtonElement;
const bands = () => Array.from(screen.getByTestId('reframe-picture').querySelectorAll<HTMLElement>('.outside-band'));
/** Screen px per unit of x for fixture K's 1:1 rect in the 390 × 520 stage (its frame box is 342 px wide). */
const PX_PER_X = 342 / K_VALUES.rect.w;
const LEFT_03: Allowance = { left: 0.3, right: 0, top: 0, bottom: 0 };

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
/** A paired phone with the editor open on photo 201, its allowance `allowance` (none when absent). */
async function openEditor(allowance?: Allowance): Promise<PhoneEnv> {
  const env = phoneEnv();
  await startPhone(env, composedSession(session => {
    if (allowance) session.shots[0].photo!.composition!.allowance = allowance;
  }));
  press(dock(), X_B, Y);
  lift(dock(), X_B, Y);
  await advance(0);
  await click(within(preview()).getByRole('button', { name: 'Photo details' }));
  await click(within(screen.getByTestId('photo-drawer')).getByRole('button', { name: 'Reframe' }));
  expect(editor()).not.toBeNull();
  env.mac.requests.length = 0;
  return env;
}
/** One finger moves the photo right so that the rect's x goes from K's to `x`. */
function panTo(x: number): void {
  const from = 20;
  const to = from + (K_VALUES.rect.x - x) * PX_PER_X;
  press(stage(), from, 260);
  slide(stage(), to, 260);
  lift(stage(), to, 260);
}
/** The rect Done sent. */
function sentRect(env: PhoneEnv) {
  const posts = env.mac.allPosts() as [string, { values: CompositionValues }][];
  expect(posts.map(post => post[0])).toEqual(['/photos/201/composition']);
  return posts[0][1].values.rect;
}

test('SC12·C5(a) allowance left 0.3: the band is drawn; a pan to −0.2 is saved at −0.2', async () => {
  const env = await openEditor(LEFT_03);
  expect(bands().map(band => band.dataset.side)).toEqual(['left']);
  expect(bands()[0].style.width).toBe('30%');
  expect(bands()[0].textContent).toBe('Continued from the set');
  panTo(-0.2);
  await click(done());
  const rect = sentRect(env);
  expect(rect.x).toBeCloseTo(-0.2, 9);
  expect({ y: rect.y, w: rect.w, h: rect.h }).toEqual({ y: K_VALUES.rect.y, w: K_VALUES.rect.w, h: K_VALUES.rect.h });
});

test('SC12·C5(a) allowance left 0.3: a pan to −0.4 is held at −0.3', async () => {
  const env = await openEditor(LEFT_03);
  panTo(-0.4);
  await click(done());
  // Held at the allowance's end (to the last float step of the bounded move's arithmetic).
  expect(Math.abs(sentRect(env).x - -0.3)).toBeLessThan(1e-12);
});

test('SC12·C5(b) zero allowance: no band, and a pan to −0.2 stops at the photo\'s edge as today', async () => {
  const env = await openEditor();
  expect(bands()).toHaveLength(0);
  panTo(-0.2);
  await click(done());
  expect(sentRect(env).x).toBe(0);
});
