import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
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

import { toast } from 'sonner';
import { illustrationKeepAsGuide, illustrationPointsGet, illustrationPointsReset, illustrationPointsSet, illustrationSendBack, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';
import { toNormalised } from '../PlacePoints';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
/** The displayed drawing's box: every element answers this, so a pointer position maps as on a real screen. */
let box = { left: 0, top: 0, width: 1000, height: 1000 };
beforeEach(() => {
  box = { left: 0, top: 0, width: 1000, height: 1000 };
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(() => ({ ...box, right: box.left + box.width, bottom: box.top + box.height, x: box.left, y: box.top, toJSON: () => ({}) }));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

function card(partial: Partial<IllustrationCard>): IllustrationCard {
  return {
    illustration_id: 22, view_id: 2, name: 'Side', shot: 2, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null, webp_path: '/data/illustrations/cd/cd34.webp',
    other_attempt: false, unplaced: [], corrections_today: 2, max_corrections: 5, source_photo_id: 12, style_note: null, ...partial,
  };
}
const front = (partial: Partial<IllustrationCard> = {}) => card({ illustration_id: 21, view_id: 1, name: 'Front', shot: 1, webp_path: '/data/illustrations/ab/ab12.webp', source_photo_id: 11, ...partial });
const strip = (cards: IllustrationCard[]): IllustrationsView => ({ needs_approval: true, item_type: 'Dining tables', cards });
const line = (partial: Partial<PlaceLine>): PlaceLine => ({ line_id: 5, name: 'Seat height', side: 'right', direction: 'straight', a: null, b: null, origin: null, part: null, ...partial });
const place = (lines: PlaceLine[]): PlaceView => ({ drawing_path: '/data/illustrations/render/layer-22.webp', width: 1000, height: 1000, lines });

function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
  };
}
async function panel(cards: IllustrationCard[]) {
  list.mockResolvedValue(strip(cards));
  render(
    <PhotoPanel photos={[photo(11), photo(12)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  return screen.findByRole('article', { name: cards[0].name });
}
/** Opens Place points on the first card, over the given lines. */
async function placing(shown: IllustrationCard, lines: PlaceLine[]) {
  vi.mocked(illustrationPointsGet).mockResolvedValue(place(lines));
  fireEvent.click(within(await panel([shown])).getByRole('button', { name: 'Place points' }));
  const group = await screen.findByRole('group', { name: 'Place points' });
  await within(group).findByRole('img', { name: `${shown.name} drawing` });
  return group;
}
const surface = (group: HTMLElement) => group.querySelector('.place-surface') as HTMLElement;
const handle = (group: HTMLElement, end: 1 | 2, name = 'Seat height') => within(group).getByRole('button', { name: `End ${end} of ${name}` });
const position = (node: HTMLElement) => [node.style.left, node.style.top];
function drag(node: HTMLElement, from: [number, number], to: [number, number]) {
  fireEvent.mouseDown(node, { clientX: from[0], clientY: from[1] });
  fireEvent.mouseMove(window, { clientX: to[0], clientY: to[1] });
  fireEvent.mouseUp(window, { clientX: to[0], clientY: to[1] });
}

it('id3_c23a_place_points_opens_on_the_drawing_with_names_only', async () => {
  const group = await placing(card({ state: 'needs_points', unplaced: ['Seat height'] }), [
    line({ line_id: 4, name: 'Height', a: { x: 0.9, y: 0.1 }, b: { x: 0.9, y: 0.9 }, origin: 'rule' }),
    line({ a: { x: 0.6, y: 0.5 }, b: null }),
  ]);
  expect(illustrationPointsGet).toHaveBeenCalledWith(22);
  // The drawing layer alone: the frame the points are stored in.
  expect(within(group).getByRole('img', { name: 'Side drawing' })).toHaveAttribute('src', 'asset:///data/illustrations/render/layer-22.webp');
  expect(within(group).getByText('Side · Seat height')).toBeInTheDocument();
  expect(within(group).getByText('Drag the two ends, or click where each end goes.')).toBeInTheDocument();
  expect(Array.from(group.querySelectorAll('.dimension-stage-actions button')).map(button => button.textContent)).toEqual(['Reset points', 'Cancel', 'Done']);
  // IC4 (PP1, PP2; re-derived): every line is listed by name, the unplaced one picked; its placed end is a handle,
  // the other appears where it is put.
  expect(within(within(group).getByRole('group', { name: 'Lines' })).getAllByRole('button').map(button => button.textContent)).toEqual(['Height', 'Seat height · not placed']);
  expect(within(group).getByRole('button', { name: 'Seat height · not placed' })).toHaveAttribute('aria-pressed', 'true');
  expect(position(handle(group, 1))).toEqual(['60%', '50%']);
  // A click fills the missing end; the placed one stays.
  fireEvent.click(surface(group), { clientX: 600, clientY: 900 });
  expect(group.querySelectorAll('.place-handle')).toHaveLength(2);
  expect(position(handle(group, 1))).toEqual(['60%', '50%']);
  expect(position(handle(group, 2))).toEqual(['60%', '90%']);
  // Names, never a value.
  expect(group.textContent).not.toMatch(/\d+\s*cm|\d+[.,]\d+/);
});

it('id3_c23b_two_clicks_place_end_1_then_end_2', async () => {
  const group = await placing(card({ state: 'needs_points', unplaced: ['Seat height'] }), [line({})]);
  expect(group.querySelectorAll('.place-handle')).toHaveLength(0);
  fireEvent.click(surface(group), { clientX: 700, clientY: 410 });
  fireEvent.click(surface(group), { clientX: 700, clientY: 920 });
  expect(position(handle(group, 1))).toEqual(['70%', '41%']);
  expect(position(handle(group, 2))).toEqual(['70%', '92%']);
  expect(illustrationPointsSet).not.toHaveBeenCalled();
  vi.mocked(illustrationPointsGet).mockResolvedValue(place([line({ a: { x: 0.7, y: 0.41 }, b: { x: 0.7, y: 0.92 }, origin: 'human' })]));
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(1));
  expect(illustrationPointsSet).toHaveBeenCalledWith(22, 5, { x: 0.7, y: 0.41 }, { x: 0.7, y: 0.92 });
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Place points' })).toBeNull());
});

it('id3_c23c_drag_moves_an_end_and_a_straight_line_stays_on_its_axis', async () => {
  box = { left: 0, top: 0, width: 500, height: 500 };
  let group = await placing(card({}), [line({ direction: 'aligned', a: { x: 0.3, y: 0.4 }, b: { x: 0.8, y: 0.6 }, origin: 'model' })]);
  drag(handle(group, 1), [150, 200], [200, 200]);
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(1));
  const [, , a, b] = vi.mocked(illustrationPointsSet).mock.calls[0];
  expect(a.x).toBeCloseTo(0.4, 10);
  expect(a.y).toBeCloseTo(0.4, 10);
  expect(b).toEqual({ x: 0.8, y: 0.6 });
  cleanup();

  group = await placing(card({}), [line({ side: 'right', direction: 'straight', a: { x: 0.7, y: 0.4 }, b: { x: 0.7, y: 0.9 }, origin: 'rule' })]);
  const shown = () => { const drawn = within(group).getByTestId('place-line'); return ['x1', 'y1', 'x2', 'y2'].map(name => Number(drawn.getAttribute(name))); };
  expect(shown()).toEqual([0.7, 0.4, 0.7, 0.9]);
  // Sideways: the line is still vertical and as long as before.
  drag(handle(group, 2), [350, 450], [450, 450]);
  expect(position(handle(group, 2))).toEqual(['90%', '90%']);
  expect(shown()).toEqual([0.7, 0.4, 0.7, 0.9]);
  // Up: only its length changes.
  drag(handle(group, 2), [450, 450], [450, 300]);
  expect(shown()).toEqual([0.7, 0.4, 0.7, 0.6]);
});

it('id3_c24a_pointer_position_maps_to_the_drawing_frame', () => {
  const square = { width: 1000, height: 1000 };
  expect(toNormalised(700, 410, { left: 0, top: 0, width: 1000, height: 1000 }, square)).toEqual({ x: 0.7, y: 0.41 });
  // A wide box shows the square drawing 400 px wide, 200 px in from the left.
  const wide = { left: 100, top: 50, width: 800, height: 400 };
  expect(toNormalised(500, 250, wide, square)).toEqual({ x: 0.5, y: 0.5 });
  expect(toNormalised(400, 150, wide, square)).toEqual({ x: 0.25, y: 0.25 });
  // A tall drawing in a square box: letterboxed left and right.
  expect(toNormalised(300, 150, { left: 0, top: 0, width: 600, height: 600 }, { width: 500, height: 1000 })).toEqual({ x: 0.5, y: 0.25 });
  // Outside the drawing (in the letterbox, or past the box): the nearest edge.
  expect(toNormalised(150, 20, wide, square)).toEqual({ x: 0, y: 0 });
  expect(toNormalised(2000, 2000, wide, square)).toEqual({ x: 1, y: 1 });
  expect(toNormalised(750, 250, wide, square)).toEqual({ x: 1, y: 0.5 });
  // Nothing displayed yet: no division by zero.
  expect(toNormalised(10, 10, { left: 0, top: 0, width: 0, height: 0 }, square)).toEqual({ x: 0, y: 0 });
});

it('id3_c24b_reset_points_on_a_human_line', async () => {
  const group = await placing(card({}), [line({ a: { x: 0.2, y: 0.2 }, b: { x: 0.2, y: 0.8 }, origin: 'human' })]);
  vi.mocked(illustrationPointsGet).mockResolvedValue(place([line({ a: { x: 0.7, y: 0.4 }, b: { x: 0.7, y: 0.9 }, origin: 'rule' })]));
  fireEvent.click(within(group).getByRole('button', { name: 'Reset points' }));
  await waitFor(() => expect(illustrationPointsReset).toHaveBeenCalledWith(22, 5));
  expect(illustrationPointsReset).toHaveBeenCalledTimes(1);
  // The ends are where the app puts them again, and there is nothing left to reset.
  await waitFor(() => expect(position(handle(group, 1))).toEqual(['70%', '40%']));
  expect(within(group).getByRole('button', { name: 'Reset points' })).toBeDisabled();
  expect(illustrationPointsSet).not.toHaveBeenCalled();
});

it('id3_c24c_cancel_sends_nothing_and_the_ends_are_back', async () => {
  const group = await placing(card({}), [line({ direction: 'aligned', a: { x: 0.3, y: 0.4 }, b: { x: 0.8, y: 0.6 }, origin: 'model' })]);
  drag(handle(group, 1), [300, 400], [100, 100]);
  expect(position(handle(group, 1))).toEqual(['10%', '10%']);
  fireEvent.click(within(group).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Place points' })).toBeNull());
  expect(illustrationPointsSet).not.toHaveBeenCalled();
  expect(illustrationPointsReset).not.toHaveBeenCalled();
  // The large view is still open; Place points again shows the stored ends.
  fireEvent.click(within(screen.getByRole('dialog', { name: 'Side drawing' })).getByRole('button', { name: 'Place points' }));
  const again = await screen.findByRole('group', { name: 'Place points' });
  await waitFor(() => expect(position(handle(again, 1))).toEqual(['30%', '40%']));
});

// IC4 (PP1–PP4; re-derived): the lines are picked by name instead of stepped through with Previous / Next.
it('id3_c25a_two_unplaced_lines_are_picked_by_name_and_done_sends_both', async () => {
  const group = await placing(card({ state: 'needs_points', unplaced: ['Seat height', 'Arm height'] }), [line({}), line({ line_id: 6, name: 'Arm height' })]);
  expect(within(group).getByRole('button', { name: 'Seat height · not placed' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(group).queryByRole('button', { name: 'Previous line' })).toBeNull();
  fireEvent.click(surface(group), { clientX: 700, clientY: 410 });
  fireEvent.click(surface(group), { clientX: 700, clientY: 920 });
  fireEvent.click(within(group).getByRole('button', { name: 'Arm height · not placed' }));
  expect(within(group).getByText('Side · Arm height')).toBeInTheDocument();
  expect(within(group).getByRole('button', { name: 'Arm height · not placed' })).toHaveAttribute('aria-pressed', 'true');
  expect(group.querySelectorAll('.place-handle')).toHaveLength(0);
  fireEvent.click(surface(group), { clientX: 200, clientY: 300 });
  fireEvent.click(surface(group), { clientX: 200, clientY: 920 });
  fireEvent.click(within(group).getByRole('button', { name: 'Seat height' }));
  expect(position(handle(group, 1))).toEqual(['70%', '41%']);
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledTimes(2));
  expect(vi.mocked(illustrationPointsSet).mock.calls).toEqual([
    [22, 5, { x: 0.7, y: 0.41 }, { x: 0.7, y: 0.92 }],
    [22, 6, { x: 0.2, y: 0.3 }, { x: 0.2, y: 0.92 }],
  ]);
});

it('id3_c25b_photo_is_for_reference_and_the_ends_stay_on_the_drawing', async () => {
  const group = await placing(card({}), [line({ direction: 'aligned', a: { x: 0.3, y: 0.4 }, b: { x: 0.8, y: 0.6 }, origin: 'model' })]);
  drag(handle(group, 1), [300, 400], [100, 100]);
  fireEvent.click(within(group).getByRole('button', { name: 'Photo' }));
  expect(within(group).getByRole('img', { name: 'Side photo' })).toHaveAttribute('src', 'asset:///previews/12/adjusted-1.jpg');
  // No handle over the photo, and a click on it places nothing.
  expect(surface(group)).not.toBeVisible();
  expect(within(group).queryByRole('button', { name: 'End 1 of Seat height' })).toBeNull();
  fireEvent.click(within(group).getByRole('img', { name: 'Side photo' }), { clientX: 900, clientY: 900 });
  fireEvent.click(within(group).getByRole('button', { name: 'Drawing' }));
  expect(surface(group)).toBeVisible();
  expect(position(handle(group, 1))).toEqual(['10%', '10%']);
  expect(position(handle(group, 2))).toEqual(['80%', '60%']);
});

const sendBack = async (shown: IllustrationCard) => {
  fireEvent.click(within(await panel([shown])).getByRole('button', { name: 'Send back' }));
  return screen.findByRole('dialog', { name: 'Send back to the illustrator' });
};

it('id3_c26a_send_back_popover_says_what_it_is_for_and_counts', async () => {
  const popover = await sendBack(front());
  expect(within(popover).getByText('Send back to the illustrator')).toBeInTheDocument();
  expect(within(popover).getByText('Say what is wrong in the drawing. Numbers come from the fields and cannot be changed here.')).toBeInTheDocument();
  expect(within(popover).getByText('2 of 5 today')).toBeInTheDocument();
});

it('id3_c26b_note_sent_popover_closes_and_the_card_is_drawing', async () => {
  const popover = await sendBack(front());
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'the left armrest is missing' } });
  list.mockResolvedValue(strip([front({ state: 'drawing', corrections_today: 3 })]));
  fireEvent.click(within(popover).getByRole('button', { name: 'Send back' }));
  await waitFor(() => expect(illustrationSendBack).toHaveBeenCalledWith(21, 'the left armrest is missing'));
  expect(illustrationSendBack).toHaveBeenCalledTimes(1);
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Send back to the illustrator' })).toBeNull());
  expect(await within(screen.getByRole('article', { name: 'Front' })).findByText('Drawing…')).toBeInTheDocument();
});

it('id3_c26c_empty_note_cannot_be_sent', async () => {
  const popover = await sendBack(front());
  const send = within(popover).getByRole('button', { name: 'Send back' });
  expect(send).toBeDisabled();
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: '   ' } });
  expect(send).toBeDisabled();
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'x' } });
  expect(send).toBeEnabled();
  expect(illustrationSendBack).not.toHaveBeenCalled();
});

it('id3_c27a_at_the_limit_send_is_disabled_and_a_limit_answer_is_said', async () => {
  let popover = await sendBack(front({ corrections_today: 5 }));
  expect(within(popover).getByText('5 of 5 today')).toBeInTheDocument();
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'the left armrest is missing' } });
  expect(within(popover).getByRole('button', { name: 'Send back' })).toBeDisabled();
  cleanup();

  // The count on screen is behind (another correction ran since): the engine's refusal is said.
  vi.mocked(illustrationSendBack).mockRejectedValueOnce({ code: 'correction_limit', message: 'correction_limit' });
  popover = await sendBack(front({ corrections_today: 4 }));
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'the left armrest is missing' } });
  fireEvent.click(within(popover).getByRole('button', { name: 'Send back' }));
  expect(await within(popover).findByRole('alert')).toHaveTextContent('No corrections left today for this drawing.');
});

it('id3_c27b_another_failure_keeps_the_note_and_shows_the_error', async () => {
  vi.mocked(illustrationSendBack).mockRejectedValueOnce({ code: 'provider', message: 'The illustrator could not be reached' });
  const popover = await sendBack(front());
  fireEvent.change(within(popover).getByRole('textbox'), { target: { value: 'the left armrest is missing' } });
  fireEvent.click(within(popover).getByRole('button', { name: 'Send back' }));
  expect(await within(popover).findByRole('alert')).toHaveTextContent('The illustrator could not be reached');
  expect(within(popover).getByRole('textbox')).toHaveValue('the left armrest is missing');
  expect(within(popover).getByRole('button', { name: 'Send back' })).toBeEnabled();
});

const keep = async (shown: IllustrationCard) => fireEvent.click(within(await panel([shown])).getByRole('button', { name: 'Keep as guide' }));

it('id3_c28a_first_keep_says_so', async () => {
  vi.mocked(illustrationKeepAsGuide).mockResolvedValue({ kind: 'kept', kept_at: 1 });
  await keep(front());
  await waitFor(() => expect(toast.success).toHaveBeenCalledWith('Kept as the Front guide for Dining tables'));
  expect(illustrationKeepAsGuide).toHaveBeenCalledTimes(1);
  expect(illustrationKeepAsGuide).toHaveBeenCalledWith(21, false);
  expect(screen.queryByRole('dialog')).toBeNull();
});

it('id3_c28b_existing_reference_asks_before_replacing', async () => {
  vi.mocked(illustrationKeepAsGuide).mockResolvedValue({ kind: 'needs_confirm', kept_at: 1 });
  await keep(front());
  const dialog = await screen.findByRole('dialog', { name: 'Replace the reference drawing for Front?' });
  expect(within(dialog).getByRole('button', { name: 'Keep current' })).toBeInTheDocument();
  expect(within(dialog).getByRole('button', { name: 'Replace' })).toBeInTheDocument();
  expect(toast.success).not.toHaveBeenCalled();
});

it('id3_c28c_replace_keeps_it_and_says_so', async () => {
  vi.mocked(illustrationKeepAsGuide).mockResolvedValueOnce({ kind: 'needs_confirm', kept_at: 1 }).mockResolvedValue({ kind: 'kept', kept_at: 2 });
  await keep(front());
  fireEvent.click(within(await screen.findByRole('dialog', { name: 'Replace the reference drawing for Front?' })).getByRole('button', { name: 'Replace' }));
  await waitFor(() => expect(illustrationKeepAsGuide).toHaveBeenCalledTimes(2));
  expect(illustrationKeepAsGuide).toHaveBeenLastCalledWith(21, true);
  await waitFor(() => expect(toast.success).toHaveBeenCalledWith('Kept as the Front guide for Dining tables'));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
});

it('id3_c28d_keep_current_makes_no_second_call', async () => {
  vi.mocked(illustrationKeepAsGuide).mockResolvedValue({ kind: 'needs_confirm', kept_at: 1 });
  await keep(front());
  fireEvent.click(within(await screen.findByRole('dialog', { name: 'Replace the reference drawing for Front?' })).getByRole('button', { name: 'Keep current' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(illustrationKeepAsGuide).toHaveBeenCalledTimes(1);
  expect(toast.success).not.toHaveBeenCalled();
});

it('id3_c28e_keep_as_guide_not_offered_on_needs_check_or_removed', async () => {
  for (const shown of [front({ state: 'needs_check', reason: 'One leg may be missing' }), front({ state: 'removed' })]) {
    const article = await panel([shown]);
    expect(within(article).queryByRole('button', { name: 'Keep as guide' })).toBeNull();
    fireEvent.click(within(article).getByRole('button', { name: 'Open Front' }));
    expect(within(await screen.findByRole('dialog', { name: 'Front drawing' })).queryByRole('button', { name: 'Keep as guide' })).toBeNull();
    cleanup();
  }
});
