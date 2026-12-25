/**
 * DS13·C1–C5 — New session goes on into measuring on the Mac (`plans/DS13_sequence_on_mac.md`; book 10I rules 17, 18, 21,
 * MC-MT15, MC-MT18, MC-MT19). C1–C2 mount the New session window as `App` does (it closes on `onOpened`) beside the
 * popup host, with the services mocked at the boundary the window crosses; C3–C5 mount the popup host and drive the
 * run's snapshots through the mocked `measuring_changed`, as the window bridge receives them.
 */
import '@testing-library/jest-dom/vitest';
import { useState } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => ({ ...(await import('./serviceMock')).measuringMock(), sessionSequenceBegin: vi.fn() }));
vi.mock('@/services/dimensionGuide', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/dimensionGuide')>()), dimensionGuideGet: vi.fn(() => new Promise(() => undefined)) }));
vi.mock('@/services/items', () => ({ nextSku: vi.fn(async () => 'SKU-7'), searchItems: vi.fn(), searchItemsShop: vi.fn(async () => []), createItem: vi.fn(), adoptItem: vi.fn(), refreshItem: vi.fn(), listItemTypes: vi.fn(async () => ['Sideboard', 'Chair']) }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), createSession: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/attributes')>()), getForm: vi.fn(), setAttributeValue: vi.fn() }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { toast } from 'sonner';
import { createItem, searchItems, type Item } from '@/services/items';
import { createSession, ServiceError } from '@/services/sessions';
import { getForm } from '@/services/attributes';
import { measuringClose, measuringDone, sessionSequenceBegin, type MeasuringSnapshot } from '@/services/measuring';
import { NewSessionDialog } from '@/features/sessions/NewSessionDialog';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf } from './fixtures';
import { emitMeasuring, measuringEvents, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

type Run = NonNullable<MeasuringSnapshot['run']>;
const SESSION = 90;
const sideboard = (id: number): Item => ({ id, sku: `SKU-${id}`, title: 'Oak sideboard', item_type: 'Sideboard', folder_key: `SKU-${id}`, barcode: null, origin: 'local', external_id: null, created_at: 0, updated_at: 0 });
/** A New session run of the session, viewed by the Mac. */
const runOf = (partial: Partial<Run>) => snapshotOf({ rev: 10, run: { session_id: SESSION, origin: 'new_session', header: { item_type: 'Sideboard', id_line: 'SKU-9' }, ...partial } });
const WIDTH = stepOf({ index: 0, label: 'Width', required: true, blocks: true });
const ON_PROPERTIES = runOf({ page: 'properties', steps: [WIDTH], empty_count: 1, blocking: ['Width'] });
const ON_DIMENSIONS = runOf({ page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, steps: [WIDTH], empty_count: 1, blocking: ['Width'] });
const NO_RUN = snapshotOf({ rev: 10, run: null });

/** The window as `App` composes it: the New session window (closed once the session opens) and the popup host. */
const opened = vi.fn();
function Window() {
  const [open, setOpen] = useState(true);
  return <>
    <NewSessionDialog open={open} onOpenChange={setOpen} onOpened={id => { setOpen(false); opened(id); }} />
    <MeasuringHost />
  </>;
}
const popup = () => screen.queryByRole('dialog', { name: 'Sideboard' });
const newSessionWindow = () => screen.queryByRole('dialog', { name: 'New session' });

/** Picks the existing local item 9; `createSession` gives session 90. */
async function pickExisting() {
  vi.mocked(searchItems).mockResolvedValue([sideboard(9)]);
  vi.mocked(createSession).mockResolvedValue({ id: SESSION } as Awaited<ReturnType<typeof createSession>>);
  render(<Window />);
  fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: 'Oak sideboard' } });
  fireEvent.click(await screen.findByText('Oak sideboard'));
  await waitFor(() => expect(opened).toHaveBeenCalled());
}
/** Creates the new item "Walnut sideboard" (item 7, type Sideboard); `createSession` gives session 90. */
async function createNew() {
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(createItem).mockResolvedValue({ ...sideboard(7), title: 'Walnut sideboard' });
  vi.mocked(createSession).mockResolvedValue({ id: SESSION } as Awaited<ReturnType<typeof createSession>>);
  render(<Window />);
  fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: 'Walnut sideboard' } });
  fireEvent.click(await screen.findByText('Create “Walnut sideboard”'));
  await waitFor(() => expect(screen.getByLabelText('SKU')).toHaveValue('SKU-7'));
  fireEvent.change(screen.getByLabelText('Item type'), { target: { value: 'Sideboard' } });
  await waitFor(() => expect(screen.getByRole('button', { name: 'Create session' })).not.toBeDisabled());
  fireEvent.click(screen.getByRole('button', { name: 'Create session' }));
  await waitFor(() => expect(opened).toHaveBeenCalled());
}
const answer = (measuring: MeasuringSnapshot, page: 'properties' | 'dimensions' | 'session') =>
  vi.mocked(sessionSequenceBegin).mockResolvedValue({ page, measuring } as Awaited<ReturnType<typeof sessionSequenceBegin>>);

describe('DS13·C1 New session opens the session with the popup on the page the sequence answers', () => {
  it('ds13_c1a_a_picked_item_opens_on_properties', async () => {
    answer(ON_PROPERTIES, 'properties');
    await pickExisting();
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(SESSION, 'new_session');
    expect(opened).toHaveBeenCalledExactlyOnceWith(SESSION);
    await waitFor(() => expect(popup()).not.toBeNull());
    expect(within(popup()!).getByRole('heading', { name: 'Properties' })).toBeInTheDocument();
    expect(newSessionWindow()).toBeNull();
    expect(screen.queryByText('Properties for the shots')).toBeNull();
    expect(getForm).not.toHaveBeenCalled();
  });

  it('ds13_c1a_a_new_item_opens_on_properties', async () => {
    answer(ON_PROPERTIES, 'properties');
    await createNew();
    expect(createSession).toHaveBeenCalledExactlyOnceWith(7);
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(SESSION, 'new_session');
    expect(opened).toHaveBeenCalledExactlyOnceWith(SESSION);
    await waitFor(() => expect(popup()).not.toBeNull());
    expect(within(popup()!).getByRole('heading', { name: 'Properties' })).toBeInTheDocument();
    expect(newSessionWindow()).toBeNull();
    expect(screen.queryByText('Properties for the shots')).toBeNull();
  });

  it('ds13_c1b_the_answer_dimensions_opens_the_popup_on_dimensions', async () => {
    answer(ON_DIMENSIONS, 'dimensions');
    await pickExisting();
    await waitFor(() => expect(popup()).not.toBeNull());
    expect(within(popup()!).getByText('0 of 1 measured')).toBeInTheDocument();
    expect(within(popup()!).queryByRole('heading', { name: 'Properties' })).toBeNull();
    expect(opened).toHaveBeenCalledExactlyOnceWith(SESSION);
  });

  it('ds13_c1b_the_answer_session_opens_the_session_without_a_popup', async () => {
    answer(NO_RUN, 'session');
    await pickExisting();
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(SESSION, 'new_session');
    expect(opened).toHaveBeenCalledExactlyOnceWith(SESSION);
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
    expect(popup()).toBeNull();
    expect(newSessionWindow()).toBeNull();
  });
});

describe('DS13·C2 a failed sequence still opens the session', () => {
  it('ds13_c2_the_session_opens_the_error_shows_and_no_second_session_is_made', async () => {
    vi.mocked(sessionSequenceBegin).mockRejectedValue(new ServiceError({ code: 'session_changed', message: 'Another session is active', data: {} }));
    await pickExisting();
    expect(opened).toHaveBeenCalledExactlyOnceWith(SESSION);
    expect(toast.error).toHaveBeenCalledExactlyOnceWith('Another session is active');
    expect(createSession).toHaveBeenCalledExactlyOnceWith(9);
    expect(popup()).toBeNull();
  });
});

/** The popup host mounted and the window's bridge listening (its first read stays pending). */
async function host() {
  render(<MeasuringHost />);
  await waitFor(() => expect(measuringEvents.measuring.length).toBeGreaterThan(0));
}
const send = (snapshot: MeasuringSnapshot) => act(() => emitMeasuring(snapshot));
const DEPTH = (partial: Partial<ReturnType<typeof stepOf>> = {}) => stepOf({ index: 1, label: 'Depth', required: true, ...partial });
const MEASURED_WIDTH = stepOf({ index: 0, label: 'Width', value: '160', measured: true });
/** A run at Done: Width measured, Depth as given. */
const atDone = (rev: number, origin: Run['origin'], depth: ReturnType<typeof stepOf>, blocking: string[]) => snapshotOf({
  rev, run: { origin, page: 'dimensions', phase: 'at_done', position: null, steps: [MEASURED_WIDTH, depth], empty_count: depth.value == null ? 1 : 0, blocking },
});
const lastButton = (name: string) => screen.getByRole('button', { name });

describe('DS13·C3 Open session waits for the required values and names them', () => {
  it('ds13_c3_open_session_disabled_then_enabled_and_done_on_a_tool_run', async () => {
    await host();
    await send(atDone(10, 'new_session', DEPTH({ blocks: true }), ['Depth']));
    expect(lastButton('Open session')).toBeDisabled();
    expect(screen.getByText('Still needed: Depth')).toBeInTheDocument();
    await send(atDone(11, 'new_session', DEPTH({ value: '45', measured: true }), []));
    expect(lastButton('Open session')).toBeEnabled();
    expect(screen.queryByText(/Still needed/)).toBeNull();
    await send(atDone(12, 'tool', DEPTH({ blocks: true }), ['Depth']));
    expect(screen.queryByRole('button', { name: 'Open session' })).toBeNull();
    expect(lastButton('Done')).toBeEnabled();
    expect(screen.queryByText(/Still needed/)).toBeNull();
  });
});

describe('DS13·C4 × always opens the session; a refused Open session keeps the popup', () => {
  it('ds13_c4a_close_on_each_page_closes_the_popup', async () => {
    await host();
    for (const [rev, page] of [[10, 'properties'], [20, 'dimensions']] as const) {
      vi.mocked(measuringClose).mockResolvedValueOnce(snapshotOf({ rev: rev + 1, run: null }));
      await send(snapshotOf({ rev, run: { origin: 'new_session', page, phase: page === 'dimensions' ? 'ready' : null, position: page === 'dimensions' ? { key: 'depth', entry: null } : null, steps: [DEPTH({ blocks: true })], empty_count: 1, blocking: ['Depth'] } }));
      expect(screen.getByRole('dialog')).toBeInTheDocument();
      fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Close' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    }
    expect(measuringClose).toHaveBeenCalledTimes(2);
    expect(measuringDone).not.toHaveBeenCalled();
  });

  it('ds13_c4b_a_refused_open_session_keeps_the_popup_with_the_names', async () => {
    await host();
    vi.mocked(measuringDone).mockRejectedValue(new ServiceError({ code: 'values_missing', message: 'Still needed: Depth', data: { labels: 'Depth' } }));
    await send(atDone(10, 'new_session', DEPTH({ value: '45', measured: true }), []));
    fireEvent.click(lastButton('Open session'));
    await waitFor(() => expect(measuringDone).toHaveBeenCalledExactlyOnceWith(3));
    expect(await screen.findByRole('status')).toHaveTextContent('Still needed: Depth');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(toast.error).not.toHaveBeenCalled();
  });
});

describe('DS13·C5 Properties, required marks and the list-changed notice', () => {
  it('ds13_c5a_properties_with_nothing_left_to_measure_ends_in_open_session', async () => {
    await host();
    vi.mocked(measuringDone).mockResolvedValue(snapshotOf({ rev: 11, run: null }));
    await send(snapshotOf({ rev: 10, run: { origin: 'new_session', page: 'properties', steps: [MEASURED_WIDTH], empty_count: 0, blocking: [] } }));
    expect(screen.queryByRole('button', { name: 'Continue to measure' })).toBeNull();
    fireEvent.click(lastButton('Open session'));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(measuringDone).toHaveBeenCalledExactlyOnceWith(3);
  });

  it('ds13_c5b_a_required_step_is_marked_required', async () => {
    await host();
    // Depth is optional in the guide; the Mac marks it required (a drawing's size). Width is not.
    await send(snapshotOf({ rev: 10, run: { origin: 'new_session', page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, steps: [stepOf({ index: 0, label: 'Width' }), DEPTH({ blocks: true })], empty_count: 2, blocking: ['Depth'] } }));
    const depthRow = screen.getByRole('button', { name: /Depth/ });
    expect(depthRow).toHaveTextContent('Required');
    expect(document.querySelector('.mt-card')).not.toHaveTextContent('Required');
    await send(snapshotOf({ rev: 11, run: { origin: 'new_session', page: 'dimensions', phase: 'ready', position: { key: 'depth', entry: null }, steps: [stepOf({ index: 0, label: 'Width', value: '160', measured: true }), DEPTH({ blocks: true })], empty_count: 1, blocking: ['Depth'] } }));
    expect(document.querySelector('.mt-card')).toHaveTextContent('Required');
    expect(screen.getByRole('button', { name: /Width/ })).not.toHaveTextContent('Required');
  });

  it('ds13_c5c_the_steps_changed_notice_says_press_again', async () => {
    await host();
    await send(snapshotOf({
      rev: 10, run: {
        origin: 'new_session', page: 'dimensions', phase: 'ready', position: { key: 'depth', entry: null }, steps: [MEASURED_WIDTH, DEPTH({ blocks: true })], empty_count: 1, blocking: ['Depth'],
        notice: { id: 1, code: 'steps_changed', text: 'The list changed — press again' },
      },
    }));
    expect(within(document.querySelector('.mt-card') as HTMLElement).getByRole('status')).toHaveTextContent('The list changed — press again');
  });
});

beforeEach(() => { opened.mockReset(); });
