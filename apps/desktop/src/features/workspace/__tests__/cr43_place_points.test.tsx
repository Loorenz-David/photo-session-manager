import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { IllustrationCard, IllustrationsView, PlaceLine, PlaceView } from '@/services/illustrations';

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(), illustrationPointsSet: vi.fn(async () => undefined), illustrationPointsReset: vi.fn(async () => undefined),
  illustrationSendBack: vi.fn(async () => undefined), illustrationKeepAsGuide: vi.fn(),
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
import { illustrationPointsGet, illustrationPointsSet, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

let box = { left: 0, top: 0, width: 1000, height: 1000 };
const observers: ResizeObserverCallback[] = [];
const originalObserver = globalThis.ResizeObserver;
beforeEach(() => {
  vi.mocked(illustrationPointsGet).mockReset();
  box = { left: 0, top: 0, width: 1000, height: 1000 };
  observers.length = 0;
  globalThis.ResizeObserver = class { constructor(cb: ResizeObserverCallback) { observers.push(cb); } observe() {} unobserve() {} disconnect() {} } as typeof ResizeObserver;
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(() => ({ ...box, right: box.left + box.width, bottom: box.top + box.height, x: box.left, y: box.top, toJSON: () => ({}) }));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); globalThis.ResizeObserver = originalObserver; });
const resized = () => act(() => observers.forEach(cb => cb([], {} as ResizeObserver)));
function card(partial: Partial<IllustrationCard> = {}): IllustrationCard {
  return { illustration_id: 22, view_id: 2, name: 'Side', shot: 2, detail_of: null, state: 'needs_points', approved: false, approved_by_publish: false, reason: null, webp_path: '/data/illustrations/cd/cd34.webp', other_attempt: false, unplaced: [], corrections_today: 2, max_corrections: 5, source_photo_id: 12, style_note: null, ...partial };
}
const line = (partial: Partial<PlaceLine>): PlaceLine => ({ line_id: 5, name: 'Seat height', side: 'right', direction: 'straight', a: null, b: null, origin: null, part: null, ...partial });
const width = line({ line_id: 1, name: 'Width', side: 'bottom', a: { x: 0.1, y: 0.9 }, b: { x: 0.9, y: 0.9 }, origin: 'rule' });
const part = (i: number, partial: Partial<PlaceLine> = {}) => line({ line_id: 7, name: `Extension ${i}`, side: 'top', part: i, ...partial });
const placedPart = (i: number, a: { x: number; y: number }, b: { x: number; y: number }) => part(i, { a, b, origin: 'human' });
const place = (lines: PlaceLine[]): PlaceView => ({ drawing_path: '/data/illustrations/render/layer-22.webp', width: 1000, height: 1000, lines });
function reads(...views: PlaceView[]) {
  let n = 0;
  vi.mocked(illustrationPointsGet).mockImplementation(async () => views[Math.min(n++, views.length - 1)]);
}
function photo(id: number): Photo {
  return { id, session_id: 7, classification: 'main', position: id, captured_at: id * 10, original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 }, orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null };
}
async function placing(view: PlaceView) {
  if (!vi.mocked(illustrationPointsGet).getMockImplementation()) reads(view);
  vi.mocked(illustrationsList).mockResolvedValue({ needs_approval: true, item_type: 'Dining tables', cards: [card()] } as IllustrationsView);
  render(<PhotoPanel photos={[photo(11), photo(12)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined} sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />);
  fireEvent.click(within(await screen.findByRole('article', { name: 'Side' })).getByRole('button', { name: 'Place points' }));
  const group = await screen.findByRole('group', { name: 'Place points' });
  await within(group).findByRole('img', { name: 'Side drawing' });
  return group;
}
const surface = (group: HTMLElement) => group.querySelector('.place-surface') as HTMLElement;
const frame = (group: HTMLElement) => group.querySelector('.place-frame') as HTMLElement;
const px = (value: string) => parseFloat(value);
const drawnAt = (group: HTMLElement, node: HTMLElement): [number, number] => [box.left + px(frame(group).style.left) + px(node.style.left) / 100 * px(frame(group).style.width), box.top + px(frame(group).style.top) + px(node.style.top) / 100 * px(frame(group).style.height)];
const coords = (group: HTMLElement) => [px(frame(group).style.left), px(frame(group).style.top), px(frame(group).style.width), px(frame(group).style.height)];
const end = (group: HTMLElement, n: 1 | 2) => within(group).getByRole('button', { name: `End ${n} of Seat height` });
const click = (group: HTMLElement, x: number, y: number) => fireEvent.click(surface(group), { clientX: x, clientY: y });
const done = (group: HTMLElement) => fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
const closed = () => waitFor(() => expect(screen.queryByRole('group', { name: 'Place points' })).toBeNull());
const at = (actual: [number, number], expected: [number, number]) => { expect(actual[0]).toBeCloseTo(expected[0], 6); expect(actual[1]).toBeCloseTo(expected[1], 6); };
async function firstDone() {
  reads(place([width, part(1), part(2)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 }), part(2)]));
  const group = await placing(place([width, part(1), part(2)]));
  click(group, 200, 100); click(group, 400, 100); done(group);
  await waitFor(() => expect(within(group).getByRole('status')).toHaveTextContent('Saved. Extension 2 still needs its points.'));
  return group;
}

it('cr43_c3a_tall_surface_draws_handles_at_clicks', async () => {
  box = { left: 0, top: 0, width: 600, height: 1000 };
  reads(place([line({})]), place([line({ a: { x: 0.5, y: 0.1 }, b: { x: 0.5, y: 0.9 }, origin: 'human' })]));
  const group = await placing(place([line({})]));
  click(group, 300, 260); click(group, 300, 740);
  expect(coords(group)).toEqual([0, 200, 600, 600]);
  at(drawnAt(group, end(group, 1)), [300, 260]); at(drawnAt(group, end(group, 2)), [300, 740]);
  for (const node of [within(group).getByRole('img', { name: 'Side drawing' }), group.querySelector('.place-lines'), end(group, 1), end(group, 2)]) expect(frame(group).contains(node)).toBe(true);
  done(group); await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledWith(22, 5, { x: 0.5, y: 0.1 }, { x: 0.5, y: 0.9 }));
});
it('cr43_c3b_wide_surface_draws_and_maps_stored_ends', async () => {
  box = { left: 100, top: 50, width: 1000, height: 500 };
  const group = await placing(place([line({ a: { x: 0.5, y: 0.1 }, b: { x: 0.5, y: 0.9 }, origin: 'rule' })]));
  expect(coords(group)).toEqual([250, 0, 500, 500]);
  at(drawnAt(group, end(group, 1)), [600, 100]); at(drawnAt(group, end(group, 2)), [600, 500]);
  click(group, 600, 100);
  at(drawnAt(group, end(group, 1)), [600, 100]); at(drawnAt(group, end(group, 2)), [600, 500]);
});
it('cr43_c3c_wide_drawing_uses_its_own_frame', async () => {
  const view = { ...place([line({ side: 'bottom', a: { x: 0.25, y: 0.5 }, b: null })]), width: 1600, height: 1000 };
  const group = await placing(view);
  expect(coords(group)).toEqual([0, 187.5, 1000, 625]);
  at(drawnAt(group, end(group, 1)), [250, 500]);
  click(group, 750, 500); at(drawnAt(group, end(group, 2)), [750, 500]);
});
it('cr43_c3d_resize_remeasures_and_done_without_changes_closes', async () => {
  const group = await placing(place([line({ a: { x: 0.5, y: 0.1 }, b: { x: 0.5, y: 0.9 }, origin: 'rule' })]));
  expect(coords(group)).toEqual([0, 0, 1000, 1000]); at(drawnAt(group, end(group, 1)), [500, 100]);
  box = { left: 0, top: 0, width: 600, height: 1000 }; resized();
  expect(coords(group)).toEqual([0, 200, 600, 600]); at(drawnAt(group, end(group, 1)), [300, 260]);
  done(group); await closed(); expect(illustrationPointsSet).not.toHaveBeenCalled();
});
it('cr43_c4a_done_stays_on_first_missing_part', async () => {
  const group = await firstDone();
  expect(illustrationPointsSet).toHaveBeenCalledTimes(1);
  expect(illustrationPointsSet).toHaveBeenCalledWith(22, 7, 1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 });
  expect(illustrationPointsGet).toHaveBeenCalledTimes(2);
  expect(screen.getByRole('group', { name: 'Place points' })).toBeInTheDocument();
  expect(within(within(group).getByRole('group', { name: 'Lines' })).getAllByRole('button').map(b => b.textContent)).toEqual(['Width', 'Extension 1', 'Extension 2 · not placed']);
  expect(within(group).getByRole('button', { name: 'Extension 2 · not placed' })).toHaveAttribute('aria-pressed', 'true');
});
it('cr43_c4b_second_done_closes', async () => { const group = await firstDone(); done(group); await closed(); expect(illustrationPointsSet).toHaveBeenCalledTimes(1); });
it('cr43_c4c_second_done_stores_missing_part_and_closes', async () => {
  const group = await firstDone(); click(group, 600, 100); click(group, 800, 100); done(group);
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(2));
  expect(illustrationPointsSet).toHaveBeenLastCalledWith(22, 7, 2, { x: 0.6, y: 0.1 }, { x: 0.8, y: 0.1 }); await closed();
});
it('cr43_c4d_done_closes_when_nothing_missing_after_store', async () => {
  reads(place([width, part(1)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 })]));
  const group = await placing(place([width, part(1)])); click(group, 200, 100); click(group, 400, 100); done(group);
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(1)); await closed(); expect(screen.queryByText(/^Saved\./)).toBeNull();
});
it('cr43_c4e_done_without_change_closes_without_read', async () => {
  reads(place([width, part(1), part(2)])); const group = await placing(place([width, part(1), part(2)])); done(group);
  await closed(); expect(illustrationPointsSet).not.toHaveBeenCalled(); expect(illustrationPointsGet).toHaveBeenCalledTimes(1);
});
it('cr43_c4f_cancel_after_message_closes', async () => {
  const group = await firstDone(); fireEvent.click(within(group).getByRole('button', { name: 'Cancel' }));
  await closed(); expect(illustrationPointsSet).toHaveBeenCalledTimes(1);
});
it('cr43_c4g_half_placed_part_keeps_its_draft', async () => {
  reads(place([width, part(1), part(2)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 }), part(2)]));
  const group = await placing(place([width, part(1), part(2)]));
  click(group, 200, 100); click(group, 400, 100);
  fireEvent.click(within(group).getByRole('button', { name: 'Extension 2 · not placed' })); click(group, 600, 100); done(group);
  await waitFor(() => expect(within(group).getByRole('status')).toHaveTextContent('Saved. Extension 2 still needs its points.'));
  expect(illustrationPointsSet).toHaveBeenCalledTimes(1);
  const handle = within(group).getByRole('button', { name: 'Extension 2 · start' }); at(drawnAt(group, handle), [600, 100]);
});
it('cr43_c4h_multiple_missing_parts_are_counted', async () => {
  reads(place([width, part(1), part(2), part(3)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 }), part(2), part(3)]));
  const group = await placing(place([width, part(1), part(2), part(3)])); click(group, 200, 100); click(group, 400, 100); done(group);
  await waitFor(() => expect(within(group).getByRole('status')).toHaveTextContent('Saved. Extension 2 and 1 more still need their points.'));
  expect(within(group).getByRole('button', { name: 'Extension 2 · not placed' })).toHaveAttribute('aria-pressed', 'true');
});
