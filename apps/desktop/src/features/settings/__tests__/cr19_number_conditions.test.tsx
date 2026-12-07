import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import {
  templateRuleConditionsSet, templateRuleFields, templateRulesList, type ConditionInput, type Rule, type RuleCondition, type RuleField,
  type RuleShot,
} from '@/services/templateRules';
import { chooseValue, optionsOf } from '@/test/select';

// CR19·U4 — number conditions in the set editor (corrections master plan §5 NC6; book 10G §14): rows CR19·C12(b)–(d).
// Mocks and helpers copy `cr11_picker.test.tsx`; the open set is CR10's "Sets" (id 41) with the conditions each row names.

const drag = vi.hoisted(() => ({ cards: null as null | ((event: unknown) => void), sets: null as null | ((event: unknown) => void) }));
vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return {
    ...real,
    DndContext: (props: ComponentProps<typeof real.DndContext>) => {
      if (props.id === 'template-sets') drag.sets = props.onDragEnd as (event: unknown) => void;
      else drag.cards = props.onDragEnd as (event: unknown) => void;
      return createElement(real.DndContext, props);
    },
  };
});
vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const presets = (zoom = 0) => ({ split: false, shape: null as string | null, zoom, frame_position: { x: 50, y: 50 } });
const c = (id: number, name: string, final_no = id, shoot_no = id) => ({
  id, final_no, shoot_no, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const t = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const EIGHT = ['1', '2', '3', '4', '5', '6', '7', '8'];
const FIELDS: RuleField[] = [
  { key: 'custom.extension_quantity', label: 'Extension Quantity', kind: 'choice', choices: EIGHT, units: [], numeric: true, default_unit: null },
  { key: 'custom.extensions', label: 'Extensions', kind: 'integer', choices: [], units: [], numeric: true, default_unit: null },
  { key: 'custom.table_shape', label: 'Shape', kind: 'choice', choices: ['Round', 'Oval'], units: [], numeric: false, default_unit: null },
];
const plain = (): RuleShot[] => [
  { container: c(1, 'Front'), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
  { container: c(2, 'Side'), mark: 'template', final_index: 2, shoot_index: 2, own_example: false, own_name: null, own_description: null },
  { container: c(3, 'Detail'), mark: 'template', final_index: 3, shoot_index: 3, own_example: false, own_name: null, own_description: null },
];
const quantity: RuleCondition = {
  key: 'custom.quantity', label: 'Quantity', kind: 'choice', test: 'any_of', values: ['1', '2', '3', '4', '5'], unit: null,
  state: 'ready', stale_values: [],
};
/** CR10's "Sets" (id 41) with `conditions`. */
const sets = (conditions: RuleCondition[] = [quantity]): Rule => ({
  id: 41, position: 1, name: 'Sets', display_name: 'Sets', sentence: 'Armchairs where Quantity is 1–5', usable: true,
  own_final: false, own_shooting: false, conditions, shots: plain(),
});
const cond = (key: string, test: string, values: string[], extra: Partial<RuleCondition> = {}): RuleCondition => {
  const field = FIELDS.find(f => f.key === key)!;
  return { key, label: field.label, kind: field.kind, test, values, unit: null, state: 'ready', stale_values: [], ...extra };
};

/** The service's answer to a conditions write: the set with those conditions (stale = values not among the choices). */
function echo(rule: Rule) {
  return async (_id: number, inputs: ConditionInput[]): Promise<Rule[]> => [{
    ...rule,
    conditions: inputs.map(input => {
      const field = FIELDS.find(f => f.key === input.key)!;
      const ready = input.test === 'between' ? input.values.length === 2 : input.values.length > 0;
      return {
        key: input.key, label: field.label, kind: field.kind, test: input.test, values: input.values, unit: input.unit,
        state: ready ? 'ready' : 'incomplete', stale_values: field.choices.length ? input.values.filter(v => !field.choices.includes(v)) : [],
      };
    }),
  }];
}

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue(FIELDS);
  vi.mocked(templateRulesList).mockResolvedValue([sets()]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.sets = null; });

/** Opens "Armchairs" and, through the set bar, "Sets" stored with `rule`. */
async function openSets(rule: Rule = sets()) {
  vi.mocked(templateRulesList).mockResolvedValue([rule]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule));
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId('template-card-1');
  fireEvent.click(await screen.findByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Sets' }));
  await screen.findByRole('combobox', { name: 'Property of condition 1' });
}
const row = (k: number) => screen.getByTestId(`rule-condition-${k}`);


const shown = (k: number) => optionsOf(screen.getByRole('combobox', { name: `Condition ${k}` }));

it('cr19_c12b_the_offered_tests_follow_numeric', async () => {
  await openSets(sets([
    cond('custom.extension_quantity', 'any_of', ['3']), cond('custom.extensions', 'is', ['2']), cond('custom.table_shape', 'any_of', ['Round']),
  ]));
  expect(await shown(1)).toEqual(['is any of', 'is', 'greater than', 'less than', 'at least', 'at most', 'between']);
  expect(await shown(2)).toEqual(['is', 'greater than', 'less than', 'at least', 'at most', 'between', 'is any of']);
  expect(await shown(3)).toEqual(['is any of']);
});

it('cr19_c12c_saving_a_greater_than_with_a_comma', async () => {
  await openSets(sets([cond('custom.extension_quantity', 'any_of', [], { state: 'incomplete' })]));
  await chooseValue(screen.getByRole('combobox', { name: 'Condition 1' }), 'greater_than');
  const value = within(row(1)).getByRole('textbox', { name: 'Value of condition 1' });
  fireEvent.change(value, { target: { value: '2,5' } });
  fireEvent.blur(value);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extension_quantity', test: 'greater_than', values: ['2.5'], unit: null },
  ]));
});

it('cr19_c12d_a_stored_test_the_field_no_longer_offers', async () => {
  await openSets(sets([cond('custom.table_shape', 'greater_than', ['2'])]));
  const test = screen.getByRole('combobox', { name: 'Condition 1' });
  expect(test.textContent).toBe('greater than');
  expect(within(row(1)).getByRole('textbox', { name: 'Value of condition 1' })).toHaveValue('2');
});
