/**
 * MT2·C9(e), MT2·C10 — the value at the line and the development press (`plans/MT2_mac_measuring.md` U2; MC-MT11,
 * MC-MT14). MT2·C9(c)–(d) (the per-step render and the reference drawing) were retired by MTC2 (book 10I §Corrections
 * 1–2): their rows are now `mtc2_drawing.test.tsx`. The popup host with the measuring services mocked.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { measuringDrawingsGet, tapeDevPress, type MeasuringDrawings, type MeasuringSnapshot } from '@/services/measuring';
import { inFrame, letterbox } from '@/lib/measuring/zoom';
import { MeasuringHost } from '../MeasuringHost';
import { DRAWING_SIZE } from '../StepDrawing';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); vi.useRealTimers(); vi.unstubAllEnvs(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
let rev = 5000;
const FRONT = { view_id: 5, view_name: 'Front', line_id: 9 };
const A = { x: 0.2, y: 0.3 }, B = { x: 0.6, y: 0.3 };
const DRAWINGS = { views: [{ view_id: 5, view_name: 'Front', drawing: { path: '/ex/front.png', sha: 'f', width: 1000, height: 1000 },
  lines: [{ line_id: 9, dimension_id: 100, a: { ...A, words: null }, b: { ...B, words: null } }] }] } as MeasuringDrawings;
const dims = (run: Partial<Run> = {}) => snapshotOf({
  rev: ++rev,
  run: { run_id: 3, session_id: 7, page: 'dimensions', phase: 'ready', position: { step: 0, entry: null }, empty_count: 2,
    steps: [stepOf({ index: 0, label: 'Width', drawing: FRONT }), stepOf({ index: 1, label: 'Depth' })], ...run },
});

async function show(snapshot: MeasuringSnapshot) {
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(snapshot); });
}

describe('MT2·C9 the value at the line', () => {
  it('mt2_c9e_the_value_types_at_the_lines_middle_in_step_with_the_card', async () => {
    vi.mocked(measuringDrawingsGet).mockResolvedValue(DRAWINGS);
    await show(dims());
    await screen.findByRole('img', { name: 'Front drawing' });
    await act(async () => undefined);
    vi.useFakeTimers();
    const written = [stepOf({ index: 0, label: 'Width', drawing: FRONT, value: '121' }), stepOf({ index: 1, label: 'Depth' })];
    await act(async () => { emitMeasuring(dims({ phase: 'reviewing', steps: written, last_write: { step: 0, entry: null, value: '121', rev: 10 } })); });
    const value = () => document.querySelector<SVGTextElement>('.mt-line-value');
    const card = () => document.querySelector('.mt-card-value')!.textContent;
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(value()).toHaveTextContent(/^1$/);
    expect(card()).toBe('1 cm');
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(value()).toHaveTextContent(/^12$/);
    expect(card()).toBe('12 cm');
    // Beside the line's middle (a lying line: above it), through the drawing's letterbox.
    const box = letterbox({ width: 1000, height: 1000 }, DRAWING_SIZE);
    const middle = inFrame({ x: (A.x + B.x) / 2, y: (A.y + B.y) / 2 }, box);
    expect(Number(value()!.getAttribute('x'))).toBe(middle.x);
    expect(Number(value()!.getAttribute('y'))).toBeLessThan(middle.y);
  });
});

describe('MT2·C10 the development press', () => {
  it('mt2_c10a_in_development_a_dashed_press_tape_button_presses_the_development_tape', async () => {
    vi.stubEnv('DEV', true);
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
    await show(dims());
    expect(screen.getByRole('button', { name: 'Done' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Press tape' })).toBeNull();
  });
});
