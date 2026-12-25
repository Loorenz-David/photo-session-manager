/**
 * MTC3·C3(c) (`plans/MTC3_phone_corrections.md` U1; book 10I §Corrections after the hardware check 7): the Mac popup's
 * own actions go through the run's lane (`measuring:<run_id>`): a chosen row and a typed value show at once, before the
 * Mac answers. The popup host with the measuring services mocked; the commands never resolve while the test looks.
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

import { measuringChoose, type MeasuringSnapshot, measuringType } from '@/services/measuring';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
const dims = (run: Partial<Run>) => snapshotOf({ rev: 5000, run: { run_id: 3, page: 'dimensions', phase: 'ready', ...run } });
const STEPS = [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' })];
const cardName = () => document.querySelector('.mt-card .mt-card-name')!.textContent;
const row = (name: string) => Array.from(document.querySelectorAll<HTMLButtonElement>('.mt-row')).find(r => r.querySelector('.mt-row-name')!.textContent === name)!;

describe('MTC3·C3(c) instant in the Mac popup', () => {
  it('mtc3_c3c_a_chosen_row_and_a_typed_value_show_at_once_with_one_call_each', async () => {
    let answerChoose: () => void = () => undefined;
    vi.mocked(measuringChoose).mockImplementation(() => new Promise(resolve => { answerChoose = () => resolve(dims({ steps: STEPS, position: { key: 'depth', entry: null }, empty_count: 3 })); }));
    vi.mocked(measuringType).mockImplementation(() => new Promise(() => undefined));
    render(<MeasuringHost />);
    await act(async () => { emitMeasuring(dims({ steps: STEPS, position: { key: 'width', entry: null }, empty_count: 3 })); });
    expect(cardName()).toBe('Width');
    // A row chosen: the card moves at the click.
    await act(async () => { fireEvent.click(row('Depth')); });
    expect(cardName()).toBe('Depth');
    // A typed value: shown in its row, and the card on the next empty step, at once.
    const field = screen.getByLabelText('Type a value in cm');
    fireEvent.change(field, { target: { value: '45,5' } });
    await act(async () => { fireEvent.keyDown(field, { key: 'Enter' }); });
    expect(row('Depth').querySelector('.mt-row-value')!.textContent).toBe('45.5 cm');
    expect(cardName()).toBe('Height');
    expect(screen.getByLabelText('Type a value in cm')).toHaveValue('');
    expect(vi.mocked(measuringChoose).mock.calls).toEqual([[3, 'depth', null]]);
    // Sent in order (MTC3 tidy-up): the type leaves when the choose has answered.
    expect(vi.mocked(measuringType).mock.calls).toEqual([]);
    await act(async () => { answerChoose(); });
    expect(vi.mocked(measuringType).mock.calls).toEqual([[3, 'depth', null, '45,5']]);
  });
});
