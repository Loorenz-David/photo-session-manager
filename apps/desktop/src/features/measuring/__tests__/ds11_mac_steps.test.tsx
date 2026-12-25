/**
 * DS11 (`plans/DS11_steps_by_key.md` A3; book 10I MC-MT17, MC-MT18): the Mac popup when a typed value changes the list.
 * The value shows at once on its step; the list is the Mac's. The popup host with the measuring services mocked.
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

import { type MeasuringSnapshot, measuringType } from '@/services/measuring';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
const dims = (rev: number, run: Partial<Run>) => snapshotOf({ rev, run: { run_id: 3, page: 'dimensions', phase: 'ready', ...run } });
const cardName = () => document.querySelector('.mt-card .mt-card-name')!.textContent;
const rowNames = () => Array.from(document.querySelectorAll('.mt-row .mt-row-name')).map(name => name.textContent);
const typed = () => screen.getByLabelText<HTMLInputElement>('Type a value in cm');
const WIDTH = stepOf({ index: 0, label: 'Width', chooses_set: true });

async function typeWidth(steps: Run['steps']): Promise<(answer: MeasuringSnapshot) => Promise<void>> {
  let resolve: (answer: MeasuringSnapshot) => void = () => undefined;
  vi.mocked(measuringType).mockImplementation(() => new Promise(done => { resolve = done; }));
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(dims(5000, { steps, position: { key: steps[0].key, entry: null }, empty_count: steps.length })); });
  fireEvent.change(typed(), { target: { value: '182' } });
  await act(async () => { fireEvent.keyDown(typed(), { key: 'Enter' }); });
  return async answer => { await act(async () => { resolve(answer); }); };
}

describe('DS11 the popup when a value changes the list', () => {
  it('ds11_c5a_the_value_shows_on_its_step_and_the_list_changes_with_the_answer', async () => {
    const answer = await typeWidth([WIDTH, stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' })]);
    expect(vi.mocked(measuringType).mock.calls).toEqual([[3, 'width', null, '182']]);
    expect(cardName()).toBe('Width');
    expect(document.querySelector('.mt-card-value')!.textContent).toBe('182 cm');
    expect(rowNames()).toEqual(['Depth', 'Height']);
    // Depth left the list: the answer already stands on Seat (held 0.5 s), and the popup follows it.
    await answer(dims(5001, {
      steps: [{ ...WIDTH, value: '182', measured: true }, stepOf({ index: 1, label: 'Seat' }), stepOf({ index: 2, label: 'Height' })],
      position: { key: 'seat', entry: null }, empty_count: 2,
    }));
    expect(cardName()).toBe('Seat');
    expect(rowNames()).toEqual(['Width', 'Height']);
  });

  it('ds11_c5a_the_popup_follows_an_answer_that_stands_elsewhere_than_it_showed', async () => {
    // Width does not choose the set here, so the popup moves on at once; the Mac's list says otherwise.
    const steps = [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' })];
    const answer = await typeWidth(steps);
    expect(cardName()).toBe('Depth');
    await answer(dims(5001, { steps: [{ ...steps[0], value: '182', measured: true }, { ...steps[2], index: 1 }], position: { key: 'height', entry: null }, empty_count: 1 }));
    expect(cardName()).toBe('Height');
    expect(rowNames()).toEqual(['Width']);
  });

  it('ds11_c4_a_text_being_typed_never_carries_over_to_another_field_in_the_same_row', async () => {
    render(<MeasuringHost />);
    await act(async () => { emitMeasuring(dims(6000, { steps: [stepOf({ index: 0, label: 'Depth' })], position: { key: 'depth', entry: null }, empty_count: 1 })); });
    fireEvent.change(typed(), { target: { value: '45' } });
    await act(async () => { emitMeasuring(dims(6001, { steps: [stepOf({ index: 0, label: 'Seat' })], position: { key: 'seat', entry: null }, empty_count: 1 })); });
    expect(cardName()).toBe('Seat');
    expect(typed()).toHaveValue('');
  });
});
