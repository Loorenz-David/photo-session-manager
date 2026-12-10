import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA3b·U4 (plan VA3b_views_by_hand; book 08E VA-D4, VA-D11, VA-D12, VA-D17, VA-D18; master_plan_settings.md §4.9, §5 AS,
// DR, LX, UD.4): the selected line's card in the window's Assistant, and the page's keys. Rows VA3b·C12–C16, at
// `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />`; the commands are mocked at
// `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { dimensionGuideDimensionAdd, dimensionGuideLineRemove, dimensionGuideLineSet } from '@/services/dimensionGuide';
import { viewDraftAdd, viewDraftConfirm, viewDraftUpdate } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import {
  HEIGHT_SPEC, ON, PLACED, TYPE, WIDTH_LINE, WIDTH_SPEC, addButton, canvas, commandZ, dim, draft, guide, install, line, lineRow, lineRows, press, showViews, status, stubStage,
  world,
} from './va3b_fixture';

beforeEach(() => { install(); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const EMPTY = 'Select a line to edit it. To add one, use + Add line, or just draw on the example.';
const card = () => screen.getByRole('region', { name: 'Assistant' });
const order = (mock: unknown) => vi.mocked(mock as ReturnType<typeof vi.fn>).mock.invocationCallOrder[0];
/** The page with a line selected from the list: its card is open. */
async function selectLine(title: string) {
  await canvas();
  fireEvent.click(lineRow(title));
  return screen.findByRole('region', { name: 'Assistant' });
}
/** The page with one drawn line that has no measurement yet (draft 40), selected. */
async function showDraft() {
  install(world({ drafts: [draft(40)] }));
  await showViews();
  return selectLine('Pick measurement');
}
const measures = () => within(card()).getByRole('combobox', { name: 'Measures' });
/** Leg gap: a gap between the legs, drawn across the opening; Extensions: one line per extension, above the piece. */
const GAP_SPEC = { rule: 'gap', at: 0.1, pick: 'outermost', side: 'bottom', row: 1, direction: 'straight', flip: false };
const PARTS_SPEC = { rule: 'parts', part: 'extension', total: false, side: 'top', row: 0, direction: 'straight', flip: false };
const LEG_GAP = { ...dim(5, 'leg_gap'), label: 'Leg gap' };
const withGap = () => world({
  guide: guide({
    dimensions: [...guide().dimensions, LEG_GAP],
    lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, HEIGHT_SPEC), line(14, 3, 5, GAP_SPEC), line(15, 3, 4, PARTS_SPEC)],
  }),
  placed: { ...PLACED, 5: { a: { x: 0.2, y: 0.6, words: null }, b: { x: 0.8, y: 0.6, words: null } }, 4: { a: { x: 0.2, y: 0.1, words: null }, b: { x: 0.8, y: 0.1, words: null } } },
});
const openFine = () => fireEvent.click(within(card()).getByRole('button', { name: 'Fine placement' }));
/** Moves a slider of the card and lets it go. */
function slide(name: string, value: number) {
  const slider = within(card()).getByRole('slider', { name });
  fireEvent.change(slider, { target: { value: String(value) } });
  fireEvent.blur(slider);
}

// ── C12: the card (AS.2–AS.4, VA-D4, VA-D7) ─────────────────────────────────────────────────────────────

it('va3b_c12a_a_selected_line_opens_its_card_in_the_assistant', async () => {
  // The assistant is on here (no line is drawn): off, the card says why instead of what the assistant is for (VA4b).
  install(world({ assistant: ON }));
  await showViews();
  await canvas();
  // Nothing selected: the circle opens the card on what the assistant is for here.
  fireEvent.click(screen.getByRole('button', { name: 'Assistant' }));
  expect(within(card()).getByText(EMPTY)).toBeInTheDocument();
  fireEvent.click(within(card()).getByRole('button', { name: 'Minimise' }));
  expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();

  fireEvent.click(lineRow('Width'));

  const open = await screen.findByRole('region', { name: 'Assistant' });
  expect(within(open).getByText('✦ Assistant')).toBeInTheDocument();
  expect(within(open).getByText('Dimensions · Front')).toBeInTheDocument();
  const subject = open.querySelector('.sk-assistant-subject') as HTMLElement;
  expect(within(subject).getByText('Width')).toBeInTheDocument();
  expect(within(subject).getByText('Confirmed')).toBeInTheDocument();
  expect(within(open).queryByText(EMPTY)).toBeNull();
});

// ── C13: a drawn line gets its measurement (VA-D11, VA-D17, DR.4, LA3) ──────────────────────────────────

it('va3b_c13a_picking_a_measurement_confirms_the_drawn_line', async () => {
  const open = await showDraft();
  expect(within(open).getByText('Pick what this line measures, then drag the dots onto its two ends on the piece.')).toBeInTheDocument();

  await chooseValue(measures(), '3');

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledTimes(1);
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { dimension_id: 3 });
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  expect(order(viewDraftUpdate)).toBeLessThan(order(viewDraftConfirm));
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Confirmed']));
  expect(lineRow('Depth')).toHaveAttribute('aria-current', 'true');
});

it('va3b_c13b_a_shop_field_is_added_as_the_lines_measurement', async () => {
  await showDraft();

  await chooseValue(measures(), 'field:floor_clearance');

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(dimensionGuideDimensionAdd).toHaveBeenCalledWith(TYPE, 'floor_clearance');
  // The new measurement's id is the one the Mac answered (100).
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { dimension_id: 100 });
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  expect(order(dimensionGuideDimensionAdd)).toBeLessThan(order(viewDraftUpdate));
  expect(order(viewDraftUpdate)).toBeLessThan(order(viewDraftConfirm));
  await waitFor(() => expect(lineRows()).toContain('Floor clearance · Confirmed'));
});

it('va3b_c13c_a_sum_of_measurements_is_one_line', async () => {
  await showDraft();

  await chooseValue(measures(), 'sum');
  const add = await within(card()).findByRole('button', { name: 'Add sum line' });
  expect(add).toBeDisabled();
  fireEvent.click(within(card()).getByRole('checkbox', { name: 'Width' }));
  expect(add).toBeDisabled();
  fireEvent.click(within(card()).getByRole('checkbox', { name: 'Extensions' }));
  expect(add).toBeEnabled();
  expect(viewDraftUpdate).not.toHaveBeenCalled();
  fireEvent.click(add);

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { sum_of: [1, 4], kind: 'sum' });
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  expect(await within(card()).findByText('Sum (Width + Extensions)')).toBeInTheDocument();
  expect(lineRows()).toContain('Width + Extensions · Confirmed');
});

// ── C14: a confirmed line's measurement, Drawn and Kind (DR.4, VA-D11, LA2, LC6) ────────────────────────

it('va3b_c14a_another_measurement_replaces_the_confirmed_line', async () => {
  await showViews();
  await selectLine('Width');

  await chooseValue(measures(), '3');

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  expect(viewDraftAdd).toHaveBeenCalledWith(3, null, {
    line_id: WIDTH_LINE, dimension_id: 3, a: { x: PLACED[1].a.x, y: PLACED[1].a.y }, b: { x: PLACED[1].b.x, y: PLACED[1].b.y }, kind: 'single', placement: 'outside',
    side: 'bottom', sum_of: [],
  });
  expect(viewDraftConfirm).toHaveBeenCalledWith(100);
  await waitFor(() => expect(lineRows()).toEqual(['Depth · Confirmed', 'Height · Confirmed']));
});

it('va3b_c14b_drawn_changes_the_placement_and_kind_follows_the_measurement', async () => {
  install(withGap());
  await showViews();
  await selectLine('Leg gap');
  const drawn = within(card()).getByRole('group', { name: 'Drawn' });
  expect(within(drawn).getByRole('button', { name: 'Across' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(card()).getByText('One line')).toBeInTheDocument();

  fireEvent.click(within(drawn).getByRole('button', { name: 'Outside' }));

  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineSet).toHaveBeenCalledWith(3, 5, { ...GAP_SPEC, placement: 'outside' });

  fireEvent.click(lineRow('Extensions'));
  expect(await within(card()).findByText('One per extension')).toBeInTheDocument();
});

// ── C15: Fine placement (VA-D11, VA-D12, LX.2, LX.3, LA2) ───────────────────────────────────────────────

it('va3b_c14b_a_line_that_goes_outside_never_takes_a_row_another_line_holds', async () => {
  // Width is drawn across the top; Depth already holds the bottom's first row (the Mac refuses a taken side and row).
  const ACROSS = { rule: 'example', side: 'bottom', row: 0, direction: 'straight', flip: false, placement: 'across', ends: { a: { x: 0.125, y: 0.15, words: null }, b: { x: 0.875, y: 0.15, words: null } } };
  install(world({
    guide: guide({ lines: [line(11, 3, 1, ACROSS), line(12, 3, 2, HEIGHT_SPEC), line(13, 3, 3, WIDTH_SPEC)] }),
    placed: { ...PLACED, 3: { a: { x: 0.2, y: 0.95, words: null }, b: { x: 0.8, y: 0.95, words: null } } },
  }));
  await showViews();
  await selectLine('Width');

  fireEvent.click(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Outside' }));

  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineSet).toHaveBeenCalledWith(3, 1, { ...ACROSS, placement: 'outside', row: 1 });
});

it('va3b_c15a_fine_placement_sets_the_side_the_distance_and_the_number', async () => {
  await showViews();
  await selectLine('Width');
  // Behind its disclosure until asked for.
  expect(within(card()).queryByRole('group', { name: 'Side' })).toBeNull();
  openFine();
  expect(within(card()).queryByRole('slider', { name: 'Drawn at' })).toBeNull();

  fireEvent.click(within(within(card()).getByRole('group', { name: 'Side' })).getByRole('button', { name: 'Top' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  slide('Distance', 34);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  fireEvent.click(within(within(card()).getByRole('group', { name: 'Number' })).getByRole('button', { name: 'Above' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(3));

  expect(vi.mocked(dimensionGuideLineSet).mock.calls).toEqual([
    [3, 1, { ...WIDTH_SPEC, side: 'top' }],
    [3, 1, { ...WIDTH_SPEC, side: 'top', distance: 1 }],
    [3, 1, { ...WIDTH_SPEC, side: 'top', distance: 1, number_side: 'above' }],
  ]);
  expect(within(card()).queryByRole('slider', { name: 'Drawn at' })).toBeNull();
});

it('va3b_c15b_a_gap_drawn_across_sets_its_height_in_the_opening', async () => {
  install(withGap());
  await showViews();
  await selectLine('Leg gap');
  openFine();

  slide('Drawn at', 30);

  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineSet).toHaveBeenCalledWith(3, 5, { ...GAP_SPEC, across_height: 0.3 });

  // Drawn Outside, a gap has no height in the opening.
  fireEvent.click(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Outside' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(within(card()).queryByRole('slider', { name: 'Drawn at' })).toBeNull());
  expect(within(card()).getByRole('slider', { name: 'Distance' })).toBeInTheDocument();
});

// ── C16: the keys (VA-D18, UD.4) ────────────────────────────────────────────────────────────────────────

it('va3b_c16a_backspace_deletes_the_selected_line_and_undo_writes_it_back', async () => {
  await showViews();
  await selectLine('Width');

  fireEvent.keyDown(document.body, { key: 'Backspace' });

  await waitFor(() => expect(dimensionGuideLineRemove).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineRemove).toHaveBeenCalledWith(WIDTH_LINE);
  await waitFor(() => expect(lineRows()).toEqual(['Height · Confirmed']));

  commandZ();

  await waitFor(() => expect(status()).toContain('Undone'));
  expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1);
  expect(dimensionGuideLineSet).toHaveBeenCalledWith(3, 1, WIDTH_SPEC);
  expect(lineRows()).toContain('Width · Confirmed');
});

it('va3b_c16b_backspace_in_a_field_is_the_fields_own', async () => {
  await showViews();
  await selectLine('Width');
  openFine();
  const distance = within(card()).getByRole('slider', { name: 'Distance' });
  distance.focus();

  fireEvent.keyDown(distance, { key: 'Backspace' });
  fireEvent.keyDown(distance, { key: 'Delete' });

  await new Promise(resolve => setTimeout(resolve, 20));
  expect(dimensionGuideLineRemove).not.toHaveBeenCalled();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed']);
});

it('va3b_c16c_esc_lets_go_of_the_menu_then_the_armed_measurement_then_the_selection', async () => {
  // The assistant is on here (no line is drawn): the card's last text is what the assistant is for (VA4b).
  install(world({ assistant: ON }));
  await showViews();
  await selectLine('Width');
  press(addButton());
  fireEvent.click(within(await screen.findByRole('menu')).getByRole('menuitem', { name: 'Depth' }));
  await waitFor(() => expect(addButton()).toHaveTextContent('Drawing Depth… (Esc to cancel)'));
  await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
  press(addButton());
  const menu = await screen.findByRole('menu');

  // 1: the open menu closes; the measurement stays armed.
  fireEvent.keyDown(menu, { key: 'Escape' });
  await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
  expect(addButton()).toHaveTextContent('Drawing Depth… (Esc to cancel)');

  // 2: the armed measurement is let go; the line stays selected.
  fireEvent.keyDown(document.body, { key: 'Escape' });
  await waitFor(() => expect(addButton()).toHaveTextContent('+ Add line'));
  expect(lineRow('Width')).toHaveAttribute('aria-current', 'true');

  // 3: the selection is let go; the card stays open on what the assistant is for.
  fireEvent.keyDown(document.body, { key: 'Escape' });
  await waitFor(() => expect(lineRow('Width')).not.toHaveAttribute('aria-current'));
  expect(within(card()).getByText(EMPTY)).toBeInTheDocument();
});
