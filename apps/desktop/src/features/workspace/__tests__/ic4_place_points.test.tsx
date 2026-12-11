import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { IllustrationCard, PlaceLine, PlaceView } from '@/services/illustrations';
import type { Photo } from '@/services/photos';

/**
 * IC4·C11 (master plan illustrator §5 PP1–PP4; book 08D §17 item 3): Place points lists every line of the view by its
 * dimension's name, picks the first unplaced one, and moves only the line picked.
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

import { illustrationPointsGet, illustrationPointsSet, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

/** The drawing is shown 1000 × 1000 (jsdom computes no layout). */
beforeEach(() => {
  const box = { left: 0, top: 0, width: 1000, height: 1000 };
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(() => ({ ...box, right: 1000, bottom: 1000, x: 0, y: 0, toJSON: () => ({}) }));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

const front: IllustrationCard = {
  illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null, webp_path: '/data/illustrations/ab/ab12.webp',
  other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: 11, style_note: null,
};
const width = (partial: Partial<PlaceLine> = {}): PlaceLine => ({ line_id: 1, name: 'Width', side: 'bottom', direction: 'straight', a: { x: 0.1, y: 0.9 }, b: { x: 0.9, y: 0.9 }, origin: 'rule', part: null, ...partial });
const height = (partial: Partial<PlaceLine> = {}): PlaceLine => ({ line_id: 2, name: 'Height', side: 'right', direction: 'straight', a: null, b: null, origin: null, part: null, ...partial });
const depth = (partial: Partial<PlaceLine> = {}): PlaceLine => ({ line_id: 3, name: 'Depth', side: 'left', direction: 'straight', a: { x: 0.05, y: 0.2 }, b: { x: 0.05, y: 0.8 }, origin: 'human', part: null, ...partial });

function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
/** Place points open on Front's drawing over `lines`. */
async function placing(lines: PlaceLine[]) {
  vi.mocked(illustrationsList).mockResolvedValue({ needs_approval: true, item_type: 'Sideboards', cards: [front] });
  vi.mocked(illustrationPointsGet).mockResolvedValue({ drawing_path: '/data/illustrations/render/layer-21.webp', width: 1000, height: 1000, lines } satisfies PlaceView);
  render(
    <PhotoPanel photos={[photo(11)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  fireEvent.click(within(await screen.findByRole('article', { name: 'Front' })).getByRole('button', { name: 'Place points' }));
  const group = await screen.findByRole('group', { name: 'Place points' });
  await within(group).findByRole('img', { name: 'Front drawing' });
  return group;
}
const listed = (group: HTMLElement) => within(within(group).getByRole('group', { name: 'Lines' })).getAllByRole('button');
const picked = (group: HTMLElement) => listed(group).filter(button => button.getAttribute('aria-pressed') === 'true').map(button => button.textContent);
const coords = (node: Element) => ['x1', 'y1', 'x2', 'y2'].map(name => Number(node.getAttribute(name)));
const surface = (group: HTMLElement) => group.querySelector('.place-surface') as HTMLElement;

it('ic4_c11a_every_line_is_listed_by_name_and_the_unplaced_one_is_picked', async () => {
  const group = await placing([width(), height(), depth()]);
  expect(listed(group).map(button => button.textContent)).toEqual(['Width', 'Height · not placed', 'Depth']);
  expect(picked(group)).toEqual(['Height · not placed']);
  expect(within(group).queryByRole('button', { name: 'Previous line' })).toBeNull();
  expect(within(group).queryByRole('button', { name: 'Next line' })).toBeNull();
});

it('ic4_c11b_only_the_picked_line_moves', async () => {
  const group = await placing([width(), height(), depth()]);
  fireEvent.click(within(group).getByRole('button', { name: 'Width' }));
  expect(picked(group)).toEqual(['Width']);
  fireEvent.click(surface(group), { clientX: 200, clientY: 700 });
  fireEvent.click(surface(group), { clientX: 800, clientY: 700 });
  const highlighted = within(group).getByTestId('place-line');
  expect(highlighted).toHaveAttribute('data-picked');
  // Width (bottom, straight) between its new ends; Depth drawn plain where it was.
  expect(coords(highlighted)).toEqual([0.2, 0.7, 0.8, 0.7]);
  const others = within(group).getAllByTestId('place-line-other');
  expect(others.map(coords)).toEqual([[0.05, 0.2, 0.05, 0.8]]);
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(1));
  expect(illustrationPointsSet).toHaveBeenCalledWith(21, 1, { x: 0.2, y: 0.7 }, { x: 0.8, y: 0.7 });
});

it('ic4_c11c_all_placed_lists_every_line_and_picks_the_first', async () => {
  const group = await placing([width(), height({ a: { x: 0.95, y: 0.1 }, b: { x: 0.95, y: 0.85 }, origin: 'model' }), depth()]);
  expect(listed(group).map(button => button.textContent)).toEqual(['Width', 'Height', 'Depth']);
  expect(picked(group)).toEqual(['Width']);
});

it('ic4_c11d_done_sends_each_changed_line_once', async () => {
  const group = await placing([width(), height(), depth()]);
  fireEvent.click(within(group).getByRole('button', { name: 'Width' }));
  fireEvent.click(surface(group), { clientX: 150, clientY: 950 });
  fireEvent.click(surface(group), { clientX: 850, clientY: 950 });
  fireEvent.click(within(group).getByRole('button', { name: 'Height · not placed' }));
  fireEvent.click(surface(group), { clientX: 900, clientY: 100 });
  fireEvent.click(surface(group), { clientX: 900, clientY: 850 });
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(2));
  expect(vi.mocked(illustrationPointsSet).mock.calls).toEqual([
    [21, 1, { x: 0.15, y: 0.95 }, { x: 0.85, y: 0.95 }],
    [21, 2, { x: 0.9, y: 0.1 }, { x: 0.9, y: 0.85 }],
  ]);
});
