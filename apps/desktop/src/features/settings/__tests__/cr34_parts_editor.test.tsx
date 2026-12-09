import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';
import type { Template } from '@/services/templates';

/**
 * CR34·C19 (master_plan_corrections §5 LC8 (b), §6 v20; book 08D §19 rule 4): a list dimension's line is placed by
 * "Repeated parts" only, with "Part name", "Side" and "Show the total"; the preview draws three segments and the total.
 */
vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionField: vi.fn(), dimensionGuideSetDimensionField: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));

import { dimensionGuideFields, dimensionGuideGet, dimensionGuideLineSet } from '@/services/dimensionGuide';
import { getTemplate, listTemplates } from '@/services/templates';
import { DimensionsSection } from '../DimensionsSection';

const TYPE = 'Tables';
const FIELDS = [
  { key: 'measurements.width', label: 'Width', unit_names: '{}', core_type: 'decimal' },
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
const PARTS: Spec = { rule: 'parts', part: 'extension', total: false, side: 'top', row: 0, direction: 'straight', flip: false };
const line = (id: number, dimension_id: number, spec: Spec) => ({ id, view_id: 1, dimension_id, spec: JSON.stringify(spec) });
const guide = (parts: Spec = PARTS): DimensionGuide => ({
  item_type: TYPE, dimensions: [dim(1, 'measurements.width'), dim(2, 'measurements.extensions')], views: [FRONT], references: [],
  lines: [line(101, 1, WIDTH), line(102, 2, parts)],
});

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(template());
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  // Each save answers the guide with the line as sent.
  vi.mocked(dimensionGuideLineSet).mockImplementation(async (_view, _dimension, spec) => guide(spec as Spec));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** The section open on Tables with Extensions' line picked. */
async function editing(loaded: DimensionGuide = guide()) {
  vi.mocked(dimensionGuideGet).mockResolvedValue(loaded);
  render(<DimensionsSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: TYPE } });
  await screen.findByRole('region', { name: 'Lines on Front' });
  fireEvent.click(within(screen.getByTestId('guide-line-102')).getByRole('button', { name: /·/ }));
  return screen.findByRole('form', { name: 'Line Extensions' });
}

it('cr34_c19a_a_list_dimension_offers_repeated_parts_only', async () => {
  const form = await editing();
  const rules = within(within(form).getByRole('group', { name: 'Placed by' })).getAllByRole('button');
  expect(rules.map(button => button.textContent)).toEqual(['Repeated parts']);
  expect(rules[0]).toHaveAttribute('aria-pressed', 'true');
  expect(within(form).getByLabelText('Part name')).toHaveValue('extension');
  expect(within(form).getByRole('group', { name: 'Side' })).toBeInTheDocument();
  expect(within(form).getByRole('checkbox', { name: 'Show the total' })).not.toBeChecked();
  expect(within(form).queryByRole('group', { name: 'Direction' })).toBeNull();
  expect(within(form).queryByRole('button', { name: 'Flip' })).toBeNull();
});

it('cr34_c19b_saving_the_parts_line', async () => {
  const form = await editing();
  const name = within(form).getByLabelText('Part name');
  fireEvent.change(name, { target: { value: 'drawer' } });
  fireEvent.blur(name);
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  fireEvent.click(within(await screen.findByRole('form', { name: 'Line Extensions' })).getByRole('checkbox', { name: 'Show the total' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(2));
  const side = within(await screen.findByRole('form', { name: 'Line Extensions' })).getByRole('group', { name: 'Side' });
  fireEvent.click(within(side).getByRole('button', { name: 'Bottom' }));
  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(3));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls.at(-1)).toEqual([1, 2,
    { rule: 'parts', part: 'drawer', total: true, side: 'bottom', row: 0, direction: 'straight', flip: false }]);
  await waitFor(() => expect(within(screen.getByTestId('guide-line-102')).getByRole('button', { name: /·/ }))
    .toHaveTextContent('Repeated parts · drawer · bottom · row 1 · total'));
});

it('cr34_c19c_the_preview_draws_segments_and_the_total', async () => {
  await editing(guide({ ...PARTS, total: true }));
  expect(screen.getAllByTestId('guide-part-segment')).toHaveLength(3);
  expect(screen.getAllByTestId('guide-part-total')).toHaveLength(1);
  cleanup();
  await editing(guide());
  expect(screen.getAllByTestId('guide-part-segment')).toHaveLength(3);
  expect(screen.queryByTestId('guide-part-total')).toBeNull();
});
