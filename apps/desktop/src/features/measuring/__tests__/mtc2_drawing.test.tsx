/**
 * MTC2·C1(a)–(d) (`plans/MTC2_mac_corrections.md` U1; book 10I §Corrections after the hardware check 1–2): the step's
 * drawing is the view's example drawing from the run's one read, every file preloaded, the lines drawn over it; the
 * frame never empties. The popup host with the measuring services mocked and `Image` replaced by a preloader double
 * whose `load` the test fires.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationRender: vi.fn(), illustrationReferenceRender: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { illustrationReferenceRender, illustrationRender } from '@/services/illustrations';
import { measuringDrawingsGet, type MeasuringDrawings, type MeasuringSnapshot } from '@/services/measuring';
import { WHOLE, inFrame, letterbox, zoomToLine, zoomTransform } from '@/lib/measuring/zoom';
import { MeasuringHost } from '../MeasuringHost';
import { DRAWING_SIZE, NO_DRAWING } from '../StepDrawing';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

/** The preloader double: every `new Image()` is kept; the test fires its `load`. */
class FakeImage extends EventTarget {
  static made: FakeImage[] = [];
  src = '';
  constructor() { super(); FakeImage.made.push(this); }
}
const realImage = globalThis.Image;
beforeEach(() => { FakeImage.made = []; globalThis.Image = FakeImage as unknown as typeof Image; });
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); globalThis.Image = realImage; });
const loaded = async (src: string) => {
  await act(async () => { for (const image of FakeImage.made.filter(i => i.src === src)) image.dispatchEvent(new Event('load')); });
};

type Run = NonNullable<MeasuringSnapshot['run']>;
const V1 = { view_id: 1, view_name: 'Front', drawing: { path: '/ex/front.png', sha: 'f1', width: 1600, height: 1235 },
  lines: [{ line_id: 11, dimension_id: 101, a: { x: 0.1, y: 0.3, words: null }, b: { x: 0.9, y: 0.3, words: null } },
    { line_id: 12, dimension_id: 102, a: { x: 0.91, y: 0.26, words: null }, b: { x: 0.91, y: 0.87, words: null } }] };
const V2 = { view_id: 2, view_name: 'Side', drawing: { path: '/ex/side.png', sha: 's1', width: 1000, height: 1000 },
  lines: [{ line_id: 21, dimension_id: 103, a: { x: 0.2, y: 0.5, words: null }, b: { x: 0.7, y: 0.5, words: null } }] };
const drawings = (views = [V1, V2]): MeasuringDrawings => ({ views } as MeasuringDrawings);
const STEPS = [
  stepOf({ index: 0, label: 'Width', dimension_id: 101, drawing: { view_id: 1, view_name: 'Front', line_id: 11 } }),
  stepOf({ index: 1, label: 'Height', dimension_id: 102, drawing: { view_id: 1, view_name: 'Front', line_id: 12 } }),
  stepOf({ index: 2, label: 'Depth', dimension_id: 103, drawing: { view_id: 2, view_name: 'Side', line_id: 21 } }),
  stepOf({ index: 3, label: 'Leg gap', dimension_id: 104, drawing: null }),
];
let rev = 7000;
const at = (step: number | null, run: Partial<Run> = {}) => snapshotOf({
  rev: ++rev,
  run: { run_id: 3, page: 'dimensions', phase: step === null ? 'at_done' : 'ready', position: step === null ? null : { key: STEPS[step].key, entry: null },
    steps: STEPS, empty_count: 4, ...run },
});
async function show(snapshot: MeasuringSnapshot) {
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(snapshot); });
  await act(async () => undefined);
}
async function move(snapshot: MeasuringSnapshot) {
  await act(async () => { emitMeasuring(snapshot); });
}
const image = () => document.querySelector<HTMLImageElement>('.mt-drawing-image');
const layer = () => document.querySelector<HTMLElement>('.mt-drawing-layer');
const current = () => document.querySelector<SVGGElement>('.mt-line[data-current="true"]');
const firstLine = (g: SVGGElement) => g.querySelector('line')!;

describe('MTC2·C1 the drawing from the run\'s one read', () => {
  it('mtc2_c1a_one_read_every_file_preloaded_the_line_drawn_over_the_view_drawing', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(drawings());
    await show(at(0));
    expect(measuringDrawingsGet).toHaveBeenCalledTimes(1);
    expect(measuringDrawingsGet).toHaveBeenCalledWith(3);
    expect(FakeImage.made.map(i => i.src).sort()).toEqual(['asset:///ex/front.png', 'asset:///ex/side.png']);
    expect(image()).toHaveAttribute('src', 'asset:///ex/front.png');
    expect(screen.getByText('Front')).toHaveClass('mt-drawing-name');
    // The current line at d1's points through the letterbox, highlighted; the view's other line faint.
    const box = letterbox(V1.drawing, DRAWING_SIZE);
    const a = inFrame({ x: 0.1, y: 0.3 }, box);
    const b = inFrame({ x: 0.9, y: 0.3 }, box);
    const line = firstLine(current()!);
    expect(current()).toHaveAttribute('data-line', '11');
    expect([Number(line.getAttribute('x1')), Number(line.getAttribute('y1')), Number(line.getAttribute('x2')), Number(line.getAttribute('y2'))]).toEqual([a.x, a.y, b.x, b.y]);
    expect(document.querySelectorAll('.mt-line-other')).toHaveLength(1);
    expect(document.querySelector('.mt-line-other')).toHaveAttribute('data-line', '12');
    expect(layer()!.style.transform).toBe(zoomTransform(zoomToLine({ a: { x: 0.1, y: 0.3 }, b: { x: 0.9, y: 0.3 } }, V1.drawing, DRAWING_SIZE)));
    // Nothing is rendered per step any more.
    await move(at(1));
    await move(at(2));
    expect(illustrationRender).not.toHaveBeenCalled();
    expect(illustrationReferenceRender).not.toHaveBeenCalled();
    expect(measuringDrawingsGet).toHaveBeenCalledTimes(1);
  });

  it('mtc2_c1b_the_previous_drawing_stays_until_the_next_one_has_loaded', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(drawings());
    await show(at(0));
    await loaded('asset:///ex/front.png');
    await move(at(2));
    // V2 not loaded yet: V1 stays, with its own line.
    expect(image()).toHaveAttribute('src', 'asset:///ex/front.png');
    expect(screen.getByText('Front')).toHaveClass('mt-drawing-name');
    expect(current()).toHaveAttribute('data-line', '11');
    await loaded('asset:///ex/side.png');
    expect(image()).toHaveAttribute('src', 'asset:///ex/side.png');
    expect(screen.getByText('Side')).toHaveClass('mt-drawing-name');
    expect(current()).toHaveAttribute('data-line', '21');
    // Back on V1 (loaded): at once.
    await move(at(1));
    expect(image()).toHaveAttribute('src', 'asset:///ex/front.png');
    expect(current()).toHaveAttribute('data-line', '12');
  });

  it('mtc2_c1c_a_step_without_a_line_and_done_show_the_first_view_whole_without_highlight', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(drawings());
    await show(at(2));
    await loaded('asset:///ex/side.png');
    await loaded('asset:///ex/front.png');
    for (const snapshot of [at(3), at(null)]) {
      await move(snapshot);
      expect(image()).toHaveAttribute('src', 'asset:///ex/front.png');
      expect(screen.getByText('Front')).toHaveClass('mt-drawing-name');
      expect(layer()!.style.transform).toBe(zoomTransform(WHOLE));
      expect(current()).toBeNull();
      expect(document.querySelectorAll('.mt-line-other')).toHaveLength(2);
    }
  });

  it('mtc2_c1d_a_view_without_a_drawing_shows_its_name_and_where_to_make_one', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(drawings([V1, { ...V2, drawing: null }] as never));
    await show(at(2));
    expect(screen.getByText(NO_DRAWING)).toBeInTheDocument();
    expect(NO_DRAWING).toBe('No drawing for this view yet — make one in Settings › Views');
    expect(screen.getByText('Side')).toHaveClass('mt-drawing-name');
    expect(image()).toBeNull();
  });
});

describe('the rule in use (owner 2026-12-13)', () => {
  it('rule_switch_reads_that_rules_drawings', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(drawings());
    await show(at(0, { rule_id: null }));
    expect(measuringDrawingsGet).toHaveBeenCalledTimes(1);
    // The same run, the same rule: no new read.
    await move(at(1, { rule_id: null }));
    expect(measuringDrawingsGet).toHaveBeenCalledTimes(1);
    // A property switched the rule: that rule's drawings are read.
    await move(at(1, { rule_id: 7 }));
    await act(async () => undefined);
    expect(measuringDrawingsGet).toHaveBeenCalledTimes(2);
  });
});
