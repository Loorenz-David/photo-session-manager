import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';

vi.mock('@/services/illustrations', () => ({
  illustrationUrl: (path: string) => path,
  illustrationNotOnPiece: vi.fn(async () => undefined),
  illustrationShowAgain: vi.fn(async () => undefined),
}));
import { illustrationNotOnPiece, illustrationShowAgain } from '@/services/illustrations';
import { DimensionCard, type DimensionHandlers } from '../DimensionCard';
import { DimensionStage } from '../DimensionStage';

const base: IllustrationCard = {
  illustration_id: 21, view_id: 3, name: 'Front', shot: 1, detail_of: null,
  state: 'needs_points', reason: 'Show where "Leg gap" goes', webp_path: '/w.webp',
  approved: false, approved_by_publish: false, other_attempt: false, unplaced: ['Leg gap'], corrections_today: 0,
  max_corrections: 5, source_photo_id: 11, style_note: null, captions: [],
};
const handlers: DimensionHandlers = {
  sessionId: 7, needsApproval: true, busy: false, run: action => { void action(); },
  onRemove: () => undefined, reload: () => undefined, onPlace: () => undefined,
};
const card = (partial: Partial<IllustrationCard> = {}) => ({ ...base, ...partial });
const showCard = (shown: IllustrationCard) => render(<DimensionCard card={shown} handlers={handlers} onOpen={() => undefined} />);
const showStage = (shown: IllustrationCard) => render(<DimensionStage card={shown} index={1} total={1} photoUrl={null} handlers={handlers} placing={false} onPlacing={() => undefined} onClose={() => undefined} />);
const actionLabels = (selector: string) => Array.from(document.querySelectorAll<HTMLButtonElement>(`${selector} button`)).map(button => button.textContent);
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr37_c10a_third_button_runs_not_on_piece', () => {
  showCard(card({ offer_not_on_piece: { line_id: 7, name: 'Leg gap' } }));
  expect(actionLabels('.dimension-card-actions')).toEqual(['Place points', 'Not on this piece', 'Remove', 'Use another shot']);
  fireEvent.click(screen.getByRole('button', { name: 'Not on this piece' }));
  expect(illustrationNotOnPiece).toHaveBeenCalledExactlyOnceWith(21, 7);
});
it('cr37_c10b_no_offer_has_only_two_buttons', () => {
  showCard(card());
  expect(actionLabels('.dimension-card-actions')).toEqual(['Place points', 'Remove', 'Use another shot']); // UCm (08D §30.4): every card but drawing offers it
});
it('cr37_c10c_left_out_line_shows_show_again', () => {
  showCard(card({ state: 'to_check', unplaced: [], left_out: [{ line_id: 7, name: 'Shelf height' }] }));
  expect(screen.getByText('Shelf height is left out ·', { exact: false }).closest('p')).toHaveTextContent('Shelf height is left out · Show it again');
  fireEvent.click(screen.getByRole('button', { name: 'Show it again' }));
  expect(illustrationShowAgain).toHaveBeenCalledExactlyOnceWith(21, 7);
});
it('cr37_c10d_left_out_hidden_when_not_composed', () => {
  const left_out = [{ line_id: 7, name: 'Shelf height' }];
  const shown = showCard(card({ state: 'out_of_date', left_out }));
  expect(shown.queryByText(/is left out/)).toBeNull();
  expect(shown.queryByRole('button', { name: 'Show it again' })).toBeNull();
  shown.rerender(<DimensionCard card={card({ state: 'drawing', left_out })} handlers={handlers} onOpen={() => undefined} />);
  expect(shown.queryByText(/is left out/)).toBeNull();
  expect(shown.queryByRole('button', { name: 'Show it again' })).toBeNull();
});
it('cr37_c11a_large_view_offers_not_on_piece', () => {
  showStage(card({ offer_not_on_piece: { line_id: 7, name: 'Leg gap' } }));
  const dialog = screen.getByRole('dialog', { name: 'Front drawing' });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Not on this piece' }));
  expect(illustrationNotOnPiece).toHaveBeenCalledExactlyOnceWith(21, 7);
});
it('cr37_c11b_large_view_lists_left_out_line', () => {
  showStage(card({ state: 'to_check', unplaced: [], left_out: [{ line_id: 7, name: 'Shelf height' }] }));
  const dialog = screen.getByRole('dialog', { name: 'Front drawing' });
  expect(within(dialog).getByText('Shelf height is left out ·', { exact: false }).closest('p')).toHaveTextContent('Shelf height is left out · Show it again');
  fireEvent.click(within(dialog).getByRole('button', { name: 'Show it again' }));
  expect(illustrationShowAgain).toHaveBeenCalledExactlyOnceWith(21, 7);
});
