// NE17·C3, C4(a), C5(b), C7(a) (`plans/NE17_perspective_compose.md`; book `10K` §Design 1, `10M` MC-ND13 §2, §4, §7,
// `10D` §What the photographer sees): placing the four points in Compose — K, the handles, Aspect, Clear and Apply,
// Escape — the arrow keys on a handle, the framing held inside the valid region after a save, and a hand framing's
// proposal after a perspective change.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, composition, image, layoutStage, openWorkspace, photo, pointer, savedValues, transformOf, view } from './harness';
import { act, fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { perspectiveClear, perspectiveSet, setComposition, type Composition } from '@/services/compositions';
import { perspectiveFrame, rectInValidRegion, type Point, type Quad } from '../perspective';

vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId,
    source: 'native',
    native_preview: null,
    capture_one_preview: null,
    render12: null,
    stale: false,
  })),
  onDevelopChanged: vi.fn(async () => () => undefined),
}));

/** The source frame of the native photos (3:2). */
const SOURCE = { w: 3000, h: 2000 };
/** The default square of that frame. */
const SQUARE = { x: 1 / 6, y: 0, w: 2 / 3, h: 1 };
/**
 * Where the 3:2 picture is drawn while placing on the 1000 × 700 stage: the largest 3:2 box inside the stage less 24 px
 * on every side (952 × 634.67, centred).
 */
const BOX = { left: 24, top: 24 + (652 - 952 / 1.5) / 2, width: 952, height: 952 / 1.5 };
const at = (p: Point) => ({ x: BOX.left + p[0] * BOX.width, y: BOX.top + p[1] * BOX.height });

/** A native photo without a perspective (framing `origin` as given). */
function nativePhoto(over: Partial<Composition> = {}) {
  return photo(1, 'main', { position: 1, composition: composition(1, { frame: SOURCE, frame_source: 'native', rect: SQUARE, revision: 4, ...over }) });
}

/** A keystoned table top (narrow at the far edge) and the composition the Mac stores with it. */
const TRAPEZOID: Quad = [[0.3, 0.25], [0.7, 0.25], [0.85, 0.8], [0.15, 0.8]];
const TRAPEZOID_FRAME = perspectiveFrame({ points: TRAPEZOID, aspect: 1 }, SOURCE, null)!;
function withPerspective() {
  const { frame, rectangle } = TRAPEZOID_FRAME;
  const [cx, cy] = [(rectangle[0][0] + rectangle[2][0]) / 2, (rectangle[0][1] + rectangle[2][1]) / 2];
  const side = 0.5 * (rectangle[3][1] - rectangle[0][1]);
  const rect = { x: (cx - side / 2) / frame.w, y: (cy - side / 2) / frame.h, w: side / frame.w, h: side / frame.h };
  return photo(1, 'main', { position: 1, composition: composition(1, { frame, frame_source: 'native', rect, perspective: { points: TRAPEZOID, aspect: 1 }, revision: 7 }) });
}

const handles = () => [...document.querySelectorAll<HTMLElement>('.perspective-handle')];
const handleAt = (element: HTMLElement) => ({ x: parseFloat(element.style.left), y: parseFloat(element.style.top) });
const outline = () => document.querySelector('.perspective-outline')!;
const apply = () => screen.getByRole('button', { name: 'Apply' });
const clear = () => screen.getByRole('button', { name: 'Clear' });
const aspect = () => screen.getByRole('slider', { name: 'Aspect' });
const press = (key: string, extra: KeyboardEventInit = {}) => fireEvent.keyDown(window, { key, ...extra });

/** Drags handle `index` from where it is to the point `to` (fractions of the picture). */
function drag(index: number, to: Point) {
  const handle = handles()[index];
  const from = handleAt(handle);
  const target = at(to);
  fireEvent(handle, new PointerEvent('pointerdown', { pointerId: 7, isPrimary: true, button: 0, clientX: from.x, clientY: from.y, bubbles: true }));
  fireEvent(handles()[index], new PointerEvent('pointermove', { pointerId: 7, isPrimary: true, clientX: target.x, clientY: target.y, bubbles: true }));
  fireEvent(handles()[index], new PointerEvent('pointerup', { pointerId: 7, isPrimary: true, clientX: target.x, clientY: target.y, bubbles: true }));
}

async function openNative(p = nativePhoto()) {
  layoutStage();
  await openWorkspace([view([p, photo(2, 'main', { position: 2 })])]);
  await compose();
  await waitFor(() => expect(screen.getByRole('button', { name: '4 points' })).toBeEnabled());
}

it('ne17_c3a_k_shows_four_handles_at_the_20_percent_inset_with_aspect_1_and_the_framing_handles_hidden', async () => {
  await openNative();
  expect(document.querySelectorAll('.compose-handle').length).toBeGreaterThan(0);
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  const expected = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]].map(p => at(p as Point));
  handles().map(handleAt).forEach((place, i) => {
    expect(place.x).toBeCloseTo(expected[i].x, 6);
    expect(place.y).toBeCloseTo(expected[i].y, 6);
  });
  expect(aspect()).toHaveValue('1');
  expect(clear()).toBeDisabled();
  expect(apply()).toBeEnabled();
  expect(document.querySelectorAll('.compose-handle')).toHaveLength(0);
  expect(outline()).not.toHaveClass('is-warning');
});

it('ne17_c3b_a_concave_set_disables_apply_and_warns_and_dragging_back_enables_it', async () => {
  await openNative();
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  drag(2, [0.45, 0.4]);
  expect(apply()).toBeDisabled();
  expect(outline()).toHaveClass('is-warning');
  drag(2, [0.8, 0.8]);
  expect(apply()).toBeEnabled();
  expect(outline()).not.toHaveClass('is-warning');
});

it('ne17_c3c_apply_sends_the_points_as_seen_top_left_top_right_bottom_right_bottom_left', async () => {
  vi.mocked(perspectiveSet).mockImplementation(async () => composition(1, { frame: SOURCE, frame_source: 'native', rect: SQUARE, revision: 5 }));
  await openNative();
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  // Handle 1 goes to the bottom-right corner, 2 to the bottom-left, 3 to the top-left and 4 to the top-right.
  drag(0, [0.7, 0.75]);
  drag(1, [0.25, 0.7]);
  drag(2, [0.3, 0.25]);
  drag(3, [0.75, 0.3]);
  fireEvent.click(apply());
  await waitFor(() => expect(perspectiveSet).toHaveBeenCalledTimes(1));
  const [photoId, points, sentAspect, revision] = vi.mocked(perspectiveSet).mock.calls[0];
  expect([photoId, sentAspect, revision]).toEqual([1, 1, 4]);
  const expected = [[0.3, 0.25], [0.75, 0.3], [0.7, 0.75], [0.25, 0.7]];
  points.forEach((point, i) => {
    expect(point[0]).toBeCloseTo(expected[i][0], 9);
    expect(point[1]).toBeCloseTo(expected[i][1], 9);
  });
  await waitFor(() => expect(handles()).toHaveLength(0));
});

it('ne17_c3d_escape_or_k_again_closes_placing_without_a_call', async () => {
  await openNative();
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  drag(1, [0.9, 0.1]);
  press('Escape');
  await waitFor(() => expect(handles()).toHaveLength(0));
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(0));
  expect(perspectiveSet).not.toHaveBeenCalled();
  expect(perspectiveClear).not.toHaveBeenCalled();
  expect(setComposition).not.toHaveBeenCalled();
  expect(document.querySelectorAll('.compose-handle').length).toBeGreaterThan(0);
});

it('ne17_c3e_clear_on_a_photo_with_a_perspective_sends_one_clear', async () => {
  vi.mocked(perspectiveClear).mockImplementation(async () => composition(1, { frame: SOURCE, frame_source: 'native', rect: SQUARE, revision: 8 }));
  await openNative(withPerspective());
  press('k');
  await waitFor(() => expect(clear()).toBeEnabled());
  fireEvent.click(clear());
  await waitFor(() => expect(perspectiveClear).toHaveBeenCalledTimes(1));
  expect(vi.mocked(perspectiveClear).mock.calls[0].slice(0, 2)).toEqual([1, 7]);
  expect(perspectiveSet).not.toHaveBeenCalled();
});

it('ne17_c4a_the_arrow_keys_move_the_focused_handle_1_then_10_px_and_not_the_framing', async () => {
  await openNative();
  const framing = transformOf(image());
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  const before = handleAt(handles()[0]);
  act(() => handles()[0].focus());
  press('ArrowRight');
  expect(handleAt(handles()[0]).x).toBeCloseTo(before.x + 1, 6);
  press('ArrowRight', { shiftKey: true });
  expect(handleAt(handles()[0]).x).toBeCloseTo(before.x + 11, 6);
  expect(handleAt(handles()[0]).y).toBeCloseTo(before.y, 6);
  expect(handleAt(handles()[1])).toEqual(at([0.8, 0.2]));
  expect(setComposition).not.toHaveBeenCalled();
  expect(transformOf(image())).toEqual(framing);
});

it('ne17_c5b_a_framing_drag_that_would_leave_the_valid_region_is_held_at_its_edge', async () => {
  await openNative(withPerspective());
  const { frame, valid } = TRAPEZOID_FRAME;
  // The photo dragged far to the right: the rect moves left into the region's slanted left side.
  pointer('pointerdown', 500, 350);
  pointer('pointermove', 3000, 350);
  pointer('pointerup', 3000, 350);
  await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(1));
  const rect = savedValues(0).rect;
  // The Mac's own region accepts it…
  expect(rectInValidRegion(rect, frame, valid, 0)).toBe(true);
  // …it is at the region's edge (5 px further left leaves it), and the frame's own edge is not what stopped it.
  expect(rectInValidRegion({ ...rect, x: rect.x - 5 / frame.w }, frame, valid, 0)).toBe(false);
  expect(rect.x).toBeGreaterThan(5 / frame.w);
  for (const call of vi.mocked(setComposition).mock.calls) expect(rectInValidRegion(call[1].rect, frame, valid, 0)).toBe(true);
});

it('ne17_c7a_a_needs_review_answer_shows_the_proposal_and_return_saves_it', async () => {
  const proposal = { x: 0.2, y: 0.1, w: 0.5, h: 0.75 };
  vi.mocked(perspectiveSet).mockImplementation(async () => composition(1, {
    frame: SOURCE, frame_source: 'native', rect: proposal, perspective: { points: [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]], aspect: 1 },
    origin: 'user', state: 'needs_review', review_reason: 'geometry', revision: 5,
  }));
  await openNative(nativePhoto({ origin: 'user', rect: { x: 0.3, y: 0.2, w: 0.4, h: 0.6 } }));
  press('k');
  await waitFor(() => expect(handles()).toHaveLength(4));
  fireEvent.click(apply());
  await waitFor(() => expect(document.querySelector('.compose-review')).toHaveTextContent('The photo’s geometry changed — check the framing and press Return'));
  expect(setComposition).not.toHaveBeenCalled();
  press('Enter');
  await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(1));
  const saved = savedValues(0).rect;
  expect(saved.x).toBeCloseTo(proposal.x, 6);
  expect(saved.y).toBeCloseTo(proposal.y, 6);
  expect(saved.w).toBeCloseTo(proposal.w, 6);
  expect(saved.h).toBeCloseTo(proposal.h, 6);
});
