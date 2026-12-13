/**
 * MT2·C11 — the Count field in Settings › Dimensions › Measurements (`plans/MT2_mac_measuring.md` U3; book 10I MC-MT9,
 * 08D §5.1). `MeasurementsPage` with the guide's commands mocked at `services/dimensionGuide.ts` and the type's form
 * fields at `services/templateRules.ts`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DimensionGuide, GuideSetView } from '@/services/dimensionGuide';
import type { Rule, RuleField } from '@/services/templateRules';

vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideSetGet: vi.fn(),
  dimensionGuideCountFieldSet: vi.fn(), dimensionGuideSetCountFieldSet: vi.fn(),
  dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(), dimensionGuideDimensionField: vi.fn(), dimensionGuideDimensionUsage: vi.fn(),
  dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(), dimensionGuideSetDimensionAdd: vi.fn(), dimensionGuideSetDimensionField: vi.fn(),
  dimensionGuideSetLeaveOut: vi.fn(), dimensionGuideSetRestore: vi.fn(), dimensionGuideShots: vi.fn(async () => []),
}));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(async () => []) }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn(), getTemplateView: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import {
  dimensionGuideCountFieldSet, dimensionGuideFields, dimensionGuideGet, dimensionGuideSetCountFieldSet, dimensionGuideSetGet,
} from '@/services/dimensionGuide';
import { templateRuleFields, templateRulesList } from '@/services/templateRules';
import { listTemplates } from '@/services/templates';
import { chooseValue, optionsOf } from '@/test/select';
import { MeasurementsPage } from '../dimensions/MeasurementsPage';

const TYPE = 'Tables';
const SET = 7;
type Dimension = DimensionGuide['dimensions'][number];
const dim = (id: number, attribute_key: string, extra: Partial<Dimension> = {}): Dimension =>
  ({ id, attribute_key, label: null, hint: null, required: false, field_missing: false, count_key: null, ...extra });
const WIDTH = dim(1, 'width');
const LEAVES = dim(3, 'leaf_lengths');
const guide = (dimensions: Dimension[]): DimensionGuide => ({ item_type: TYPE, dimensions, views: [], lines: [], references: [] });
const FIELDS = [
  { key: 'width', label: 'Width', unit_names: 'null', core_type: 'decimal' },
  { key: 'leaf_lengths', label: 'Leaf lengths', unit_names: 'null', core_type: 'decimal_list' },
];
const field = (key: string, label: string, kind: string) => ({ key, label, kind, choices: [], units: [], numeric: kind === 'integer', default_unit: null }) as RuleField;
const FORM = [field('shape', 'Shape', 'choice'), field('extensions', 'Extension count', 'integer'), field('legs', 'Legs', 'integer'), field('top', 'Top', 'decimal')];
const RULE = { id: SET, position: 1, name: '2 ext', display_name: '2 ext', sentence: '', usable: true, conditions: [], shots: [], own_final: false, own_shooting: false } as unknown as Rule;
type Mark = 'original' | 'changed' | 'added' | 'left_out';
const setView = (dimensions: Dimension[], marks: Record<number, Mark>): GuideSetView => ({
  set_id: SET, set_name: '2 ext', guide: guide(dimensions), left_out: guide([]),
  marks: dimensions.map(d => ({ entity: 'dimension', id: d.id, mark: marks[d.id] ?? 'original' })),
});

beforeEach(() => {
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(templateRuleFields).mockResolvedValue(FORM);
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: TYPE, container_count: 2 }]);
  vi.mocked(templateRulesList).mockResolvedValue([RULE]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const row = (title: string) => screen.getByRole('button', { name: new RegExp(`^${title}`) });
const countSelect = () => screen.getByRole('combobox', { name: 'Count field' });

async function open(setId: number | null, leaves: Dimension = LEAVES) {
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide([WIDTH, leaves]));
  render(<MeasurementsPage itemType={TYPE} setId={setId} />);
  await screen.findByText('Measurements · 2');
}

describe('MT2·C11 the Count field', () => {
  it('mt2_c11a_a_list_measurement_counts_by_a_whole_number_field_of_the_type', async () => {
    await open(null);
    fireEvent.click(row('Leaf lengths'));
    await waitFor(() => expect(countSelect()).toHaveTextContent('None'));
    expect(await optionsOf(countSelect())).toEqual(['None', 'Extension count', 'Legs']);
    fireEvent.click(row('Width'));
    await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Count field' })).toBeNull());
    expect(screen.getByRole('combobox', { name: 'Field' })).toBeInTheDocument();
  });

  it('mt2_c11b_choosing_a_count_field_saves_it_at_once', async () => {
    vi.mocked(dimensionGuideCountFieldSet).mockImplementation(async (id, key) => guide([WIDTH, { ...LEAVES, id, count_key: key }]));
    await open(null);
    fireEvent.click(row('Leaf lengths'));
    await chooseValue(countSelect(), 'extensions');
    expect(dimensionGuideCountFieldSet).toHaveBeenCalledWith(3, 'extensions');
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('Saved'));
    expect(countSelect()).toHaveTextContent('Extension count');
  });

  it('mt2_c11c_in_a_set_none_is_the_sets_change_and_is_marked', async () => {
    const counted = { ...LEAVES, count_key: 'extensions' };
    vi.mocked(dimensionGuideSetGet).mockResolvedValue(setView([WIDTH, counted], {}));
    vi.mocked(dimensionGuideSetCountFieldSet).mockImplementation(async (_set, id, key) => setView([WIDTH, { ...counted, id, count_key: key }], { [id]: 'changed' }));
    await open(SET, counted);
    await waitFor(() => expect(dimensionGuideSetGet).toHaveBeenCalledWith(TYPE, SET));
    fireEvent.click(row('Leaf lengths'));
    await waitFor(() => expect(countSelect()).toHaveTextContent('Extension count'));
    expect(screen.queryByText('Changed in this set')).toBeNull();
    await chooseValue(countSelect(), '');
    expect(dimensionGuideSetCountFieldSet).toHaveBeenCalledWith(SET, 3, null);
    await waitFor(() => expect(countSelect()).toHaveTextContent('None'));
    expect(countSelect().parentElement).toHaveTextContent('Changed in this set');
    expect(dimensionGuideCountFieldSet).not.toHaveBeenCalled();
  });

  it('mt2_c11d_a_count_field_no_longer_in_the_form_is_shown_missing', async () => {
    await open(null, { ...LEAVES, count_key: 'gone' });
    fireEvent.click(row('Leaf lengths'));
    await waitFor(() => expect(countSelect()).toHaveTextContent('gone (not in the form)'));
  });
});
