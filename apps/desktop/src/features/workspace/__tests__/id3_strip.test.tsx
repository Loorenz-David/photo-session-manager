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
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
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

import {
  illustrationApprove, illustrationCancel, illustrationCancelSource, illustrationDraw, illustrationRemove, illustrationUseOther, illustrationsList,
} from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
beforeEach(() => { listeners.length = 0; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

function card(partial: Partial<IllustrationCard>): IllustrationCard {
  return {
    illustration_id: null, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'waiting', approved: false, approved_by_publish: false, reason: null, webp_path: null,
    other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null, ...partial,
  };
}
const front = (partial: Partial<IllustrationCard> = {}) =>
  card({ illustration_id: 21, view_id: 1, name: 'Front', shot: 1, state: 'to_check', webp_path: '/data/illustrations/ab/ab12.webp', source_photo_id: 11, ...partial });
const side = (partial: Partial<IllustrationCard> = {}) =>
  card({ illustration_id: 22, view_id: 2, name: 'Side', shot: 2, state: 'to_check', webp_path: '/data/illustrations/cd/cd34.webp', source_photo_id: 12, ...partial });
const strip = (cards: IllustrationCard[], needs_approval = true): IllustrationsView => ({ needs_approval, item_type: 'Dining tables', cards });

function photo(id: number, classification: Photo['classification'], position: number | null): Photo {
  return {
    id, session_id: 7, classification, position, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
  };
}

function panel() {
  render(
    <PhotoPanel photos={[photo(11, 'main', 1), photo(12, 'main', 2)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
}
/** The names of a card's (or the large view's) action buttons, in order. */
const actions = (within_: HTMLElement) => Array.from(within_.querySelectorAll<HTMLElement>('.dimension-card-actions button, .dimension-stage-actions button')).map(button => button.textContent);
const showCard = async (shown: IllustrationCard, needsApproval = true) => {
  list.mockResolvedValue(strip([shown], needsApproval));
  panel();
  return screen.findByRole('article', { name: shown.name });
};
const large = (name: string) => screen.findByRole('dialog', { name: `${name} drawing` });

it('id3_c17a_waiting_card_names_its_shot_and_offers_use_another_shot', async () => {
  const shown = await showCard(card({ state: 'waiting', shot: 1 }));
  expect(within(shown).getByText('Front')).toBeInTheDocument();
  expect(within(shown).getByText('Waiting for shot 1')).toBeInTheDocument();
  expect(actions(shown)).toEqual(['Use another shot']);
});

it('id3_c17b_drawing_card_shows_progress_and_cancel_cancels', async () => {
  const shown = await showCard(side({ state: 'drawing' }));
  expect(within(shown).getByText('Drawing…')).toBeInTheDocument();
  expect(within(shown).getByTestId('progress-dots')).toBeInTheDocument();
  expect(actions(shown)).toEqual(['Cancel']);
  fireEvent.click(within(shown).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(illustrationCancel).toHaveBeenCalledWith(22));
  expect(illustrationCancelSource).not.toHaveBeenCalled();
});

it('id3_c17b_first_drawing_is_cancelled_by_its_source_photo', async () => {
  // A view's first drawing has no illustration yet (the run is queued): the card still cancels it.
  // UCb (master plan uc illustrator §8): a queued run's card is `queued` since UCa (was `drawing`).
  const shown = await showCard(card({ view_id: 2, name: 'Side', state: 'queued', queue_before: 1, illustration_id: null, source_photo_id: 12 }));
  fireEvent.click(within(shown).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(illustrationCancelSource).toHaveBeenCalledWith(7, 12));
  expect(illustrationCancel).not.toHaveBeenCalled();
});

it('id3_c17c_needs_points_card', async () => {
  // The DTO's shape: `unplaced` names the lines (dimensions); the spot to find is in the engine's `reason`.
  const shown = await showCard(side({ state: 'needs_points', unplaced: ['Seat height'], reason: 'Show where "Seat top" is' }));
  expect(within(shown).getByText('Needs points')).toHaveClass('dimension-pill');
  expect(within(shown).getByTestId('unplaced-line')).toHaveClass('dimension-unplaced');
  expect(within(shown).getByText('Show where "Seat top" is')).toBeInTheDocument();
  expect(actions(shown)).toEqual(['Place points', 'Remove', 'Use another shot']);
});

it('id3_c17d_needs_check_card', async () => {
  const shown = await showCard(front({ state: 'needs_check', reason: 'One leg may be missing', other_attempt: true }));
  expect(within(shown).getByText('Needs check')).toHaveClass('dimension-pill');
  expect(within(shown).getByText('One leg may be missing')).toBeInTheDocument();
  expect(actions(shown)).toEqual(['Approve', 'Use other attempt', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
});

it('id3_c18a_to_check_card', async () => {
  const shown = await showCard(front());
  expect(within(shown).getByText('To check')).toHaveClass('dimension-pill');
  expect(actions(shown)).toEqual(['Approve', 'Place points', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
});

it('id3_c18b_approved_card', async () => {
  const shown = await showCard(front({ approved: true }));
  const pill = within(shown).getByText('Approved');
  expect(pill).toHaveClass('dimension-pill');
  expect(pill.querySelector('svg')).not.toBeNull();
  expect(within(shown).queryByText('To check')).toBeNull();
  expect(actions(shown)).toEqual(['Unapprove', 'Place points', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
});

it('id3_c18c_out_of_date_card', async () => {
  const shown = await showCard(front({ state: 'out_of_date' }));
  expect(within(shown).getByText('Out of date')).toHaveClass('dimension-pill');
  expect(within(shown).getByRole('img', { name: 'Front drawing' })).toHaveAttribute('data-faded', 'true');
  expect(actions(shown)).toEqual(['Redraw', 'Remove', 'Use another shot']);
});

it('id3_c18d_failed_card', async () => {
  const shown = await showCard(front({ state: 'failed', webp_path: null, reason: 'The piece could not be cut out of the photo' }));
  expect(within(shown).getByText('Failed')).toHaveClass('dimension-pill');
  expect(within(shown).getByText('The piece could not be cut out of the photo')).toBeInTheDocument();
  expect(actions(shown)).toEqual(['Redraw', 'Remove', 'Use another shot']);
});

it('id3_c19a_removed_card_is_empty_with_draw', async () => {
  const shown = await showCard(front({ state: 'removed', webp_path: '/data/illustrations/ab/ab12.webp' }));
  expect(within(shown).queryByRole('img')).toBeNull();
  expect(shown.querySelector('.dimension-pill')).toBeNull();
  expect(actions(shown)).toEqual(['Draw', 'Use another shot']);
  fireEvent.click(within(shown).getByRole('button', { name: 'Draw' }));
  await waitFor(() => expect(illustrationDraw).toHaveBeenCalledWith(7, 1));
});

it('id3_c19b_remove_asks_first_on_every_card_that_offers_it', async () => {
  list.mockResolvedValue(strip([front({ state: 'needs_check', reason: 'One leg may be missing' }), side({ state: 'failed', webp_path: null, reason: 'No' })]));
  panel();
  for (const [name, id] of [['Front', 21], ['Side', 22]] as const) {
    fireEvent.click(within(await screen.findByRole('article', { name })).getByRole('button', { name: 'Remove' }));
    const dialog = await screen.findByRole('dialog', { name: `Remove the ${name} drawing?` });
    expect(illustrationRemove).not.toHaveBeenCalledWith(id);
    fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));
    await waitFor(() => expect(illustrationRemove).toHaveBeenCalledWith(id));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  }
  expect(illustrationRemove).toHaveBeenCalledTimes(2);
});

it('id3_c19c_use_other_attempt', async () => {
  const shown = await showCard(front({ state: 'needs_check', reason: 'One leg may be missing', other_attempt: true }));
  fireEvent.click(within(shown).getByRole('button', { name: 'Use other attempt' }));
  await waitFor(() => expect(illustrationUseOther).toHaveBeenCalledWith(21));
  cleanup();
  // No second attempt: the action is not offered.
  expect(actions(await showCard(front({ state: 'needs_check', reason: 'One leg may be missing' })))).not.toContain('Use other attempt');
});

it('id3_c20a_card_opens_the_large_view_and_photo_shows_the_source_photo', async () => {
  const shown = await showCard(front());
  expect(screen.queryByRole('dialog')).toBeNull();
  fireEvent.click(within(shown).getByRole('button', { name: 'Open Front' }));
  const view = await large('Front');
  expect(within(view).getByRole('img', { name: 'Front drawing, large' })).toHaveAttribute('src', 'asset:///data/illustrations/ab/ab12.webp');
  expect(within(view).getByRole('button', { name: 'Drawing' })).toHaveAttribute('aria-pressed', 'true');
  fireEvent.click(within(view).getByRole('button', { name: 'Photo' }));
  expect(within(view).getByRole('img', { name: 'Front photo' })).toHaveAttribute('src', 'asset:///previews/11/adjusted-1.jpg');
  expect(within(view).queryByRole('img', { name: 'Front drawing, large' })).toBeNull();
  fireEvent.click(within(view).getByRole('button', { name: 'Drawing' }));
  expect(within(view).getByRole('img', { name: 'Front drawing, large' })).toBeInTheDocument();
});

it('id3_c20b_code_drawing_says_it_was_drawn_without_style', async () => {
  const shown = await showCard(front({ style_note: 'Drawn without style — no key' }));
  fireEvent.click(within(shown).getByRole('button', { name: 'Open Front' }));
  const view = await large('Front');
  const note = within(view).getByText('Drawn without style — no key');
  const stage = within(view).getByRole('img', { name: 'Front drawing, large' });
  expect(stage.compareDocumentPosition(note) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  cleanup();
  fireEvent.click(within(await showCard(front())).getByRole('button', { name: 'Open Front' }));
  expect(within(await large('Front')).queryByText(/Drawn without style/)).toBeNull();
});

it('id3_c20c_large_view_buttons_and_the_one_primary', async () => {
  let shown = await showCard(front());
  fireEvent.click(within(shown).getByRole('button', { name: 'Open Front' }));
  let view = await large('Front');
  // UCe (08D §28.5, §29): Frame is among the large view's actions.
  expect([...actions(view)].sort()).toEqual(['Approve', 'Frame', 'Place points', 'Redraw', 'Remove', 'Send back', 'Use another shot']);
  expect(Array.from(view.querySelectorAll('[data-primary]')).map(button => button.textContent)).toEqual(['Approve']);
  fireEvent.click(within(view).getByRole('button', { name: 'Approve' }));
  await waitFor(() => expect(illustrationApprove).toHaveBeenCalledWith(21));
  cleanup();

  shown = await showCard(side({ state: 'needs_points', unplaced: ['Seat height'], reason: 'Show where "Seat top" is' }));
  fireEvent.click(within(shown).getByRole('button', { name: 'Open Side' }));
  view = await large('Side');
  expect(within(view).getByText('Show where "Seat top" is')).toBeInTheDocument();
  expect(Array.from(view.querySelectorAll('[data-primary]')).map(button => button.textContent)).toEqual(['Place points']);
});

it('id3_c20d_esc_and_close_leave_the_strip_as_it_was', async () => {
  const shown = await showCard(front());
  const before = shown.outerHTML;
  fireEvent.click(within(shown).getByRole('button', { name: 'Open Front' }));
  await large('Front');
  fireEvent.keyDown(document.body, { key: 'Escape' });
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(screen.getByRole('article', { name: 'Front' }).outerHTML).toBe(before);

  fireEvent.click(within(shown).getByRole('button', { name: 'Open Front' }));
  fireEvent.click(within(await large('Front')).getByRole('button', { name: 'Close' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(screen.getByRole('article', { name: 'Front' }).outerHTML).toBe(before);
  expect(list).toHaveBeenCalledTimes(1);
});

it('id3_c21a_cards_in_guide_order', async () => {
  list.mockResolvedValue(strip([front(), card({ view_id: 3, name: 'Front · details', shot: 3, detail_of: 1 }), side()]));
  panel();
  const section = await screen.findByRole('region', { name: 'Dimensions' });
  expect(within(section).getAllByRole('article').map(shown => shown.getAttribute('aria-label'))).toEqual(['Front', 'Front · details', 'Side']);
});

it('id3_c21b_no_view_and_no_illustration_no_section', async () => {
  list.mockResolvedValue(strip([]));
  panel();
  await waitFor(() => expect(list).toHaveBeenCalledWith(7));
  await act(async () => undefined);
  expect(screen.queryByRole('region', { name: 'Dimensions' })).toBeNull();
  expect(screen.queryByText('Dimensions')).toBeNull();
});

it('id3_c21c_event_updates_the_cards_and_keeps_the_large_view_open', async () => {
  list.mockResolvedValueOnce(strip([front(), side({ state: 'drawing', webp_path: null })]));
  panel();
  fireEvent.click(within(await screen.findByRole('article', { name: 'Front' })).getByRole('button', { name: 'Open Front' }));
  const view = await large('Front');
  expect(within(view).getByText('To check')).toBeInTheDocument();
  await waitFor(() => expect(listeners.length).toBeGreaterThan(0));

  list.mockResolvedValue(strip([front({ approved: true }), side()]));
  await act(async () => listeners.forEach(handler => handler(7)));
  await waitFor(() => expect(within(screen.getByRole('article', { name: 'Side' })).getByText('To check')).toBeInTheDocument());
  // The same large view, now showing the new state.
  expect(screen.getByRole('dialog', { name: 'Front drawing' })).toBe(view);
  expect(within(view).getByText('Approved')).toBeInTheDocument();
  expect(actions(view)).toContain('Unapprove');
});

it('id3_c22a_keyboard_opens_the_large_view_and_reaches_its_actions', async () => {
  const shown = await showCard(front());
  const opener = within(shown).getByRole('button', { name: 'Open Front' });
  // A real button: in the Tab order, and Enter presses it.
  expect(opener.tagName).toBe('BUTTON');
  expect(opener).not.toHaveAttribute('tabindex', '-1');
  opener.focus();
  expect(opener).toHaveFocus();
  fireEvent.keyDown(opener, { key: 'Enter' });
  fireEvent.click(opener);
  const view = await large('Front');
  expect(view).toHaveFocus();
  const buttons = within(view).getAllByRole('button');
  expect(buttons.map(button => button.textContent)).toEqual(expect.arrayContaining(['Drawing', 'Photo', 'Approve', 'Place points', 'Send back', 'Redraw', 'Remove']));
  for (const button of buttons) {
    expect(button.tagName).toBe('BUTTON');
    expect(button).not.toHaveAttribute('tabindex', '-1');
  }
  // The workspace's own keys do not reach the photo under the view.
  const workspace = vi.fn();
  window.addEventListener('keydown', workspace);
  fireEvent.keyDown(within(view).getByRole('button', { name: 'Redraw' }), { key: 'a' });
  window.removeEventListener('keydown', workspace);
  expect(workspace).not.toHaveBeenCalled();
});

it('id3_c22b_each_pill_carries_its_state_as_text', async () => {
  list.mockResolvedValue(strip([
    front({ view_id: 1, name: 'A', state: 'needs_points', unplaced: ['Seat top'] }), front({ view_id: 2, name: 'B', state: 'needs_check', reason: 'x' }),
    front({ view_id: 3, name: 'C' }), front({ view_id: 4, name: 'D', approved: true }), front({ view_id: 5, name: 'E', state: 'out_of_date' }),
    front({ view_id: 6, name: 'F', state: 'failed', webp_path: null, reason: 'y' }),
  ]));
  panel();
  await screen.findByRole('article', { name: 'A' });
  const pills = screen.getAllByRole('article').map(shown => shown.querySelector('.dimension-pill') as HTMLElement);
  expect(pills.map(pill => pill.textContent)).toEqual(['Needs points', 'Needs check', 'To check', 'Approved', 'Out of date', 'Failed']);
  for (const pill of pills) {
    expect(pill).not.toHaveAttribute('aria-hidden');
    expect(pill).toBeVisible();
  }
});

it('id3_c18a_approve_is_not_offered_when_approval_is_off', async () => {
  // Design page §1: Approve is hidden when approval is off in Settings; a drawing that needs a check still asks for it.
  expect(actions(await showCard(front(), false))).toEqual(['Place points', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
  cleanup();
  expect(actions(await showCard(front({ state: 'needs_check', reason: 'x' }), false))).toEqual(['Approve', 'Send back', 'Redraw', 'Remove', 'Use another shot']);
});
