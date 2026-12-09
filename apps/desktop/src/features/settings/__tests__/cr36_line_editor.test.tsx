import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide, GuideSetView } from '@/services/dimensionGuide';
import type { Rule } from '@/services/templateRules';
import type { Template } from '@/services/templates';

/**
 * CR36·U4 (plan CR36_lines_across_and_sums C14–C17; master_plan_corrections §5 LA5, §6 v22; book 08D §21 rules 2–4):
 * the line form's Placement and "Height in the opening", its preview, "Sum of…" and sum lines, the total removed, in
 * the Original and in a set. The commands are mocked at `services/dimensionGuide.ts`.
 */
vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionField: vi.fn(), dimensionGuideSetDimensionField: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
  dimensionGuideLineSumAdd: vi.fn(),
  dimensionGuideSetGet: vi.fn(), dimensionGuideSetLeaveOut: vi.fn(), dimensionGuideSetRestore: vi.fn(), dimensionGuideSetDimensionAdd: vi.fn(),
  dimensionGuideSetViewAdd: vi.fn(), dimensionGuideSetViewUpdate: vi.fn(), dimensionGuideSetLineAdd: vi.fn(), dimensionGuideSetLineSet: vi.fn(),
  dimensionGuideSetLineSumAdd: vi.fn(), dimensionGuideShots: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));

import {
  dimensionGuideFields, dimensionGuideGet, dimensionGuideLineSet, dimensionGuideLineSumAdd, dimensionGuideSetGet,
  dimensionGuideSetLineSumAdd, dimensionGuideShots,
} from '@/services/dimensionGuide';
import { templateRulesList } from '@/services/templateRules';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue } from '@/test/select';
import { DimensionsSection } from '../DimensionsSection';

const TYPE = 'Tables';
const SLOT = 2 ** 50;
const FIELDS = [
  { key: 'measurements.width', label: 'Width', unit_names: '{}', core_type: 'decimal' },
  { key: 'measurements.height', label: 'Height', unit_names: '{}', core_type: 'decimal' },
  { key: 'measurements.depth', label: 'Depth', unit_names: '{}', core_type: 'decimal' },
  { key: 'measurements.extensions', label: 'Extensions', unit_names: '{}', core_type: 'decimal_list' },
];
const container = (id: number, shoot_no: number) => ({
  id, final_no: shoot_no, shoot_no, example_file: null, example_path: null,
  presets: { split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null as string | null, description: null as string | null,
});
const template = (): Template => ({ id: 8, item_type: TYPE, containers: [container(11, 1)] });
const dim = (id: number, attribute_key: string) => ({ id, attribute_key, label: null, hint: null, required: true, field_missing: false });
const FRONT = { id: 1, name: 'Front', container_id: 11, detail_of: null };
type Spec = Record<string, unknown>;
const WIDTH: Spec = { rule: 'extent', side: 'bottom', row: 0, direction: 'straight', flip: false };
const HEIGHT: Spec = { rule: 'gap', at: 0.1, pick: 'outermost', side: 'bottom', row: 0, direction: 'straight', flip: false };
const DEPTH: Spec = { rule: 'spots', a: { spot: 'top left corner' }, b: 'floor', side: 'left', row: 0, direction: 'straight', flip: false };
const PARTS: Spec = { rule: 'parts', part: 'extension', total: false, side: 'top', row: 0, direction: 'straight', flip: false };
const SUM: Spec = { rule: 'extent', side: 'bottom', row: 1, sum_of: [1, 4] };
const line = (id: number, dimension_id: number, spec: Spec) => ({ id, view_id: 1, dimension_id, spec: JSON.stringify(spec) });
/** Front with Width (extent), Height (a gap with no placement), Depth (spots) and Extensions (parts); `specs` replaces some. */
const guide = (specs: Record<number, Spec> = {}, extra: DimensionGuide['lines'] = []): DimensionGuide => ({
  item_type: TYPE,
  dimensions: [dim(1, 'measurements.width'), dim(2, 'measurements.height'), dim(3, 'measurements.depth'), dim(4, 'measurements.extensions')],
  views: [FRONT], references: [],
  lines: [line(101, 1, specs[1] ?? WIDTH), line(102, 2, specs[2] ?? HEIGHT), line(103, 3, specs[3] ?? DEPTH), line(104, 4, specs[4] ?? PARTS), ...extra],
});
const set: (g: DimensionGuide) => GuideSetView = g => ({ set_id: 40, set_name: 'Wide', guide: g, left_out: { ...g, dimensions: [], views: [], lines: [], references: [] }, marks: [] });

let current: DimensionGuide;
beforeEach(() => {
  current = guide();
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(template());
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(templateRulesList).mockResolvedValue([]);
  // Each save answers the guide with the line as sent.
  vi.mocked(dimensionGuideLineSet).mockImplementation(async (_view, dimension, spec) => {
    current = { ...current, lines: current.lines.map(l => (l.dimension_id === dimension ? { ...l, spec: JSON.stringify(spec) } : l)) };
    return current;
  });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** The section open on Tables (Front shown). */
async function show(loaded: DimensionGuide = guide()) {
  current = loaded;
  vi.mocked(dimensionGuideGet).mockResolvedValue(loaded);
  render(<DimensionsSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: TYPE } });
  await screen.findByRole('region', { name: 'Lines on Front' });
}
/** Picks a line in the list and answers its form. */
async function open(lineId: number, formName: string) {
  fireEvent.click(within(screen.getByTestId(`guide-line-${lineId}`)).getByRole('button', { name: /·/ }));
  return screen.findByRole('form', { name: formName });
}
const lastSpec = () => vi.mocked(dimensionGuideLineSet).mock.calls.at(-1)?.[2] as Spec;

// ---- C14: Placement ------------------------------------------------------------------------------

it('cr36_c14a_a_gap_reads_across', async () => {
  await show();
  const form = await open(102, 'Line Height');
  const placement = within(form).getByRole('group', { name: 'Placement' });
  expect(within(placement).getByRole('button', { name: 'Outside' })).toHaveAttribute('aria-pressed', 'false');
  expect(within(placement).getByRole('button', { name: 'Across' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(form).getByRole('slider', { name: 'Height in the opening' })).toHaveAttribute('aria-valuenow', '50');
  expect(within(form).queryByRole('group', { name: 'Side' })).toBeNull();
  expect(within(form).queryByLabelText('Row')).toBeNull();
});

it('cr36_c14b_switching_to_outside', async () => {
  await show();
  const form = await open(102, 'Line Height');
  fireEvent.click(within(within(form).getByRole('group', { name: 'Placement' })).getByRole('button', { name: 'Outside' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls[0]).toEqual([1, 2,
    { rule: 'gap', at: 0.1, pick: 'outermost', side: 'bottom', row: 0, direction: 'straight', flip: false, placement: 'outside' }]);
  const after = await screen.findByRole('form', { name: 'Line Height' });
  await waitFor(() => expect(within(after).getByRole('group', { name: 'Side' })).toBeInTheDocument());
});

it('cr36_c14c_where_the_switch_is_offered', async () => {
  await show();
  expect(within(await open(101, 'Line Width')).queryByRole('group', { name: 'Placement' })).toBeNull();
  const depth = await open(103, 'Line Depth');
  expect(within(within(depth).getByRole('group', { name: 'Placement' })).getByRole('button', { name: 'Outside' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(await open(104, 'Line Extensions')).queryByRole('group', { name: 'Placement' })).toBeNull();
});

// ---- C15: the height handle and the preview ------------------------------------------------------

it('cr36_c15a_the_height_handle', async () => {
  await show();
  const form = await open(102, 'Line Height');
  const slider = within(form).getByRole('slider', { name: 'Height in the opening' });
  slider.focus();
  // The first save's answer: the guide now holds the height 0.05.
  vi.mocked(dimensionGuideLineSet).mockImplementationOnce(async () => {
    current = guide({ 2: { ...HEIGHT, across_height: 0.05 } });
    return current;
  });
  fireEvent.keyDown(slider, { key: 'ArrowUp' });
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual({ ...HEIGHT, across_height: 0.55 });
  expect(lastSpec()).not.toHaveProperty('placement');
  const lowest = await waitFor(() => {
    const found = within(screen.getByRole('form', { name: 'Line Height' })).getByRole('slider', { name: 'Height in the opening' });
    expect(found).toHaveAttribute('aria-valuenow', '5');
    return found;
  });
  fireEvent.keyDown(lowest, { key: 'ArrowDown' });
  expect(within(screen.getByRole('form', { name: 'Line Height' })).getByRole('slider', { name: 'Height in the opening' })).toHaveAttribute('aria-valuenow', '5');
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1);
});

it('cr36_c15b_the_preview', async () => {
  await show();
  await open(102, 'Line Height');
  const height = () => screen.getByTestId('example-line-102');
  expect(within(height()).getAllByTestId('guide-across-line')).toHaveLength(1);
  expect(within(height()).queryAllByTestId('guide-extension')).toHaveLength(0);
  cleanup();
  await show(guide({ 2: { ...HEIGHT, placement: 'outside' } }));
  await open(102, 'Line Height');
  expect(within(height()).queryAllByTestId('guide-across-line')).toHaveLength(0);
  expect(within(height()).getAllByTestId('guide-extension')).toHaveLength(2);
});

// ---- C16: sum lines --------------------------------------------------------------------------------

it('cr36_c16a_sum_of', async () => {
  await show();
  vi.mocked(dimensionGuideLineSumAdd).mockResolvedValue(guide({}, [line(105, SLOT, SUM)]));
  await chooseValue(screen.getByRole('combobox', { name: 'Add line' }), 'sum');
  const panel = await screen.findByRole('group', { name: 'Sum of' });
  const add = screen.getByRole('button', { name: 'Add sum line' });
  fireEvent.click(within(panel).getByRole('checkbox', { name: 'Width' }));
  expect(add).toBeDisabled();
  fireEvent.click(within(panel).getByRole('checkbox', { name: 'Extensions' }));
  expect(add).toBeEnabled();
  fireEvent.click(add);
  await waitFor(() => expect(dimensionGuideLineSumAdd).toHaveBeenCalledTimes(1));
  expect(dimensionGuideLineSumAdd).toHaveBeenCalledWith(1, [1, 4]);
});

it('cr36_c16b_a_sum_line_in_the_list_and_its_form', async () => {
  await show(guide({}, [line(105, SLOT, SUM)]));
  expect(within(screen.getByTestId('guide-line-105')).getByRole('button', { name: /·/ }).textContent).toMatch(/^Width \+ Extensions/);
  const form = await open(105, 'Line Width + Extensions');
  const members = within(form).getByRole('group', { name: 'Sum of' });
  expect(within(members).getByRole('checkbox', { name: 'Width' })).toBeChecked();
  expect(within(members).getByRole('checkbox', { name: 'Extensions' })).toBeChecked();
  expect(within(members).getByRole('checkbox', { name: 'Height' })).not.toBeChecked();
  expect(within(members).getByRole('checkbox', { name: 'Depth' })).not.toBeChecked();
  fireEvent.click(within(members).getByRole('checkbox', { name: 'Extensions' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls[0][1]).toBe(SLOT);
  expect(lastSpec().sum_of).toEqual([1]);
  await waitFor(() => expect(within(within(screen.getByRole('form', { name: 'Line Width' })).getByRole('group', { name: 'Sum of' }))
    .getByRole('checkbox', { name: 'Width' })).toBeDisabled());
});

it('cr36_c16c_a_sums_rules', async () => {
  await show(guide({}, [line(105, SLOT, SUM)]));
  const form = await open(105, 'Line Width + Extensions');
  const rules = within(within(form).getByRole('group', { name: 'Placed by' })).getAllByRole('button');
  expect(rules.map(button => button.textContent)).toEqual(['Outer edges', 'Gap', 'Named spot']);
});

// ---- C17: the total, a rule change, a set ------------------------------------------------------------

it('cr36_c17a_the_total_is_gone', async () => {
  await show();
  const form = await open(104, 'Line Extensions');
  expect(within(form).queryByRole('checkbox', { name: 'Show the total' })).toBeNull();
  const name = within(form).getByLabelText('Part name');
  fireEvent.change(name, { target: { value: 'leaf' } });
  fireEvent.blur(name);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec()).toEqual({ ...PARTS, part: 'leaf', total: false });
});

it('cr36_c17b_a_rule_change_drops_the_placement', async () => {
  await show(guide({ 3: { ...DEPTH, placement: 'across' } }));
  const form = await open(103, 'Line Depth');
  fireEvent.click(within(within(form).getByRole('group', { name: 'Placed by' })).getByRole('button', { name: 'Outer edges' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  expect(lastSpec().rule).toBe('extent');
  expect(lastSpec()).not.toHaveProperty('placement');
  expect(lastSpec()).not.toHaveProperty('across_height');
});

it('cr36_c17c_in_a_set', async () => {
  const wide = { id: 40, position: 40, name: 'Wide', display_name: 'Wide', sentence: 'Tables where Width is greater than 180 cm', usable: true,
    conditions: [], shots: [], own_final: false, own_shooting: false } as unknown as Rule;
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: TYPE, container_count: 1 } as never]);
  vi.mocked(templateRulesList).mockResolvedValue([wide]);
  vi.mocked(dimensionGuideShots).mockResolvedValue([{ set_id: null, name: 'Original', shots: [{ container_id: 11, shoot_no: 1, name: null, example_path: null }] }]);
  vi.mocked(dimensionGuideSetGet).mockResolvedValue(set(guide()));
  vi.mocked(dimensionGuideSetLineSumAdd).mockResolvedValue(set(guide({}, [line(105, SLOT, { ...SUM, sum_of: [1, 3] })])));
  await show();
  fireEvent.click(await within(await screen.findByRole('region', { name: 'Guide sets' })).findByRole('button', { name: /Choose set/ }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Wide' }));
  await screen.findByTestId('guide-set-note');
  await chooseValue(screen.getByRole('combobox', { name: 'Add line' }), 'sum');
  const panel = await screen.findByRole('group', { name: 'Sum of' });
  fireEvent.click(within(panel).getByRole('checkbox', { name: 'Width' }));
  fireEvent.click(within(panel).getByRole('checkbox', { name: 'Depth' }));
  fireEvent.click(screen.getByRole('button', { name: 'Add sum line' }));
  await waitFor(() => expect(dimensionGuideSetLineSumAdd).toHaveBeenCalledTimes(1));
  expect(dimensionGuideSetLineSumAdd).toHaveBeenCalledWith(40, 1, [1, 3]);
  expect(dimensionGuideLineSumAdd).not.toHaveBeenCalled();
});
