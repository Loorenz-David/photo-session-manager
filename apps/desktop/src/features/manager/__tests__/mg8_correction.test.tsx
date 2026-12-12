import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Correction } from '@/services/work';

// MG8·U2 (plan MG8_search_and_correction_screens; book 09D §8, MC-MG13 §4, MC-MG15 §2, card 7; master_plan_manager.md
// §4.6, §4.9, D10): "Time on this item was wrong…" in a session's ⋯ menu and its dialog. Rows MG8·C6, C7, C9(b), at
// `<SessionActionsMenu />`; the commands are mocked at `services/work.ts` (never the network).

vi.mock('@/services/work', () => ({
  workItem: vi.fn(), workCorrect: vi.fn(), workCorrectionGet: vi.fn(), workCorrectionStop: vi.fn(async () => undefined),
}));
vi.mock('@/services/sessions', async original => ({
  ...(await original<typeof import('@/services/sessions')>()),
  sessionDeletePreview: vi.fn(), sessionFilesMisplaced: vi.fn(async () => 0),
}));
const changed: { handler: (() => void) | null } = { handler: null };
vi.mock('@/services/events', async original => ({
  ...(await original<typeof import('@/services/events')>()),
  onWorkChanged: vi.fn(async (handler: () => void) => { changed.handler = handler; return () => { changed.handler = null; }; }),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { SessionActionsMenu } from '@/features/sessions/DeleteSession';
import { sessionDeletePreview } from '@/services/sessions';
import { workCorrect, workCorrectionGet, workCorrectionStop, workItem } from '@/services/work';
import { HeldList } from '../HeldList';

// Radix menus open on a primary-button pointer press (jsdom has no PointerEvent).
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.pointerType = init.pointerType ?? 'mouse';
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

const MENU = 'Time on this item was wrong…';
const BODY = "Manager will stop using the photography time it recorded for PSMT-01 and use the typical time instead. This can't be undone.";
const answer = (state: string): Correction => ({ state, phase: null });

beforeEach(() => {
  vi.mocked(workItem).mockResolvedValue({ correctable: true });
  vi.mocked(sessionDeletePreview).mockResolvedValue({ session_id: 7, sku: 'PSMT-01', title: 'Green armchair', item_type: 'Armchair', photos: 2, published: true, archived: false, active: false });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); changed.handler = null; });

/** Opens session 7's ⋯ menu and waits for its entries. */
async function openMenu() {
  fireEvent.pointerDown(screen.getByRole('button', { name: 'Session actions' }), { button: 0 });
  await screen.findByRole('menuitem', { name: 'Delete session…' });
  await waitFor(() => expect(workItem).toHaveBeenCalled());
}
/** Session 7's menu → "Time on this item was wrong…" → the dialog, its sentence naming the SKU. */
async function openDialog() {
  const view = render(<SessionActionsMenu sessionId={7} onDeleted={() => undefined} />);
  await openMenu();
  fireEvent.click(await screen.findByRole('menuitem', { name: MENU }));
  await screen.findByText(BODY);
  return view;
}

it('mg8_c6a_the_correction_is_offered_only_when_it_can_work', async () => {
  const view = render(<SessionActionsMenu sessionId={7} onDeleted={() => undefined} />);
  await openMenu();
  expect(await screen.findByRole('menuitem', { name: MENU })).toBeInTheDocument();
  expect(workItem).toHaveBeenCalledWith(7);
  view.unmount();

  vi.mocked(workItem).mockClear().mockResolvedValue({ correctable: false });
  render(<SessionActionsMenu sessionId={7} onDeleted={() => undefined} />);
  await openMenu();
  await act(async () => { await Promise.resolve(); });
  expect(screen.queryByRole('menuitem', { name: MENU })).not.toBeInTheDocument();
  expect(screen.getByRole('menuitem', { name: 'Delete session…' })).toBeInTheDocument();
});

it('mg8_c7a_confirming_marks_the_time_once_and_says_what_manager_will_do', async () => {
  vi.mocked(workCorrect).mockResolvedValue(answer('done'));
  await openDialog();
  const dialog = screen.getByRole('dialog');
  expect(dialog).toHaveTextContent('Time on this item was wrong?');
  expect(dialog).toHaveTextContent(BODY);
  expect(screen.getByRole('button', { name: 'Cancel' })).toBeInTheDocument();
  expect(workCorrect).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  expect(await screen.findByText('Manager will use the typical time')).toBeInTheDocument();
  expect(workCorrect).toHaveBeenCalledExactlyOnceWith(7);
  expect(screen.queryByRole('button', { name: 'Mark time as wrong' })).not.toBeInTheDocument();
});

it('mg8_c7b_no_time_and_failed_have_their_own_words', async () => {
  vi.mocked(workCorrect).mockResolvedValue(answer('no_time'));
  const view = await openDialog();
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  expect(await screen.findByText('Manager has no time for this item')).toBeInTheDocument();
  expect(screen.queryByText('Manager unavailable')).not.toBeInTheDocument();
  view.unmount();

  vi.mocked(workCorrect).mockResolvedValue(answer('failed'));
  await openDialog();
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  expect(await screen.findByText('Manager unavailable')).toBeInTheDocument();
  expect(screen.queryByText('Manager has no time for this item')).not.toBeInTheDocument();
});

it('mg8_c7c_waking_waits_and_shows_the_answer_when_it_changes', async () => {
  vi.mocked(workCorrect).mockResolvedValue(answer('waking'));
  vi.mocked(workCorrectionGet).mockResolvedValue(answer('done'));
  await openDialog();
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  expect(await screen.findByText('Starting Manager…')).toBeInTheDocument();
  expect(workCorrectionGet).not.toHaveBeenCalled();
  await waitFor(() => expect(changed.handler).not.toBeNull());
  await act(async () => { changed.handler?.(); });
  expect(await screen.findByText('Manager will use the typical time')).toBeInTheDocument();
  expect(screen.queryByText('Starting Manager…')).not.toBeInTheDocument();
  expect(workCorrectionGet).toHaveBeenCalledExactlyOnceWith(7);
  expect(workCorrect).toHaveBeenCalledTimes(1);
});

it('mg8_c7d_cancel_sends_nothing_and_closing_while_waking_stops_the_wait', async () => {
  const view = await openDialog();
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(workCorrect).not.toHaveBeenCalled();
  expect(workCorrectionStop).not.toHaveBeenCalled();
  view.unmount();

  vi.mocked(workCorrect).mockResolvedValue(answer('waking'));
  await openDialog();
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  await screen.findByText('Starting Manager…');
  fireEvent.click(screen.getByRole('button', { name: 'Close' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(workCorrectionStop).toHaveBeenCalledExactlyOnceWith(7);
});

it('mg8_c9b_the_dialog_and_the_held_list_are_kit_parts_without_inline_colour', async () => {
  vi.mocked(workCorrect).mockResolvedValue(answer('done'));
  await openDialog();
  const dialog = screen.getByRole('dialog');
  expect(dialog).toHaveClass('sk-dialog');
  expect(screen.getByRole('button', { name: 'Mark time as wrong' })).toHaveClass('sk-primary-button');
  expect(screen.getByRole('button', { name: 'Cancel' })).toHaveClass('sk-quiet-button');
  fireEvent.click(screen.getByRole('button', { name: 'Mark time as wrong' }));
  expect((await screen.findByText('Manager will use the typical time')).closest('.sk-status-pill')).not.toBeNull();
  expect(dialog.querySelectorAll('[style]')).toHaveLength(0);

  const held = render(<HeldList held={[{ sku: 'PSMT-02', reason: 'key_refused' }]} />);
  const list = held.container.querySelector('.sk-item-list');
  expect(list).not.toBeNull();
  expect(list).toHaveTextContent('PSMT-02 · Manager refused the key');
  expect(held.container.querySelectorAll('[style]')).toHaveLength(0);
});
