import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';
import type { Template } from '@/services/templates';

// CR34·U2 (LC8 (a); book 08D §19 rules 1–2): Settings → Dimensions offers decimal and list fields, and each
// dimension's field can be changed with its "Field" select. Rows CR34·C12(a)–(c).

vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionField: vi.fn(), dimensionGuideSetDimensionField: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({
  getTemplate: vi.fn(), listTemplates: vi.fn(), addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), pickExampleFiles: vi.fn(),
  removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(), setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));

import { dimensionGuideDimensionField, dimensionGuideFields, dimensionGuideGet } from '@/services/dimensionGuide';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue, optionsOf } from '@/test/select';
import { DimensionsSection } from '../DimensionsSection';

const TYPE = 'Chairs';
/** C7(a)'s four fields, in key order. */
const FIELDS = [
  { key: 'custom.width_dimension', label: 'Width (deprecated)', unit_names: '{}', core_type: 'dimension' },
  { key: 'measurements.depth', label: 'Depth', unit_names: 'null', core_type: 'decimal' },
  { key: 'measurements.extensions', label: 'Extensions', unit_names: 'null', core_type: 'decimal_list' },
  { key: 'measurements.width', label: 'Width', unit_names: 'null', core_type: 'decimal' },
];
const TEMPLATE: Template = { id: 8, item_type: TYPE, containers: [] };
const dim = (id: number, attribute_key: string, label: string | null = null) =>
  ({ id, attribute_key, label, hint: null, required: true, field_missing: false });
const guide = (partial: Partial<DimensionGuide> = {}): DimensionGuide => ({ item_type: TYPE, dimensions: [], views: [], lines: [], references: [], ...partial });

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([{ item_type: TYPE, container_count: 0 } as never]);
  vi.mocked(getTemplate).mockResolvedValue(TEMPLATE);
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function show(loaded: DimensionGuide) {
  vi.mocked(dimensionGuideGet).mockResolvedValue(loaded);
  render(<DimensionsSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: TYPE } });
  await screen.findByRole('region', { name: 'Dimensions list' });
}

it('cr34_c12a_add_dimension_offers_dimension_decimal_and_list_fields', async () => {
  await show(guide());
  expect(await optionsOf(screen.getByRole('combobox', { name: 'Add dimension' })))
    .toEqual(['Width (deprecated)', 'Depth', 'Extensions', 'Width']);
});

it('cr34_c12b_the_field_picker_changes_the_field_and_the_row_shows_it', async () => {
  await show(guide({ dimensions: [dim(1, 'custom.width_dimension', 'Width')] }));
  vi.mocked(dimensionGuideDimensionField).mockResolvedValue(guide({ dimensions: [dim(1, 'measurements.width', 'Width')] }));
  await chooseValue(screen.getByRole('combobox', { name: 'Field of Width' }), 'measurements.width');
  await waitFor(() => expect(dimensionGuideDimensionField).toHaveBeenCalledTimes(1));
  expect(dimensionGuideDimensionField).toHaveBeenCalledWith(1, 'measurements.width');
  await waitFor(() => expect(within(screen.getByTestId('guide-dimension-1')).getByText('· Width')).toBeInTheDocument());
});

it('cr34_c12c_the_field_picker_offers_its_own_field_and_the_free_ones', async () => {
  await show(guide({ dimensions: [dim(1, 'custom.width_dimension', 'Width'), dim(2, 'measurements.depth')] }));
  expect(await optionsOf(screen.getByRole('combobox', { name: 'Field of Width' })))
    .toEqual(['Width (deprecated)', 'Extensions', 'Width']);
});
