/**
 * MTC3·C4 (`plans/MTC3_phone_corrections.md` U1; book 10I §Corrections after the hardware check 1–3): the phone's
 * stage shows the view's example drawing from the run's one read (`GET /measuring/drawings`), every file preloaded, the
 * lines drawn over it, zoomed by the shared `zoom.ts` for the phone's 358 px frame; the previous drawing stays until the
 * next one has loaded; a step without a line and Done show the first view whole without a highlight. The phone runs
 * for real against the fake Mac; `Image` is a preloader double whose `load` the test fires.
 */
import { act, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, test } from 'vitest';
import { inFrame, letterbox, WHOLE, zoomToLine, zoomTransform } from '@/lib/measuring/zoom';
import type { MeasuringSnapshot } from '../api';
import { NO_DRAWING, STAGE } from '../components/measuring/PhoneDrawing';
import { type PhoneEnv, phoneEnv, TOKEN } from './helpers';
import { API, measuringPhone, runOf, stepOf } from './mt4_helpers';

type Run = NonNullable<MeasuringSnapshot['run']>;

/** The preloader double: every `new Image()` is kept; the test fires its `load`. */
class FakeImage extends EventTarget {
  static made: FakeImage[] = [];
  src = '';
  constructor() { super(); FakeImage.made.push(this); }
}
const realImage = globalThis.Image;
beforeEach(() => { FakeImage.made = []; globalThis.Image = FakeImage as unknown as typeof Image; });
afterEach(() => { globalThis.Image = realImage; });
const loaded = async (src: string) => {
  await act(async () => { for (const image of FakeImage.made.filter(i => i.src === src)) image.dispatchEvent(new Event('load')); });
};

const FRONT_PATH = `${API}/measuring/view_drawing?run_id=3&view_id=1&sha=f1`;
const SIDE_PATH = `${API}/measuring/view_drawing?run_id=3&view_id=2&sha=s1`;
const src = (path: string) => `${path}&pair=${TOKEN}`;
const V1 = { view_id: 1, view_name: 'Front', drawing: { path: FRONT_PATH, sha: 'f1', width: 1600, height: 1235 },
  lines: [{ line_id: 11, dimension_id: 101, a: { x: 0.1, y: 0.3, words: null }, b: { x: 0.9, y: 0.3, words: null } },
    { line_id: 12, dimension_id: 102, a: { x: 0.91, y: 0.26, words: null }, b: { x: 0.91, y: 0.87, words: null } }] };
const V2 = { view_id: 2, view_name: 'Side', drawing: { path: SIDE_PATH, sha: 's1', width: 1000, height: 1000 },
  lines: [{ line_id: 21, dimension_id: 103, a: { x: 0.2, y: 0.5, words: null }, b: { x: 0.7, y: 0.5, words: null } }] };
const STEPS = [
  stepOf({ index: 0, label: 'Width', dimension_id: 101, drawing: { view_id: 1, view_name: 'Front', line_id: 11 } }),
  stepOf({ index: 1, label: 'Height', dimension_id: 102, drawing: { view_id: 1, view_name: 'Front', line_id: 12 } }),
  stepOf({ index: 2, label: 'Depth', dimension_id: 103, drawing: { view_id: 2, view_name: 'Side', line_id: 21 } }),
  stepOf({ index: 3, label: 'Leg gap', dimension_id: 104, drawing: null }),
];
let rev = 100;
const at = (step: number | null, run: Partial<Run> = {}) => runOf({
  page: 'dimensions', phase: step === null ? 'at_done' : 'ready', position: step === null ? null : { key: STEPS[step].key, entry: null }, steps: STEPS, empty_count: 4, ...run,
}, ++rev);
const move = (env: PhoneEnv, snapshot: MeasuringSnapshot) => env.socket().text({ type: 'measuring', ...snapshot });

const stage = () => screen.getByTestId('measuring-stage');
const image = () => stage().querySelector<HTMLImageElement>('.pm-stage-image');
const layer = () => stage().querySelector<HTMLElement>('.pm-stage-layer');
const name = () => stage().querySelector('.pm-stage-name')?.textContent ?? null;
const current = () => stage().querySelector<SVGGElement>('.pm-line[data-current="true"]');

describe('MTC3·C4 the phone\'s drawing', () => {
  test('mtc3_c4_one_read_the_previous_drawing_kept_then_the_first_view_whole_zoomed_by_the_shared_rules', async () => {
    const env = phoneEnv();
    env.mac.answer(`GET ${API}/measuring/drawings`, 200, { views: [V1, V2] });
    await measuringPhone(env, { snapshot: at(0) });
    expect(FakeImage.made.map(i => i.src).sort()).toEqual([src(FRONT_PATH), src(SIDE_PATH)]);
    // d1: V1 with line 11 highlighted, zoomed as `zoom.ts` says for the phone's frame.
    expect(image()!.getAttribute('src')).toBe(src(FRONT_PATH));
    expect(name()).toBe('Front');
    expect(current()!.getAttribute('data-line')).toBe('11');
    const box = letterbox(V1.drawing, STAGE);
    const line = current()!.querySelector('line')!;
    const a = inFrame({ x: 0.1, y: 0.3 }, box);
    const b = inFrame({ x: 0.9, y: 0.3 }, box);
    expect(['x1', 'y1', 'x2', 'y2'].map(k => Number(line.getAttribute(k)))).toEqual([a.x, a.y, b.x, b.y]);
    expect(stage().querySelectorAll('.pm-line-other')).toHaveLength(1);
    expect(layer()!.style.transform).toBe(zoomTransform(zoomToLine({ a: { x: 0.1, y: 0.3 }, b: { x: 0.9, y: 0.3 } }, V1.drawing, STAGE)));
    await loaded(src(FRONT_PATH));
    // d3 on V2, not loaded yet: V1 stays with its own line.
    await move(env, at(2));
    expect(image()!.getAttribute('src')).toBe(src(FRONT_PATH));
    expect(name()).toBe('Front');
    expect(current()!.getAttribute('data-line')).toBe('11');
    await loaded(src(SIDE_PATH));
    expect(image()!.getAttribute('src')).toBe(src(SIDE_PATH));
    expect(name()).toBe('Side');
    expect(current()!.getAttribute('data-line')).toBe('21');
    expect(layer()!.style.transform).toBe(zoomTransform(zoomToLine({ a: { x: 0.2, y: 0.5 }, b: { x: 0.7, y: 0.5 } }, V2.drawing, STAGE)));
    // A step without a line, then Done: the first view, whole, nothing highlighted.
    for (const snapshot of [at(3), at(null)]) {
      await move(env, snapshot);
      expect(image()!.getAttribute('src')).toBe(src(FRONT_PATH));
      expect(name()).toBe('Front');
      expect(layer()!.style.transform).toBe(zoomTransform(WHOLE));
      expect(current()).toBeNull();
    }
    expect(env.mac.gets('/measuring/drawings')).toHaveLength(1);
  });

  test('mtc3_c4_a_view_without_a_drawing_says_where_to_make_one', async () => {
    const env = phoneEnv();
    env.mac.answer(`GET ${API}/measuring/drawings`, 200, { views: [V1, { ...V2, drawing: null }] });
    await measuringPhone(env, { snapshot: at(2) });
    expect(stage().querySelector('.pm-stage-missing')!.textContent).toBe(NO_DRAWING);
    expect(name()).toBe('Side');
    expect(image()).toBeNull();
  });
});
