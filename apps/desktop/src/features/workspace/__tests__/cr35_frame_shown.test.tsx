// @ts-expect-error: the app has no Node types; the test runs in Node (as cr14_quick_picture)
import { readFileSync } from 'node:fs';
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => path }));
import { DimensionCard, type DimensionHandlers } from '../DimensionCard';
import { DimensionStage } from '../DimensionStage';
const card: IllustrationCard = { illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null, webp_path: '/drawing.webp', other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: 11, style_note: null, captions: [] };
const handlers: DimensionHandlers = { sessionId: 7, needsApproval: true, busy: false, run: () => undefined, onRemove: () => undefined, reload: () => undefined, onPlace: () => undefined };
afterEach(cleanup);
it('cr35_c10a_card_image_owns_checker', () => { render(<DimensionCard card={card} handlers={handlers} onOpen={() => undefined} />); expect(screen.getByAltText('Front drawing')).toHaveClass('checker'); expect(screen.getByRole('button',{name:'Open Front'})).not.toHaveClass('checker'); });
it('cr35_c10b_large_image_owns_checker', () => { render(<DimensionStage card={card} index={0} total={1} photoUrl={null} handlers={handlers} placing={false} onPlacing={() => undefined} onClose={() => undefined} />); const image=screen.getByAltText('Front drawing, large'); expect(image).toHaveClass('checker'); expect(image.parentElement).not.toHaveClass('checker'); });

// DS10·C7 (book 08D §32 point 1): a delivered sheet is a 1600 × 1600 PNG. Both places show all of it, on the checkerboard:
// the image is never larger than its frame, is fitted inside it, and the card's frame is square as the sheet is.
const sheet: IllustrationCard = { ...card, webp_path: '/sheet.png' };
function expectWhole(image: HTMLElement) {
  const style = getComputedStyle(image);
  expect(image).toHaveAttribute('src', '/sheet.png');
  expect(image).toHaveClass('checker');
  expect([style.maxWidth, style.maxHeight, style.getPropertyValue('object-fit')]).toEqual(['100%', '100%', 'contain']);
  expect(style.backgroundColor).toBe('rgb(255, 255, 255)');
}
const styled = (test: () => void) => () => {
  const css = document.createElement('style');
  css.textContent = readFileSync('src/features/workspace/workspace.css', 'utf8');
  document.head.append(css);
  try { test(); } finally { css.remove(); }
};
it('ds10_c7a_the_card_shows_the_whole_square_sheet', styled(() => {
  render(<DimensionCard card={sheet} handlers={handlers} onOpen={() => undefined} />);
  expectWhole(screen.getByAltText('Front drawing'));
  expect(getComputedStyle(screen.getByRole('button', { name: 'Open Front' })).getPropertyValue('aspect-ratio')).toBe('1');
}));
it('ds10_c7b_the_large_view_shows_the_whole_sheet', styled(() => {
  render(<DimensionStage card={sheet} index={1} total={1} photoUrl={null} handlers={handlers} placing={false} onPlacing={() => undefined} onClose={() => undefined} />);
  expectWhole(screen.getByAltText('Front drawing, large'));
}));
