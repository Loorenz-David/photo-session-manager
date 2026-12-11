import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { IllustrationCard } from '@/services/illustrations';
import type { Photo } from '@/services/photos';

/**
 * IC4·C12 (master plan illustrator §5 TP4; book 08D §17 item 1): tap the piece on the photo in the large view, or from
 * Send back with its note; the day's limit as Send back says it; the stored tap shown on the photo.
 */
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(), illustrationPointsSet: vi.fn(async () => undefined), illustrationPointsReset: vi.fn(async () => undefined),
  illustrationSendBack: vi.fn(async () => undefined), illustrationKeepAsGuide: vi.fn(), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));

import { illustrationSendBack, illustrationsList, illustrationTapPiece } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
/** The photo is shown 400 × 300 in a 400 × 300 box (jsdom computes no layout). */
beforeEach(() => {
  const box = { left: 0, top: 0, width: 400, height: 300 };
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(() => ({ ...box, right: 400, bottom: 300, x: 0, y: 0, toJSON: () => ({}) }));
  vi.spyOn(HTMLImageElement.prototype, 'naturalWidth', 'get').mockReturnValue(400);
  vi.spyOn(HTMLImageElement.prototype, 'naturalHeight', 'get').mockReturnValue(300);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

function front(partial: Partial<IllustrationCard> = {}): IllustrationCard {
  return {
    illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null, webp_path: '/data/illustrations/ab/ab12.webp',
    other_attempt: false, unplaced: [], corrections_today: 1, max_corrections: 5, source_photo_id: 11, style_note: null, ...partial,
  };
}
function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
async function panel(card: IllustrationCard) {
  list.mockResolvedValue({ needs_approval: true, item_type: 'Sideboards', cards: [card] });
  render(
    <PhotoPanel photos={[photo(11)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  return screen.findByRole('article', { name: card.name });
}
/** The large view of the card, on Photo. */
async function largePhoto(card: IllustrationCard) {
  fireEvent.click(within(await panel(card)).getByRole('button', { name: 'Open Front' }));
  const stage = await screen.findByRole('dialog', { name: 'Front drawing' });
  fireEvent.click(within(stage).getByRole('button', { name: 'Photo' }));
  return stage;
}
const marker = (stage: HTMLElement) => within(stage).getByRole('img', { name: 'The piece you tapped' });
const at = (node: HTMLElement) => [node.style.left, node.style.top];

it('ic4_c12a_tap_the_piece_in_the_large_view', async () => {
  const stage = await largePhoto(front());
  fireEvent.click(within(stage).getByRole('button', { name: 'Tap the piece' }));
  const shown = within(stage).getByRole('img', { name: 'Front photo' });
  expect(shown).toHaveAttribute('src', 'asset:///previews/11/adjusted-1.jpg');
  fireEvent.click(shown, { clientX: 40, clientY: 240 });
  expect(at(marker(stage))).toEqual(['10%', '80%']);
  const calls = list.mock.calls.length;
  fireEvent.click(within(stage).getByRole('button', { name: 'Redraw from this piece' }));
  await waitFor(() => expect(illustrationTapPiece).toHaveBeenCalledTimes(1));
  expect(illustrationTapPiece).toHaveBeenCalledWith(21, 0.1, 0.8, null);
  await waitFor(() => expect(within(stage).getByRole('button', { name: 'Drawing' })).toHaveAttribute('aria-pressed', 'true'));
  expect(within(stage).getByRole('img', { name: 'Front drawing, large' })).toBeInTheDocument();
  await waitFor(() => expect(list.mock.calls.length).toBeGreaterThan(calls));
});

it('ic4_c12b_from_send_back_with_the_note', async () => {
  fireEvent.click(within(await panel(front())).getByRole('button', { name: 'Send back' }));
  const popover = await screen.findByRole('dialog', { name: 'Send back to the illustrator' });
  fireEvent.change(within(popover).getByRole('textbox', { name: 'What is wrong in the drawing' }), { target: { value: 'the subject is the table' } });
  fireEvent.click(within(popover).getByRole('button', { name: 'Tap the piece on the photo' }));
  const stage = await screen.findByRole('dialog', { name: 'Front drawing' });
  expect(within(stage).getByRole('button', { name: 'Photo' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(stage).getByRole('button', { name: 'Redraw from this piece' })).toBeDisabled();
  fireEvent.click(within(stage).getByRole('img', { name: 'Front photo' }), { clientX: 200, clientY: 150 });
  fireEvent.click(within(stage).getByRole('button', { name: 'Redraw from this piece' }));
  await waitFor(() => expect(illustrationTapPiece).toHaveBeenCalledTimes(1));
  expect(illustrationTapPiece).toHaveBeenCalledWith(21, 0.5, 0.5, 'the subject is the table');
  expect(illustrationSendBack).not.toHaveBeenCalled();
});

it('ic4_c12c_the_days_limit', async () => {
  let stage = await largePhoto(front({ corrections_today: 5, max_corrections: 5 }));
  fireEvent.click(within(stage).getByRole('button', { name: 'Tap the piece' }));
  fireEvent.click(within(stage).getByRole('img', { name: 'Front photo' }), { clientX: 40, clientY: 240 });
  expect(within(stage).getByRole('button', { name: 'Redraw from this piece' })).toBeDisabled();
  expect(within(stage).getByText('No corrections left today for this drawing.')).toBeInTheDocument();
  cleanup();

  vi.mocked(illustrationTapPiece).mockRejectedValueOnce({ code: 'correction_limit', message: 'correction limit' });
  stage = await largePhoto(front());
  fireEvent.click(within(stage).getByRole('button', { name: 'Tap the piece' }));
  fireEvent.click(within(stage).getByRole('img', { name: 'Front photo' }), { clientX: 40, clientY: 240 });
  fireEvent.click(within(stage).getByRole('button', { name: 'Redraw from this piece' }));
  expect(await within(stage).findByRole('alert')).toHaveTextContent('No corrections left today for this drawing.');
});

it('ic4_c12d_the_stored_tap_is_shown_on_the_photo', async () => {
  const stage = await largePhoto(front({ piece_tap: { x: 0.5, y: 0.6 } }));
  expect(at(marker(stage))).toEqual(['50%', '60%']);
  expect(within(stage).queryByRole('button', { name: 'Redraw from this piece' })).toBeNull();
  expect(within(stage).getByRole('button', { name: 'Tap the piece' })).toBeInTheDocument();
});
