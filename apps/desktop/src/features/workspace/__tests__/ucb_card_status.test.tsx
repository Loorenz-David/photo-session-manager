import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';

const listeners: Array<(sessionId: number) => void> = [];

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => { listeners.push(handler); return () => undefined; }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustrationDraw, illustrationRedraw, illustrationSendBack, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
beforeEach(() => { listeners.length = 0; });
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.useRealTimers(); });

function card(partial: Partial<IllustrationCard>): IllustrationCard {
  return {
    illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null,
    webp_path: '/data/illustrations/ab/ab12.webp', other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: 11, style_note: null,
    ...partial,
  };
}
const strip = (cards: IllustrationCard[]): IllustrationsView => ({ needs_approval: true, item_type: 'Dining tables', cards });

function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id - 10, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}

async function showCard(shown: IllustrationCard) {
  list.mockResolvedValue(strip([shown]));
  render(
    <PhotoPanel photos={[photo(11)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  return screen.findByRole('article', { name: shown.name });
}
const frontCard = () => screen.getByRole('article', { name: 'Front' });
const actions = (within_: HTMLElement) => Array.from(within_.querySelectorAll<HTMLElement>('.dimension-card-actions button, .dimension-stage-actions button')).map(button => button.textContent);
/** The bridge's `illustrations_changed` for session 7, with the list answering `cards`. */
async function changed(cards: IllustrationCard[]) {
  await waitFor(() => expect(listeners.length).toBeGreaterThan(0));
  list.mockResolvedValue(strip(cards));
  await act(async () => listeners.forEach(handler => handler(7)));
}
const openLarge = async () => {
  fireEvent.click(within(frontCard()).getByRole('button', { name: 'Open Front' }));
  return screen.findByRole('dialog', { name: 'Front drawing' });
};
const busy = (state: 'drawing' | 'waiting') => ({ code: 'illustration_busy', message: `illustration_busy: ${state}`, data: { state } });

it('ucb_c2a_queued_card_says_its_place_in_line', async () => {
  const shown = await showCard(card({ state: 'queued', queue_before: 2 }));
  expect(within(shown).getByText('Waiting · 2 before it')).toHaveClass('dimension-card-state');
  expect(within(shown).queryByTestId('progress-dots')).toBeNull();
  expect(within(shown).queryByText('Drawing…')).toBeNull();
  expect(actions(shown)).toEqual(['Cancel', 'Use another shot']);
});

it('ucb_c2b_next_in_line_then_drawing', async () => {
  const shown = await showCard(card({ state: 'queued', queue_before: 0 }));
  expect(within(shown).getByText('Waiting · next')).toBeInTheDocument();
  expect(within(shown).queryByTestId('progress-dots')).toBeNull();
  await changed([card({ state: 'drawing' })]);
  const now = frontCard();
  await waitFor(() => expect(within(now).getByText('Drawing…')).toBeInTheDocument());
  expect(within(now).queryByText('Waiting · next')).toBeNull();
  expect(within(now).getByTestId('progress-dots')).toBeInTheDocument();
  expect(actions(now)).toEqual(['Cancel']);
});

it('ucb_c2c_large_view_says_the_same_words', async () => {
  await showCard(card({ state: 'queued', queue_before: 0 }));
  const view = await openLarge();
  expect(within(view).getByText('Waiting · next')).toBeInTheDocument();
  expect(within(view).queryByTestId('progress-dots')).toBeNull();
  await changed([card({ state: 'drawing' })]);
  await waitFor(() => expect(within(view).getByText('Drawing…')).toBeInTheDocument());
  expect(within(view).getByTestId('progress-dots')).toBeInTheDocument();
  expect(within(view).queryByText('Waiting · next')).toBeNull();
  expect(within(frontCard()).getByText('Drawing…')).toBeInTheDocument();
});

it('ucb_c3a_refused_redraw_says_already_drawing', async () => {
  vi.mocked(illustrationRedraw).mockRejectedValueOnce(busy('drawing'));
  const shown = await showCard(card({}));
  fireEvent.click(within(shown).getByRole('button', { name: 'Redraw' }));
  expect(await within(frontCard()).findByText('Already drawing')).toBeInTheDocument();
  expect(within(frontCard()).getByText('To check')).toHaveClass('dimension-pill');
  expect(frontCard()).toHaveAttribute('data-state', 'to_check');
  expect(within(frontCard()).queryByText('Waiting…')).toBeNull();
  expect(within(frontCard()).getByRole('button', { name: 'Redraw' })).toBeEnabled();
});

it('ucb_c3b_refused_draw_and_send_back', async () => {
  vi.mocked(illustrationDraw).mockRejectedValueOnce(busy('waiting'));
  const shown = await showCard(card({ state: 'removed', webp_path: null }));
  fireEvent.click(within(shown).getByRole('button', { name: 'Draw' }));
  expect(await within(frontCard()).findByText('Already waiting')).toBeInTheDocument();
  expect(illustrationDraw).toHaveBeenCalledWith(7, 1);
  cleanup();

  vi.mocked(illustrationSendBack).mockRejectedValueOnce(busy('drawing'));
  const again = await showCard(card({}));
  fireEvent.click(within(again).getByRole('button', { name: 'Send back' }));
  const popover = await screen.findByRole('dialog', { name: 'Send back to the illustrator' });
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'the left armrest is missing' } });
  fireEvent.click(within(popover).getByRole('button', { name: 'Send back' }));
  expect(await within(popover).findByRole('alert')).toHaveTextContent('Already drawing');
});

it('ucb_c3c_refusal_words_go_on_the_next_change_message', async () => {
  vi.mocked(illustrationRedraw).mockRejectedValueOnce(busy('drawing'));
  const shown = await showCard(card({}));
  fireEvent.click(within(shown).getByRole('button', { name: 'Redraw' }));
  expect(await within(frontCard()).findByText('Already drawing')).toBeInTheDocument();
  await changed([card({})]);
  await waitFor(() => expect(within(frontCard()).queryByText('Already drawing')).toBeNull());
  expect(within(frontCard()).getByText('To check')).toBeInTheDocument();
});

it('ucb_c3c_refusal_words_go_after_4_seconds', async () => {
  vi.mocked(illustrationRedraw).mockRejectedValueOnce(busy('waiting'));
  const shown = await showCard(card({}));
  vi.useFakeTimers();
  await act(async () => { fireEvent.click(within(shown).getByRole('button', { name: 'Redraw' })); });
  expect(within(frontCard()).getByText('Already waiting')).toBeInTheDocument();
  await act(async () => { vi.advanceTimersByTime(3900); });
  expect(within(frontCard()).getByText('Already waiting')).toBeInTheDocument();
  await act(async () => { vi.advanceTimersByTime(200); });
  expect(within(frontCard()).queryByText('Already waiting')).toBeNull();
});

it('ucb_c4a_accepted_redraw_says_waiting_at_once', async () => {
  vi.mocked(illustrationRedraw).mockImplementationOnce(() => new Promise(() => undefined));
  await showCard(card({}));
  const view = await openLarge();
  fireEvent.click(within(frontCard()).getByRole('button', { name: 'Redraw' }));
  expect(await within(frontCard()).findByText('Waiting…')).toBeInTheDocument();
  expect(within(view).getByText('Waiting…')).toBeInTheDocument();
  expect(illustrationRedraw).toHaveBeenCalledTimes(1);
  expect(illustrationRedraw).toHaveBeenCalledWith(21);
});

it('ucb_c4b_the_list_answers_queued_and_its_place_replaces_waiting', async () => {
  vi.mocked(illustrationRedraw).mockImplementationOnce(() => new Promise(() => undefined));
  const shown = await showCard(card({}));
  fireEvent.click(within(shown).getByRole('button', { name: 'Redraw' }));
  expect(await within(frontCard()).findByText('Waiting…')).toBeInTheDocument();
  await changed([card({ state: 'queued', queue_before: 0 })]);
  await waitFor(() => expect(within(frontCard()).getByText('Waiting · next')).toBeInTheDocument());
  expect(within(frontCard()).queryByText('Waiting…')).toBeNull();
});

it('ucb_c4c_a_busy_refusal_replaces_waiting_and_the_stored_state_shows', async () => {
  let refuse: (cause: unknown) => void = () => undefined;
  vi.mocked(illustrationRedraw).mockImplementationOnce(() => new Promise((_, reject) => { refuse = reject; }));
  const shown = await showCard(card({}));
  fireEvent.click(within(shown).getByRole('button', { name: 'Redraw' }));
  expect(await within(frontCard()).findByText('Waiting…')).toBeInTheDocument();
  await act(async () => refuse(busy('drawing')));
  expect(within(frontCard()).queryByText('Waiting…')).toBeNull();
  expect(within(frontCard()).getByText('Already drawing')).toBeInTheDocument();
  expect(within(frontCard()).getByText('To check')).toHaveClass('dimension-pill');
  expect(actions(frontCard())).toEqual(['Approve', 'Place points', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
});
