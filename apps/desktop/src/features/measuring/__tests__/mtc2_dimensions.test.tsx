/**
 * MTC2·C3 (the not-measured mark), MTC2·C6(c) (Start over in the ⋯ menu) and MTC2·C5 (no "same key" warning with the
 * popup open over the workspace's Dimensions strip) — `plans/MTC2_mac_corrections.md` U1; book 10I §Corrections 4, 8.
 * The popup host with the measuring services mocked; snapshots arrive through the mocked `onMeasuringChanged`.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(), illustrationPointsGet: vi.fn(() => new Promise(() => undefined)),
  onIllustrationsChanged: vi.fn(async () => () => undefined),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { illustrationsList } from '@/services/illustrations';
import { measuringDrawingsGet, measuringStartOver, measuringType, type MeasuringDrawings, type MeasuringSnapshot } from '@/services/measuring';
import { DimensionsStrip } from '@/features/workspace/DimensionsStrip';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
let rev = 9000;
const dims = (run: Partial<Run>) => snapshotOf({ rev: ++rev, run: { run_id: 3, page: 'dimensions', phase: 'ready', ...run } });
async function show(snapshot: MeasuringSnapshot) {
  render(<MeasuringHost />);
  await act(async () => { emitMeasuring(snapshot); });
}
const rows = () => Array.from(document.querySelectorAll<HTMLButtonElement>('.mt-row'));

describe('MTC2·C3 the not-measured mark', () => {
  it('mtc2_c3_exactly_the_unmeasured_row_shows_not_measured_with_the_dot_and_done_counts_it', async () => {
    const steps = [
      stepOf({ index: 0, label: 'Width', value: '120', measured: true }),
      stepOf({ index: 1, label: 'Depth', value: null, measured: false }),
      stepOf({ index: 2, label: 'Height', value: '76', measured: true }),
      stepOf({ index: 3, label: 'Leg gap', value: '139', measured: true }),
    ];
    // The current step is Height (measured); Depth is the one left empty.
    await show(dims({ position: { key: 'height', entry: null }, steps, empty_count: 1 }));
    const marked = rows().filter(row => row.querySelector('.mt-row-missing'));
    expect(marked).toHaveLength(1);
    expect(marked[0]).toHaveTextContent('Depth');
    const mark = marked[0].querySelector('.mt-row-missing')!;
    expect(mark).toHaveTextContent(/^Not measured$/);
    expect(mark.querySelector('.mt-row-missing-dot')).not.toBeNull();
    expect(screen.getAllByText('Not measured')).toHaveLength(1);
    // At Done the note counts it.
    await act(async () => { emitMeasuring(dims({ phase: 'at_done', position: null, steps, empty_count: 1 })); });
    expect(screen.getByText('1 not measured')).toHaveClass('mt-done-note');
    expect(screen.getAllByText('Not measured')).toHaveLength(1);
  });
});

describe('MTC2·C6 Start over', () => {
  const openMenu = async () => {
    fireEvent.click(screen.getByRole('button', { name: 'More options' }));
    return screen.findByRole('dialog', { name: 'More options' });
  };

  it('mtc2_c6c_start_over_asks_then_calls_once_and_the_first_step_is_the_card', async () => {
    const measured = [stepOf({ index: 0, label: 'Width', value: '78', measured: true }), stepOf({ index: 1, label: 'Depth' })];
    const cleared = [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' })];
    vi.mocked(measuringStartOver).mockImplementation(async () => dims({ position: { key: 'width', entry: null }, steps: cleared, empty_count: 2 }));
    await show(dims({ position: { key: 'depth', entry: null }, steps: measured, empty_count: 1 }));
    const menu = await openMenu();
    fireEvent.click(within(menu).getByRole('button', { name: 'Start over…' }));
    const confirm = await screen.findByRole('dialog', { name: 'Clear all dimensions and start from the first? You can undo it.' });
    expect(within(confirm).getByRole('button', { name: 'Cancel' })).toBeInTheDocument();
    expect(measuringStartOver).not.toHaveBeenCalled();
    await act(async () => { fireEvent.click(within(confirm).getByRole('button', { name: 'Start over' })); });
    expect(measuringStartOver).toHaveBeenCalledTimes(1);
    expect(measuringStartOver).toHaveBeenCalledWith(3);
    const card = document.querySelector<HTMLElement>('.mt-card')!;
    expect(card.querySelector('.mt-card-name')).toHaveTextContent('Width');
    expect(card.querySelector('.mt-card-value')).toHaveTextContent('— cm');
  });

  it('mtc2_c6c_cancel_calls_nothing_and_with_nothing_measured_the_entry_is_disabled', async () => {
    await show(dims({ position: { key: 'depth', entry: null }, steps: [stepOf({ index: 0, label: 'Width', value: '78', measured: true }), stepOf({ index: 1, label: 'Depth' })], empty_count: 1 }));
    fireEvent.click(within(await openMenu()).getByRole('button', { name: 'Start over…' }));
    const confirm = await screen.findByRole('dialog', { name: 'Clear all dimensions and start from the first? You can undo it.' });
    fireEvent.click(within(confirm).getByRole('button', { name: 'Cancel' }));
    expect(measuringStartOver).not.toHaveBeenCalled();
    cleanup();

    await show(dims({ position: { key: 'width', entry: null }, steps: [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' })], empty_count: 2 }));
    expect(within(await openMenu()).getByRole('button', { name: 'Start over…' })).toBeDisabled();
    cleanup();

    // On Properties the entry is not offered.
    await show(snapshotOf({ rev: ++rev, run: { run_id: 3, page: 'properties' } }));
    expect(within(await openMenu()).queryByRole('button', { name: 'Start over…' })).toBeNull();
  });
});

describe('MTC2·C5 no duplicate keys', () => {
  const card = (viewId: number, shot: number, partial: Partial<IllustrationCard> = {}): IllustrationCard => ({
    illustration_id: viewId * 10 + shot, view_id: viewId, name: viewId === 1 ? 'Front' : 'Side', shot, detail_of: null, state: 'to_check',
    approved: false, approved_by_publish: false, reason: null, webp_path: `/d/${viewId}-${shot}.webp`, other_attempt: false, unplaced: [],
    corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null, ...partial,
  } as IllustrationCard);

  it('mtc2_c5_the_popup_over_a_workspace_with_views_1_and_2_warns_of_no_same_key', async () => {
    const errors = vi.spyOn(console, 'error');
    // Views 1 and 2, each listed for two shots, and a line left out of two parts: ids repeat inside one list.
    vi.mocked(illustrationsList).mockResolvedValue({ needs_approval: false, item_type: 'table', cards: [
      card(1, 1, { left_out: [{ line_id: 1, name: 'Extension 1' }, { line_id: 1, name: 'Extension 2' }] }), card(2, 1), card(1, 2), card(2, 2),
    ] } as never);
    vi.mocked(measuringDrawingsGet).mockResolvedValue({ views: [
      { view_id: 1, view_name: 'Front', drawing: { path: '/ex/1.png', sha: 'a', width: 1600, height: 1235 },
        lines: [{ line_id: 1, dimension_id: 101, a: { x: 0.1, y: 0.2, words: null }, b: { x: 0.9, y: 0.2, words: null } },
          { line_id: 2, dimension_id: 102, a: { x: 0.9, y: 0.2, words: null }, b: { x: 0.9, y: 0.8, words: null } }] },
      { view_id: 2, view_name: 'Side', drawing: { path: '/ex/2.png', sha: 'b', width: 1000, height: 1000 },
        lines: [{ line_id: 3, dimension_id: 103, a: { x: 0.1, y: 0.5, words: null }, b: { x: 0.9, y: 0.5, words: null } }] },
    ] } as MeasuringDrawings);
    const steps = [
      stepOf({ index: 0, label: 'Width', dimension_id: 101, drawing: { view_id: 1, view_name: 'Front', line_id: 1 } }),
      stepOf({ index: 1, label: 'Height', dimension_id: 102, drawing: { view_id: 1, view_name: 'Front', line_id: 2 } }),
      stepOf({ index: 2, label: 'Depth', dimension_id: 103, drawing: { view_id: 2, view_name: 'Side', line_id: 3 } }),
    ];
    render(<><DimensionsStrip sessionId={7} /><MeasuringHost /></>);
    await act(async () => { emitMeasuring(dims({ position: { key: 'width', entry: null }, steps, empty_count: 3 })); });
    // The popup is modal (the strip behind it is hidden from the accessibility tree): the cards by their class.
    await waitFor(() => expect(document.querySelectorAll('.dimension-card')).toHaveLength(4));
    // Measure one step: type Width.
    const written = steps.map((s, i) => (i === 0 ? { ...s, value: '121', measured: true } : s));
    vi.mocked(measuringType).mockResolvedValue(dims({ phase: 'reviewing', position: { key: 'width', entry: null }, steps: written, empty_count: 2,
      last_write: { key: 'width', entry: null, value: '121', rev: 0 } }));
    const field = screen.getByRole('textbox', { name: 'Type a value in cm' });
    fireEvent.change(field, { target: { value: '121' } });
    await act(async () => { fireEvent.keyDown(field, { key: 'Enter' }); });
    await act(async () => { emitMeasuring(dims({ position: { key: 'height', entry: null }, steps: written, empty_count: 2 })); });
    expect(measuringType).toHaveBeenCalledTimes(1);
    const same = errors.mock.calls.filter(call => call.some(part => String(part).includes('same key')));
    expect(same).toEqual([]);
  });
});
