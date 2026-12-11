import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';

vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationUnapprove: vi.fn(async () => undefined),
  illustrationUrl: (path: string) => path,
}));
vi.mock('../SendBackPopover', () => ({ SendBackPopover: () => null }));

import { illustrationUnapprove } from '@/services/illustrations';
import { DimensionCard, type DimensionHandlers } from '../DimensionCard';

function card(extra: Partial<IllustrationCard> = {}): IllustrationCard {
  return {
    illustration_id: 5, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'needs_check',
    approved: true, approved_by_publish: true, reason: 'One leg may be missing', webp_path: '/drawing.webp',
    other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 2,
    source_photo_id: 11, style_note: null, ...extra,
  };
}
const handlers: DimensionHandlers = {
  sessionId: 9, needsApproval: true, busy: false, run: action => { void action(); },
  onRemove: () => undefined, reload: () => undefined, onPlace: () => undefined, onKeep: () => undefined,
};
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr42_c9a_publishing_approval_pill_and_unapprove_action', () => {
  render(<DimensionCard card={card()} handlers={handlers} onOpen={() => undefined} />);
  const article = screen.getByRole('article', { name: 'Front' });
  expect(within(article).getByText('Approved by publishing')).toHaveAttribute('data-tone', 'ok');
  expect(within(article).getByRole('button', { name: 'Unapprove' })).toBeEnabled();
});

it('cr42_c9b_hand_approval_keeps_approved_pill', () => {
  render(<DimensionCard card={card({ state: 'to_check', approved_by_publish: false })} handlers={handlers} onOpen={() => undefined} />);
  expect(screen.getByText('Approved')).toHaveAttribute('data-tone', 'ok');
});

it('cr42_c9c_unapprove_on_a_publishing_approval', () => {
  render(<DimensionCard card={card()} handlers={handlers} onOpen={() => undefined} />);
  fireEvent.click(screen.getByRole('button', { name: 'Unapprove' }));
  expect(illustrationUnapprove).toHaveBeenCalledTimes(1);
  expect(illustrationUnapprove).toHaveBeenCalledWith(5);
});
