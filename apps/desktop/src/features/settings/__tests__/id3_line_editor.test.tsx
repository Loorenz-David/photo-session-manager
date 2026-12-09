import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';
import type { Template } from '@/services/templates';

vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number, highlight: number | null) => `/data/illustrations/render/ref-${viewId}-${highlight ?? 'none'}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));

import { dimensionGuideFields, dimensionGuideGet, dimensionGuideLineAdd, dimensionGuideLineRemove, dimensionGuideLineSet } from '@/services/dimensionGuide';
import { illustrationReferenceRender } from '@/services/illustrations';
import { getTemplate, listTemplates } from '@/services/templates';
import { choose, chooseValue, optionsOf } from '@/test/select';
import { DimensionsSection } from '../DimensionsSection';

const TYPE = 'Dining chairs';
const FIELDS = [
  { key: 'custom.width', label: 'Width', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.leg_gap', label: 'Leg gap', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.seat_width', label: 'Seat width', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.seat_height', label: 'Seat height', unit_names: '{}', core_type: 'dimension' },
];
const container = (id: number, shoot_no: number, example_path: string | null = null) => ({
  id, final_no: shoot_no, shoot_no, example_file: example_path ? 'x.jpg' : null, example_path,
  presets: { split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null as string | null, description: null as string | null,
});
const template = (first: string | null = '/templates/ex1.jpg'): Template => ({ id: 8, item_type: TYPE, containers: [container(11, 1, first), container(12, 2)] });
const dim = (id: number, attribute_key: string) => ({ id, attribute_key, label: null, hint: null, required: true, field_missing: false });
const DIMS = [dim(1, 'custom.width'), dim(2, 'custom.leg_gap'), dim(3, 'custom.seat_width'), dim(4, 'custom.seat_height')];
const FRONT = { id: 1, name: 'Front', container_id: 11, detail_of: null };
const SIDE = { id: 2, name: 'Side', container_id: 12, detail_of: null };
type Spec = Record<string, unknown>;
const EXTENT: Spec = { rule: 'extent', side: 'bottom', row: 0, direction: 'straight', flip: false };
const GAP: Spec = { rule: 'gap', at: 0.1, pick: 'outermost', side: 'bottom', row: 1, direction: 'straight', flip: false };
const SPOTS: Spec = { rule: 'spots', a: { spot: 'front left corner of the seat' }, b: { spot: 'front right corner of the seat' }, side: 'top', row: 0, direction: 'aligned', flip: false };
const line = (id: number, dimension_id: number, spec: Spec, view_id = 1) => ({ id, view_id, dimension_id, spec: JSON.stringify(spec) });
/** Front with Width (extent), Leg gap (gap) and Seat width (named spots, aligned). */
const guide = (specs: { width?: Spec; gap?: Spec; seat?: Spec } = {}, partial: Partial<DimensionGuide> = {}): DimensionGuide => ({
  item_type: TYPE, dimensions: DIMS, views: [FRONT, SIDE], references: [],
  lines: [line(101, 1, specs.width ?? EXTENT), line(102, 2, specs.gap ?? GAP), line(103, 3, specs.seat ?? SPOTS)],
  ...partial,
});

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(template());
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function show(loaded: DimensionGuide = guide()) {
  vi.mocked(dimensionGuideGet).mockResolvedValue(loaded);
  render(<DimensionsSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: TYPE } });
  await screen.findByRole('region', { name: 'Lines on Front' });
}
const lineRow = (id: number) => screen.getByTestId(`guide-line-${id}`);
const pick = (id: number) => fireEvent.click(within(lineRow(id)).getByRole('button', { pressed: undefined, name: /·/ }));
const group = (name: string) => screen.getByRole('group', { name });
const lastSpec = () => vi.mocked(dimensionGuideLineSet).mock.calls.at(-1)!;
/** The next `line_set` answers the guide with these specs. */
const answers = (specs: Parameters<typeof guide>[0]) => vi.mocked(dimensionGuideLineSet).mockResolvedValueOnce(guide(specs));

it('id3_c7a_line_list_names_rule_side_and_row_from_1', async () => {
  await show();
  const rows = within(screen.getByRole('region', { name: 'Lines on Front' })).getAllByRole('listitem');
  expect(rows.map(row => within(row).getByRole('button', { name: /·/ }).textContent)).toEqual([
    'WidthOuter edges · bottom · row 1', 'Leg gapGap · across · 50 %', 'Seat widthNamed spot · aligned', // CR36 (§6 v22): a gap reads Across
  ]);
});

it('id3_c7b_clicking_a_row_outlines_it_and_highlights_its_line_on_the_example', async () => {
  await show();
  expect(lineRow(101)).toHaveAttribute('data-selected', 'true');
  pick(102);
  expect(lineRow(102)).toHaveAttribute('data-selected', 'true');
  expect(lineRow(101)).toHaveAttribute('data-selected', 'false');
  expect(screen.getByTestId('example-line-102')).toHaveAttribute('data-selected', 'true');
  expect(screen.getByTestId('example-line-101')).toHaveAttribute('data-selected', 'false');
  expect(screen.getByTestId('example-line-103')).toHaveAttribute('data-selected', 'false');
});

it('id3_c8a_placed_by_gap_saves_the_gap_defaults', async () => {
  await show();
  answers({ width: { ...GAP, row: 0 } });
  fireEvent.click(within(group('Placed by')).getByRole('button', { name: 'Gap' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 1, { rule: 'gap', at: 0.10, pick: 'outermost', side: 'bottom', row: 0, direction: 'straight', flip: false }]);
  await waitFor(() => expect(lineRow(101)).toHaveTextContent('Gap · across · 50 %')); // CR36: a new gap is Across
});

it('id3_c8b_gap_height_25_percent_and_widest', async () => {
  await show();
  pick(102);
  answers({ gap: { ...GAP, at: 0.25 } });
  const height = screen.getByRole('spinbutton', { name: 'Gap height' });
  expect(height).toHaveValue(10);
  fireEvent.change(height, { target: { value: '25' } });
  fireEvent.blur(height);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 2, { ...GAP, at: 0.25 }]);
  await waitFor(() => expect(screen.getByRole('spinbutton', { name: 'Gap height' })).toHaveValue(25));
  answers({ gap: { ...GAP, at: 0.25, pick: 'widest' } });
  await chooseValue(screen.getByRole('combobox', { name: 'Which gap' }), 'widest');
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  expect(lastSpec()).toEqual([1, 2, { ...GAP, at: 0.25, pick: 'widest' }]);
});

it('id3_c8c_second_gap_is_nth_2', async () => {
  await show();
  pick(102);
  answers({ gap: { ...GAP, pick: { nth: 2 } } });
  await choose(screen.getByRole('combobox', { name: 'Which gap' }), '2nd gap');
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()[2]).toEqual({ ...GAP, pick: { nth: 2 } });
});

it('id3_c9a_named_spot_with_two_names_saves_both_and_defaults_to_aligned', async () => {
  await show();
  fireEvent.click(within(group('Placed by')).getByRole('button', { name: 'Named spot' }));
  const first = screen.getByRole('textbox', { name: 'End 1' });
  fireEvent.change(first, { target: { value: 'front left corner of the seat' } });
  fireEvent.blur(first);
  expect(dimensionGuideLineSet).not.toHaveBeenCalled();
  const wanted = { rule: 'spots', a: { spot: 'front left corner of the seat' }, b: { spot: 'front right corner of the seat' }, side: 'bottom', row: 0, direction: 'aligned', flip: false };
  answers({ width: wanted });
  const second = screen.getByRole('textbox', { name: 'End 2' });
  fireEvent.change(second, { target: { value: 'front right corner of the seat' } });
  fireEvent.blur(second);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 1, wanted]);
  await waitFor(() => expect(lineRow(101)).toHaveTextContent('Named spot · aligned'));
  expect(within(group('Direction')).getByRole('button', { name: 'Aligned' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(group('Direction')).getByRole('button', { name: 'Straight' })).toHaveAttribute('aria-pressed', 'false');
});

it('id3_c9b_a_floor_end_is_straight_and_aligned_is_disabled', async () => {
  await show();
  pick(103);
  const wanted = { ...SPOTS, b: 'floor', direction: 'straight' };
  answers({ seat: wanted });
  fireEvent.click(screen.getByRole('checkbox', { name: 'End 2 is the floor' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 3, wanted]);
  await waitFor(() => expect(lineRow(103)).toHaveTextContent('Named spot · straight'));
  expect(within(group('Direction')).getByRole('button', { name: 'Straight' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(group('Direction')).getByRole('button', { name: 'Aligned' })).toBeDisabled();
});

it('id3_c9c_invalid_value_is_shown_next_to_the_field_and_the_list_keeps_the_saved_line', async () => {
  await show();
  pick(102);
  vi.mocked(dimensionGuideLineSet).mockRejectedValueOnce({ code: 'invalid_value', message: 'at must be between 0 and 1' });
  const height = screen.getByRole('spinbutton', { name: 'Gap height' });
  fireEvent.change(height, { target: { value: '0' } });
  fireEvent.blur(height);
  const alert = await screen.findByRole('alert');
  expect(alert).toHaveTextContent('Invalid value: at must be between 0 and 1');
  expect(within(alert.parentElement!).getByRole('spinbutton', { name: 'Gap height' })).toBeInTheDocument();
  expect(lineRow(102)).toHaveTextContent('Gap · across · 50 %'); // CR36: a gap reads Across
});

it('id3_c10a_side_right_and_row_2_are_saved_as_right_and_row_1', async () => {
  await show();
  answers({ width: { ...EXTENT, side: 'right' } });
  fireEvent.click(within(group('Side')).getByRole('button', { name: 'Right' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()[2]).toEqual({ ...EXTENT, side: 'right' });
  await waitFor(() => expect(within(group('Side')).getByRole('button', { name: 'Right' })).toHaveAttribute('aria-pressed', 'true'));
  answers({ width: { ...EXTENT, side: 'right', row: 1 } });
  const row = screen.getByRole('spinbutton', { name: 'Row' });
  expect(row).toHaveValue(1);
  fireEvent.change(row, { target: { value: '2' } });
  fireEvent.blur(row);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  expect(lastSpec()).toEqual([1, 1, { ...EXTENT, side: 'right', row: 1 }]);
  await waitFor(() => expect(lineRow(101)).toHaveTextContent('Outer edges · right · row 2'));
});

it('id3_c10b_flip_on_an_aligned_line', async () => {
  await show();
  pick(103);
  answers({ seat: { ...SPOTS, flip: true } });
  fireEvent.click(screen.getByRole('button', { name: 'Flip' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 3, { ...SPOTS, flip: true }]);
  await waitFor(() => expect(screen.getByRole('button', { name: 'Flip' })).toHaveAttribute('aria-pressed', 'true'));
});

it('id3_c10c_direction_follows_the_segment_on_a_two_name_line', async () => {
  await show();
  pick(103);
  answers({ seat: { ...SPOTS, direction: 'straight' } });
  fireEvent.click(within(group('Direction')).getByRole('button', { name: 'Straight' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual([1, 3, { ...SPOTS, direction: 'straight' }]);
  await waitFor(() => expect(lineRow(103)).toHaveTextContent('Named spot · straight'));
  answers({ seat: SPOTS });
  fireEvent.click(within(group('Direction')).getByRole('button', { name: 'Aligned' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  expect(lastSpec()).toEqual([1, 3, SPOTS]);
});

it('id3_c11a_add_line_offers_only_dimensions_not_in_the_view_and_uses_guide_placement', async () => {
  await show();
  const add = screen.getByRole('combobox', { name: 'Add line' });
  expect(add).toHaveTextContent('＋ Add line');
  expect(await optionsOf(add)).toEqual(['Seat height', 'Sum of…']); // CR36 (LA5 (e)): Sum of… comes last
  vi.mocked(dimensionGuideLineAdd).mockResolvedValueOnce({ ...guide(), lines: [...guide().lines, line(104, 4, { ...EXTENT, side: 'right' })] });
  await chooseValue(add, '4');
  await waitFor(() => expect(dimensionGuideLineAdd).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineAdd).toHaveBeenCalledWith(1, 4);
  await waitFor(() => expect(lineRow(104)).toHaveAttribute('data-selected', 'true'));
});

it('id3_c11b_remove_line', async () => {
  await show();
  vi.mocked(dimensionGuideLineRemove).mockResolvedValue({ ...guide(), lines: [line(101, 1, EXTENT), line(103, 3, SPOTS)] });
  fireEvent.click(within(lineRow(102)).getByRole('button', { name: 'Remove line Leg gap' }));
  await waitFor(() => expect(dimensionGuideLineRemove).toHaveBeenCalledWith(102));
  expect(dimensionGuideLineRemove).toHaveBeenCalledTimes(1);
  await waitFor(() => expect(screen.queryByTestId('guide-line-102')).toBeNull());
});

it('id3_c11c_example_photo_shown_and_a_plain_placeholder_without_example_or_reference', async () => {
  await show();
  const front = screen.getByRole('figure', { name: 'Example for Front' });
  expect(within(front).getByRole('img', { name: 'Example photo for shot 1' })).toHaveAttribute('src', 'asset:///templates/ex1.jpg');
  fireEvent.click(within(screen.getByRole('group', { name: 'Views' })).getByRole('button', { name: 'Side · shot 2' }));
  const side = screen.getByRole('figure', { name: 'Example for Side' });
  expect(within(side).queryByRole('img')).toBeNull();
  expect(within(side).getByText('Side')).toBeInTheDocument();
  expect(illustrationReferenceRender).not.toHaveBeenCalled();
});

it('id3_c11d_without_an_example_the_kept_reference_is_shown_with_its_lines', async () => {
  vi.mocked(getTemplate).mockResolvedValue(template(null));
  await show(guide({}, { references: [{ view_id: 1, drawing_sha: 'ab12', kept_at: 1_796_000_000_000 }] }));
  const front = screen.getByRole('figure', { name: 'Example for Front' });
  // The command's render carries the kept lines and never a number (KG.2); the selected line is the highlighted one.
  expect(await within(front).findByRole('img', { name: 'Front reference drawing with its lines' })).toHaveAttribute('src', 'asset:///data/illustrations/render/ref-1-101.webp');
  expect(illustrationReferenceRender).toHaveBeenCalledWith(1, 101);
  expect(screen.queryByTestId('example-line-101')).toBeNull();
});
