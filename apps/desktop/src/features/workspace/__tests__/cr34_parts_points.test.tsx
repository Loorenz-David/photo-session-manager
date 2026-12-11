import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { IllustrationCard, PlaceLine, PlaceView } from '@/services/illustrations';
import type { Photo } from '@/services/photos';

/**
 * CR34·C20, C21(b) (master_plan_corrections §5 LC7 (b), (e), LC8 (c); book 08D §19 rule 4): Place points lists a
 * repeated-parts line once per part, its handles are named by the part, and Done saves the moved part only; the
 * card shows a parts line's entries under the drawing. The scaffolding is IC4·C11's.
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
const surface = (group: HTMLElement) => group.querySelector('.place-surface') as HTMLElement;


/** Extensions (line 7), a repeated-parts line: part `i`, placed unless `a` / `b` are null. */
const extension = (part: number, partial: Partial<PlaceLine> = {}): PlaceLine => ({
  line_id: 7, name: `Extension ${part}`, side: 'top', direction: 'straight', a: { x: 0.2 + 0.3 * (part - 1), y: 0.1 }, b: { x: 0.45 + 0.3 * (part - 1), y: 0.1 },
  origin: 'model', part, ...partial,
});

it('cr34_c20a_place_points_lists_the_parts', async () => {
  const group = await placing([width(), extension(1), extension(2, { a: null, b: null, origin: null })]);
  expect(listed(group).map(button => button.textContent)).toEqual(['Width', 'Extension 1', 'Extension 2 · not placed']);
  fireEvent.click(within(group).getByRole('button', { name: 'Extension 2 · not placed' }));
  fireEvent.click(surface(group), { clientX: 700, clientY: 100 });
  fireEvent.click(surface(group), { clientX: 900, clientY: 100 });
  expect(within(group).getByRole('button', { name: 'Extension 2 · start' })).toBeInTheDocument();
  expect(within(group).getByRole('button', { name: 'Extension 2 · end' })).toBeInTheDocument();
});

it('cr34_c20b_done_saves_the_moved_part_only', async () => {
  const group = await placing([width(), extension(1), extension(2, { a: null, b: null, origin: null })]);
  fireEvent.click(within(group).getByRole('button', { name: 'Extension 2 · not placed' }));
  fireEvent.click(surface(group), { clientX: 700, clientY: 100 });
  fireEvent.click(surface(group), { clientX: 900, clientY: 100 });
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(1));
  expect(illustrationPointsSet).toHaveBeenCalledWith(21, 7, 2, { x: 0.7, y: 0.1 }, { x: 0.9, y: 0.1 });
});

it('cr34_c21b_the_strip_shows_the_caption', async () => {
  vi.mocked(illustrationsList).mockResolvedValue({ needs_approval: true, item_type: 'Tables', cards: [{ ...front, captions: ['Extensions: 50 cm, 50 cm'] }] });
  render(
    <PhotoPanel photos={[photo(11)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  const card = await screen.findByRole('article', { name: 'Front' });
  expect(within(card).getByText('Extensions: 50 cm, 50 cm')).toBeInTheDocument();
});
