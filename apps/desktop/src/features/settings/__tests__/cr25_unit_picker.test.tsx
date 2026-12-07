import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import {
  templateRuleConditionsSet, templateRuleConditionUnitSet, templateRuleFields, templateRulesList, type ConditionInput, type Rule,
  type RuleCondition, type RuleField, type RuleShot,
} from '@/services/templateRules';
import { choose, chooseValue, optionsOf } from '@/test/select';

// CR25·U3 — the unit picker of a set condition and a new condition's unit (`plans/CR25_split_frame_and_rule_units.md`
// rows CR25·C13(a)–(d); `master_plan_corrections.md` §5 CU1–CU3; book 10G §16 decision 1). The set editor as
// `cr11_picker.test.tsx` renders it: "Sideboards", its set "Sets" (id 41) open through the set bar.

vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleConditionUnitSet: vi.fn(), templateRuleShotSet: vi.fn(),
  templateRuleShotAdd: vi.fn(), templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const WIDTH = 'custom.width_dimension';
const HEIGHT = 'custom.height_dimension';
const presets = () => ({ split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } });
const c = (id: number, name: string) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const t = (): Template => ({ id: 8, item_type: 'Sideboards', containers: [c(1, 'Front')] });
const FIELDS: RuleField[] = [
  { key: WIDTH, label: 'Width Dimension', kind: 'dimension', choices: [], numeric: true, default_unit: 'CENTIMETERS',
    units: [{ code: 'MILLIMETERS', short: 'mm' }, { code: 'CENTIMETERS', short: 'cm' }, { code: 'INCHES', short: 'in' }] },
  { key: HEIGHT, label: 'Height Dimension', kind: 'dimension', choices: [], numeric: true, default_unit: null,
    units: [{ code: 'MILLIMETERS', short: 'mm' }, { code: 'CENTIMETERS', short: 'cm' }] },
];
const shots = (): RuleShot[] => [
  { container: c(1, 'Front'), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
];
const widthOver1800: RuleCondition = {
  key: WIDTH, label: 'Width Dimension', kind: 'dimension', test: 'greater_than', values: ['1800'], unit: 'MILLIMETERS',
  state: 'ready', stale_values: [],
};
const sets = (conditions: RuleCondition[] = [widthOver1800]): Rule => ({
  id: 41, position: 1, name: 'Sets', display_name: 'Sets', sentence: 'Sideboards where Width Dimension is greater than 1800 mm',
  usable: true, own_final: false, own_shooting: false, conditions, shots: shots(),
});
/** The service's answer to a write: the set with those conditions. */
function echo(rule: Rule) {
  return async (_id: number, inputs: ConditionInput[]): Promise<Rule[]> => [{
    ...rule,
    conditions: inputs.map(input => ({
      key: input.key, label: FIELDS.find(f => f.key === input.key)!.label, kind: 'dimension', test: input.test, values: input.values,
      unit: input.unit, state: input.values.length > 0 ? 'ready' : 'incomplete', stale_values: [],
    })),
  }];
}

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue(FIELDS);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

async function openSets(rule: Rule = sets()) {
  vi.mocked(templateRulesList).mockResolvedValue([rule]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule));
  vi.mocked(templateRuleConditionUnitSet).mockImplementation(async () => [rule]);
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Sideboards' } });
  await screen.findByTestId('template-card-1');
  fireEvent.click(await screen.findByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Sets' }));
  await screen.findByRole('combobox', { name: 'Property of condition 1' });
}
const lastSave = () => vi.mocked(templateRuleConditionsSet).mock.calls.at(-1);

it('cr25_c13a_a_measured_condition_shows_its_unit_as_a_picker', async () => {
  await openSets();
  const picker = screen.getByRole('combobox', { name: 'Unit of condition 1' });
  expect(picker).toHaveTextContent('mm');
  expect(await optionsOf(picker)).toEqual(['mm', 'cm', 'in']);
});

it('cr25_c13b_choosing_a_unit_sends_the_numbers_with_the_unit_they_were_typed_in', async () => {
  await openSets();
  await choose(screen.getByRole('combobox', { name: 'Unit of condition 1' }), 'cm');
  await waitFor(() => expect(templateRuleConditionUnitSet).toHaveBeenCalledTimes(1));
  expect(templateRuleConditionUnitSet).toHaveBeenCalledWith(
    41, 0, { key: WIDTH, test: 'greater_than', values: ['1800'], unit: 'CENTIMETERS' }, 'MILLIMETERS',
  );
  expect(templateRuleConditionsSet).not.toHaveBeenCalled();
});

it('cr25_c13c_a_new_condition_starts_in_the_fields_default_unit', async () => {
  await openSets();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), WIDTH);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledTimes(1));
  expect(lastSave()![1][1]).toEqual({ key: WIDTH, test: 'is', values: [], unit: 'CENTIMETERS' });
});

it('cr25_c13d_without_a_default_unit_a_new_condition_starts_in_the_first_unit', async () => {
  await openSets();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), HEIGHT);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledTimes(1));
  expect(lastSave()![1][1].unit).toBe('MILLIMETERS');
});
