/**
 * MT2·C9(c)–(e), MT2·C10 — the step's drawing and the development press (`plans/MT2_mac_measuring.md` U2;
 * `master_plan_tape.md` §6; MC-MT11 `drawing`, MC-MT14). The popup host with the illustrator's services mocked.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { IllustrationsView, PlaceView } from '@/services/illustrations';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(), illustrationRender: vi.fn(), illustrationReferenceRender: vi.fn(), illustrationPointsGet: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { illustrationPointsGet, illustrationReferenceRender, illustrationRender, illustrationsList } from '@/services/illustrations';
import { tapeDevPress, type MeasuringSnapshot } from '@/services/measuring';
import { zoomTo, zoomTransform } from '@/lib/measuring/zoom';
import { MeasuringHost } from '../MeasuringHost';
import { DRAWING_SIZE, ZOOM_MARGIN } from '../StepDrawing';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); vi.useRealTimers(); vi.unstubAllEnvs(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
let rev = 5000;
const FRONT = { view_id: 5, view_name: 'Front', line_id: 9 };
const A = { x: 0.2, y: 0.3 }, B = { x: 0.6, y: 0.3 };
const dims = (run: Partial<Run> = {}) => snapshotOf({
  rev: ++rev,
  run: { run_id: 3, session_id: 7, page: 'dimensions', phase: 'ready', position: { step: 0, entry: null }, empty_count: 2,
    steps: [stepOf({ index: 0, label: 'Width', drawing: FRONT }), stepOf({ index: 1, label: 'Depth' })], ...run },
});
const cardOf = (viewId: number, illustrationId: number | null) => ({
  illustration_id: illustrationId, view_id: viewId, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false,
  reason: null, webp_path: '/d/x.webp', other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null,
});
const list = (cards: ReturnType<typeof cardOf>[]): IllustrationsView => ({ needs_approval: false, item_type: 'table', cards } as IllustrationsView);
const points: PlaceView = {
  drawing_path: '/d/x.webp', width: 1000, height: 1000,
  lines: [{ line_id: 8, name: 'Depth', side: 'top', direction: 'straight', a: { x: 0.1, y: 0.1 }, b: { x: 0.9, y: 0.1 }, origin: 'rule', part: null },
    { line_id: 9, name: 'Width', side: 'top', direction: 'straight', a: A, b: B, origin: 'rule', part: null }],
} as PlaceView;

async function show(snapshot: MeasuringSnapshot) {
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(snapshot); });
}
const layer = () => document.querySelector<HTMLElement>('.mt-drawing-layer')!;

describe('MT2·C9 the drawing', () => {
  it('mt2_c9c_the_sessions_drawing_of_the_view_zoomed_to_the_line', async () => {
    vi.mocked(illustrationsList).mockResolvedValue(list([cardOf(4, 20), cardOf(5, 21)]));
    vi.mocked(illustrationRender).mockResolvedValue('/r/front-9.png');
    vi.mocked(illustrationPointsGet).mockResolvedValue(points);
    await show(dims());
    const image = await screen.findByRole('img', { name: 'Front drawing' });
    expect(illustrationRender).toHaveBeenCalledWith(21, 9, false);
    expect(image).toHaveAttribute('src', 'asset:///r/front-9.png');
    expect(screen.getByText('Front')).toHaveClass('mt-caps', 'mt-drawing-name');
    await act(async () => undefined);
    expect(layer().style.transform).toBe(zoomTransform(zoomTo({ a: A, b: B }, DRAWING_SIZE, ZOOM_MARGIN)));
    expect(layer().style.transform).not.toBe('translate(0px, 0px) scale(1)');
  });

  it('mt2_c9d_the_reference_drawing_else_a_plain_square_with_the_view_name', async () => {
    vi.mocked(illustrationsList).mockResolvedValue(list([cardOf(4, 20)]));
    vi.mocked(illustrationReferenceRender).mockResolvedValue('/r/reference-5.png');
    await show(dims());
    expect(await screen.findByRole('img', { name: 'Front drawing' })).toHaveAttribute('src', 'asset:///r/reference-5.png');
    expect(illustrationReferenceRender).toHaveBeenCalledWith(5, 9);
    expect(illustrationRender).not.toHaveBeenCalled();
    cleanup();

    vi.mocked(illustrationReferenceRender).mockRejectedValue(new Error('no reference drawing'));
    await show(dims());
    await act(async () => undefined);
    expect(screen.queryByRole('img', { name: 'Front drawing' })).toBeNull();
    expect(document.querySelector('.mt-drawing')).toBeInTheDocument();
    expect(screen.getByText('Front')).toHaveClass('mt-drawing-name');
  });

  it('mt2_c9e_the_value_types_at_the_lines_middle_in_step_with_the_card', async () => {
    vi.mocked(illustrationsList).mockResolvedValue(list([cardOf(5, 21)]));
    vi.mocked(illustrationRender).mockResolvedValue('/r/front-9.png');
    vi.mocked(illustrationPointsGet).mockResolvedValue(points);
    await show(dims());
    await screen.findByRole('img', { name: 'Front drawing' });
    await act(async () => undefined);
    vi.useFakeTimers();
    const written = [stepOf({ index: 0, label: 'Width', drawing: FRONT, value: '121' }), stepOf({ index: 1, label: 'Depth' })];
    await act(async () => { emitMeasuring(dims({ phase: 'reviewing', steps: written, last_write: { step: 0, entry: null, value: '121', rev: 10 } })); });
    const value = () => document.querySelector<HTMLElement>('.mt-line-value');
    const card = () => document.querySelector('.mt-card-value')!.textContent;
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(value()).toHaveTextContent(/^1$/);
    expect(card()).toBe('1 cm');
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(value()).toHaveTextContent(/^12$/);
    expect(card()).toBe('12 cm');
    expect(value()!.style.left).toBe(`${((A.x + B.x) / 2) * DRAWING_SIZE}px`);
    expect(value()!.style.top).toBe(`${((A.y + B.y) / 2) * DRAWING_SIZE}px`);
  });
});

describe('MT2·C10 the development press', () => {
  it('mt2_c10a_in_development_a_dashed_press_tape_button_presses_the_development_tape', async () => {
    vi.stubEnv('DEV', true);
    vi.mocked(illustrationsList).mockResolvedValue(list([]));
    vi.mocked(illustrationReferenceRender).mockRejectedValue(new Error('none'));
    await show(dims());
    const press = screen.getByRole('button', { name: 'Press tape' });
    expect(press).toHaveClass('mt-press');
    fireEvent.click(press);
    expect(tapeDevPress).toHaveBeenLastCalledWith(1_205_000, false);
    fireEvent.click(press, { shiftKey: true });
    expect(tapeDevPress).toHaveBeenLastCalledWith(455_000, true);
  });

  it('mt2_c10b_a_release_build_has_no_press_tape_button', async () => {
    vi.stubEnv('DEV', false);
    vi.mocked(illustrationsList).mockResolvedValue(list([]));
    vi.mocked(illustrationReferenceRender).mockRejectedValue(new Error('none'));
    await show(dims());
    expect(screen.getByRole('button', { name: 'Done' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Press tape' })).toBeNull();
  });
});
