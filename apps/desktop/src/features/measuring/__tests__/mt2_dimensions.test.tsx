/**
 * MT2·C5–C9(b) — Dimensions: the list, the current card, typing, notices, the count question and Done
 * (`plans/MT2_mac_measuring.md` U2; book 10I §The design "Dimensions", MC-MT7, MC-MT8, MC-MT11). The popup host with
 * services mocked; snapshots arrive through the mocked `onMeasuringChanged`, as the window bridge receives them.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(async () => ({ needs_approval: false, item_type: 'table', cards: [] })),
  illustrationReferenceRender: vi.fn(async () => { throw new Error('no reference'); }),
  illustrationRender: vi.fn(), illustrationPointsGet: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { measuringChoose, measuringCount, measuringDone, measuringType, type MeasuringSnapshot } from '@/services/measuring';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); vi.useRealTimers(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
let rev = 1000;
/** A Dimensions snapshot of run 3 (a higher `rev` each time). */
const dims = (run: Partial<Run>) => snapshotOf({ rev: ++rev, run: { run_id: 3, page: 'dimensions', phase: 'ready', ...run } });

async function show(snapshot: MeasuringSnapshot) {
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(snapshot); });
}
const send = (snapshot: MeasuringSnapshot) => act(async () => { emitMeasuring(snapshot); });
const rows = () => Array.from(document.querySelectorAll<HTMLButtonElement>('.mt-row'));
const card = () => document.querySelector<HTMLElement>('.mt-card');
const cardValue = () => card()?.querySelector('.mt-card-value')?.textContent ?? null;

const FOUR = [
  stepOf({ index: 0, label: 'Width', value: '120', hint: 'Across the top, end to end.' }),
  stepOf({ index: 1, label: 'Depth', value: null, hint: 'Across the top, front to back.' }),
  stepOf({ index: 2, label: 'Height', value: null, hint: 'From the floor to the top.' }),
  stepOf({ index: 3, label: 'Leg gap', value: null }),
];

describe('MT2·C5 the list', () => {
  it('mt2_c5a_one_row_per_step_in_order_and_the_unavailable_one_dimmed', async () => {
    await show(dims({
      phase: 'at_done', position: null, empty_count: 2,
      steps: [
        stepOf({ index: 0, label: 'Width', value: '120' }), stepOf({ index: 1, label: 'Depth', value: '60' }),
        stepOf({ index: 2, label: 'Shelf', available: false, reason: 'This field is not in the shop' }),
        stepOf({ index: 3, label: 'Height' }), stepOf({ index: 4, label: 'Leg gap' }),
      ],
    }));
    expect(screen.getByText('Dimensions')).toHaveClass('mt-caps');
    expect(screen.getByText('2 of 4 measured')).toBeInTheDocument();
    expect(rows().map(row => row.textContent)).toEqual(['1Width120 cm', '2Depth60 cm', 'ShelfThis field is not in the shop' /* the reason shows in the row */, '3HeightNot measured', '4Leg gapNot measured'] /* MTC2·C3: the mark */);
    const shelf = rows()[2];
    expect(shelf).toHaveAttribute('data-unavailable', 'true');
    expect(shelf).toHaveAttribute('title', 'This field is not in the shop');
  });

  it('mt2_c5b_a_list_step_has_a_row_per_entry_and_marks_entries_beyond_its_count', async () => {
    await show(dims({
      phase: 'at_done', position: null, empty_count: 1,
      steps: [stepOf({ index: 0, label: 'Extensions', kind: 'decimal_list', count: 3, entries: [
        { index: 1, value: '60', beyond_count: false }, { index: 2, value: null, beyond_count: false }, { index: 3, value: null, beyond_count: false },
        { index: 4, value: '55', beyond_count: true },
      ] })],
    }));
    expect(rows().map(row => row.textContent)).toEqual(['1Extensions 160 cm', 'Extensions 2Not measured', 'Extensions 3Not measured', 'Extensions 4 beyond the count55 cm'] /* MTC2·C3 */);
  });

  it('mt2_c5c_choosing_a_row_or_an_entry_makes_it_current', async () => {
    vi.mocked(measuringChoose).mockImplementation(() => new Promise(() => undefined));
    await show(dims({
      position: { key: 'width', entry: null }, empty_count: 3,
      steps: [
        stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' }),
        stepOf({ index: 3, label: 'Extensions', kind: 'decimal_list', count: 2, entries: [{ index: 1, value: '45', beyond_count: false }, { index: 2, value: null, beyond_count: false }] }),
        stepOf({ index: 4, label: 'Shelf', available: false, reason: 'Not a length field' }),
      ],
    }));
    fireEvent.click(screen.getByRole('button', { name: /Height/ }));
    expect(measuringChoose).toHaveBeenLastCalledWith(3, 'height', null);
    cleanup();
    // A second choose waits for the first's answer (MTC3 tidy-up), so it is tried on a fresh popup.
    await show(dims({
      position: { key: 'width', entry: null }, empty_count: 3,
      steps: [
        stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' }),
        stepOf({ index: 3, label: 'Extensions', kind: 'decimal_list', count: 2, entries: [{ index: 1, value: '45', beyond_count: false }, { index: 2, value: null, beyond_count: false }] }),
        stepOf({ index: 4, label: 'Shelf', available: false, reason: 'Not a length field' }),
      ],
    }));
    fireEvent.click(screen.getByRole('button', { name: /Extensions 2/ }));
    expect(measuringChoose).toHaveBeenLastCalledWith(3, 'extensions', 2);
    const shelf = screen.getByRole('button', { name: /Shelf/ });
    expect(shelf).toBeDisabled();
    fireEvent.click(shelf);
    expect(measuringChoose).toHaveBeenCalledTimes(2);
  });
});

describe('MT2·C6 the current card', () => {
  it('mt2_c6a_the_card_names_the_step_and_has_the_type_field', async () => {
    await show(dims({ position: { key: 'depth', entry: null }, empty_count: 3, steps: FOUR }));
    const shown = card()!;
    expect(within(shown).getByText('2 of 4')).toHaveClass('mt-caps');
    expect(within(shown).getByText('Depth')).toHaveClass('mt-card-name');
    expect(within(shown).getByText('Across the top, front to back.')).toBeInTheDocument();
    expect(cardValue()).toBe('— cm');
    const type = within(shown).getByRole('textbox', { name: 'Type a value in cm' });
    expect(type).toHaveAttribute('placeholder', 'cm');
  });

  it('mt2_c6b_a_typed_value_is_sent_and_the_field_clears_on_its_write', async () => {
    const before = dims({ position: { key: 'depth', entry: null }, empty_count: 3, steps: FOUR });
    vi.mocked(measuringType).mockImplementation(async () => ({ ...before, rev: ++rev }));
    await show(before);
    const type = screen.getByRole('textbox', { name: 'Type a value in cm' });
    fireEvent.change(type, { target: { value: '45,5' } });
    await act(async () => { fireEvent.keyDown(type, { key: 'Enter' }); });
    expect(measuringType).toHaveBeenCalledWith(3, 'depth', null, '45,5');
    // The answer has no write for the step yet: the text stays.
    expect(type).toHaveValue('45,5');
    await send(dims({ phase: 'reviewing', position: { key: 'depth', entry: null }, empty_count: 2, steps: FOUR.map(s => s.index === 1 ? { ...s, value: '45.5' } : s), last_write: { key: 'depth', entry: null, value: '45.5', rev: 7 } }));
    expect(screen.getByRole('textbox', { name: 'Type a value in cm' })).toHaveValue('');
  });

  it('mt2_c6c_no_save_skip_retake_confirm_or_cancel_and_no_line_under_the_reading', async () => {
    const list = stepOf({ index: 2, label: 'Extensions', kind: 'decimal_list', count: null, entries: [] });
    const phases: Partial<Run>[] = [
      { phase: 'ready', position: { key: 'depth', entry: null }, steps: FOUR },
      { phase: 'reviewing', position: { key: 'width', entry: null }, steps: FOUR, last_write: { key: 'width', entry: null, value: '120', rev: 1 } },
      { phase: 'asking_count', position: { key: 'extensions', entry: null }, steps: [FOUR[0], FOUR[1], list] },
      { phase: 'at_done', position: null, steps: FOUR },
    ];
    await show(dims(phases[0]));
    for (const phase of phases) {
      await send(dims(phase));
      for (const name of ['Save', 'Skip', 'Retake', 'Confirm', 'Cancel']) expect(screen.queryByRole('button', { name: new RegExp(`^${name}`) })).toBeNull();
      expect(screen.queryByText(/Taken|Press the tape|Press again/)).toBeNull();
    }
    // The ready card holds exactly: n of N, name, value with cm, hint, Type.
    await send(dims(phases[0]));
    expect(card()!.textContent).toBe('2 of 4Depth— cmAcross the top, front to back.Type');
  });
});

describe('MT2·C7 typing, notices, the move', () => {
  it('mt2_c7a_a_write_types_in_60_ms_a_digit_once_per_rev', async () => {
    vi.useFakeTimers();
    const written = FOUR.map(s => s.index === 0 ? { ...s, value: '121' } : s);
    await show(dims({ phase: 'reviewing', position: { key: 'width', entry: null }, steps: written, last_write: { key: 'width', entry: null, value: '121', rev: 10 } }));
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(cardValue()).toBe('1 cm');
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(cardValue()).toBe('12 cm');
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(cardValue()).toBe('121 cm');
    await send(dims({ phase: 'reviewing', position: { key: 'width', entry: null }, steps: written, last_write: { key: 'width', entry: null, value: '121', rev: 10 } }));
    expect(cardValue()).toBe('121 cm');
    await act(async () => { vi.advanceTimersByTime(60); });
    expect(cardValue()).toBe('121 cm');
  });

  it('mt2_c7b_a_notice_shows_once_for_1_6_s_where_the_value_is', async () => {
    vi.useFakeTimers();
    const notice = { id: 4, code: 'properties' as const, text: 'Continue to measure first' };
    await show(dims({ position: { key: 'depth', entry: null }, steps: FOUR, notice }));
    expect(within(card()!).getByRole('status')).toHaveTextContent('Continue to measure first');
    expect(cardValue()).toBe('Continue to measure first');
    await act(async () => { vi.advanceTimersByTime(1_599); });
    expect(cardValue()).toBe('Continue to measure first');
    await act(async () => { vi.advanceTimersByTime(1); });
    expect(cardValue()).toBe('— cm');
    await send(dims({ position: { key: 'depth', entry: null }, steps: FOUR, notice }));
    expect(screen.queryByText('Continue to measure first')).toBeNull();
  });

  it('mt2_c7c_the_card_moves_with_its_transition_and_the_list_waits_for_scrolling', async () => {
    vi.useFakeTimers();
    const scrollTo = vi.fn();
    HTMLElement.prototype.scrollTo = scrollTo as unknown as typeof HTMLElement.prototype.scrollTo;
    const written = FOUR.map(s => s.index === 0 ? { ...s, value: '121' } : s);
    await show(dims({ phase: 'reviewing', position: { key: 'width', entry: null }, steps: written }));
    expect(card()).not.toHaveClass('mt-card-enter');
    scrollTo.mockClear();
    fireEvent.wheel(document.querySelector('.mt-list')!);
    await send(dims({ phase: 'ready', position: { key: 'depth', entry: null }, steps: written }));
    expect(within(card()!).getByText('Depth')).toBeInTheDocument();
    expect(card()).toHaveClass('mt-card-enter');
    await act(async () => { vi.advanceTimersByTime(999); });
    expect(scrollTo).not.toHaveBeenCalled();
    await act(async () => { vi.advanceTimersByTime(1); });
    expect(scrollTo).toHaveBeenCalledWith(expect.objectContaining({ behavior: 'smooth' }));
  });
});

describe('MT2·C8 the count question', () => {
  const asking = (count: number | null) => dims({
    phase: 'asking_count', position: { key: 'extensions', entry: null },
    steps: [stepOf({ index: 0, label: 'Extensions', kind: 'decimal_list', count, entries: [] }), stepOf({ index: 1, label: 'Width' })],
  });

  it('mt2_c8a_the_card_asks_how_many', async () => {
    await show(asking(2));
    const shown = card()!;
    expect(within(shown).getByText('How many extensions?')).toBeInTheDocument();
    expect(within(shown).getByRole('textbox', { name: 'How many extensions?' })).toHaveValue('2');
    expect(within(shown).getByRole('button', { name: 'One fewer extensions' })).toBeInTheDocument();
    expect(within(shown).getByRole('button', { name: 'One more extensions' })).toBeInTheDocument();
  });

  it('mt2_c8b_plus_twice_is_sent_once_800_ms_after_the_last_click', async () => {
    vi.useFakeTimers();
    vi.mocked(measuringCount).mockImplementation(() => new Promise(() => undefined));
    await show(asking(2));
    fireEvent.click(screen.getByRole('button', { name: 'One more extensions' }));
    fireEvent.click(screen.getByRole('button', { name: 'One more extensions' }));
    expect(screen.getByRole('textbox', { name: 'How many extensions?' })).toHaveValue('4');
    await act(async () => { vi.advanceTimersByTime(799); });
    expect(measuringCount).not.toHaveBeenCalled();
    await act(async () => { vi.advanceTimersByTime(1); });
    expect(measuringCount).toHaveBeenCalledTimes(1);
    expect(measuringCount).toHaveBeenCalledWith(3, 'extensions', 4);
    await act(async () => { vi.advanceTimersByTime(2_000); });
    expect(measuringCount).toHaveBeenCalledTimes(1);
  });

  it('mt2_c8c_a_typed_count_is_sent_on_enter', async () => {
    vi.mocked(measuringCount).mockImplementation(() => new Promise(() => undefined));
    await show(asking(null));
    const field = screen.getByRole('textbox', { name: 'How many extensions?' });
    fireEvent.change(field, { target: { value: '3' } });
    fireEvent.keyDown(field, { key: 'Enter' });
    expect(measuringCount).toHaveBeenCalledTimes(1);
    expect(measuringCount).toHaveBeenCalledWith(3, 'extensions', 3);
  });
});

describe('MT2·C9 Done', () => {
  it('mt2_c9a_done_says_how_many_are_empty_and_ends_the_run', async () => {
    vi.mocked(measuringDone).mockImplementation(() => new Promise(() => undefined));
    await show(dims({ position: { key: 'depth', entry: null }, steps: FOUR, empty_count: 2 }));
    const done = screen.getByRole('button', { name: 'Done' });
    expect(done).toHaveClass('mt-dark-button');
    expect(done.parentElement).toHaveTextContent('Done2 not measured');
    fireEvent.click(done);
    expect(measuringDone).toHaveBeenCalledWith(3);
  });

  it('mt2_c9b_at_done_done_has_the_focus_and_no_card_is_current', async () => {
    await show(dims({ phase: 'at_done', position: null, steps: FOUR, empty_count: 0 }));
    const done = screen.getByRole('button', { name: 'Done' });
    expect(done).toHaveFocus();
    expect(done).toHaveAttribute('data-focus', 'true');
    expect(card()).toBeNull();
  });
});
