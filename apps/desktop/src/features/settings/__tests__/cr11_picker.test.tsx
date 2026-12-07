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

// CR11·U2 — the picker (corrections master plan §5 RE3 amended v7; book 10G §12 rule 5): rows CR11·C9–C13. Mocks copy
// `cr10_set_bar.test.tsx`; the open set is CR10's "Sets" (id 41) with the conditions each row names.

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
const FIELDS: RuleField[] = [
  { key: 'product.title', label: 'Title', kind: 'text', choices: [], units: [], numeric: false, default_unit: null },
  { key: 'custom.extensions', label: 'Extensions', kind: 'integer', choices: [], units: [], numeric: true, default_unit: null },
  { key: 'custom.table_shape', label: 'Shape', kind: 'choice', choices: ['Round', 'Square', 'Oval'], units: [], numeric: false, default_unit: null },
  { key: 'custom.width', label: 'Width', kind: 'dimension', choices: [], units: [{ code: 'CENTIMETERS', short: 'cm' }, { code: 'MILLIMETERS', short: 'mm' }], numeric: true, default_unit: null },
  { key: 'custom.folding', label: 'Folding', kind: 'boolean', choices: [], units: [], numeric: false, default_unit: null },
  { key: 'custom.notes', label: 'Notes', kind: 'textarea', choices: [], units: [], numeric: false, default_unit: null },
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
const saves = () => vi.mocked(templateRuleConditionsSet).mock.calls;
const lastSave = () => saves().at(-1);
const typeIn = (box: HTMLElement, text: string) => {
  fireEvent.change(box, { target: { value: text } });
  fireEvent.keyDown(box, { key: 'Enter' });
};

it('cr11_c9a_the_property_picker_lists_every_field', async () => {
  await openSets();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  expect(await optionsOf(screen.getByRole('combobox', { name: 'Property of condition 2' })))
    .toEqual(['Title', 'Extensions', 'Shape', 'Width', 'Folding', 'Notes']);
});

it('cr11_c9b_the_condition_picker_per_kind', async () => {
  await openSets(sets([
    cond('custom.table_shape', 'any_of', ['Round']), cond('custom.notes', 'any_of', ['chipped']),
    cond('custom.folding', 'any_of', ['yes']), cond('custom.extensions', 'is', ['2']),
  ]));
  for (const k of [1, 2, 3]) {
    expect(await optionsOf(screen.getByRole('combobox', { name: `Condition ${k}` }))).toEqual(['is any of']);
  }
  // CR19 NC6 (declared change): number kinds also offer greater than / less than.
  expect(await optionsOf(screen.getByRole('combobox', { name: 'Condition 4' })))
    .toEqual(['is', 'greater than', 'less than', 'at least', 'at most', 'between', 'is any of']);
});

it('cr11_c10a_a_choice_accepts_a_typed_value_beside_its_ticks', async () => {
  await openSets(sets([cond('custom.table_shape', 'any_of', ['Round'])]));
  for (const option of ['Round', 'Square', 'Oval']) expect(within(row(1)).getByRole('checkbox', { name: option })).toBeInTheDocument();
  typeIn(within(row(1)).getByRole('textbox', { name: 'Value of condition 1' }), 'Hexagon');
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.table_shape', test: 'any_of', values: ['Round', 'Hexagon'], unit: null },
  ]));
  expect(await within(row(1)).findByRole('button', { name: 'Remove Hexagon' })).toBeInTheDocument();
  expect(within(row(1)).getByText('Hexagon')).toBeInTheDocument();
  expect(within(row(1)).queryByRole('checkbox', { name: /Hexagon/ })).not.toBeInTheDocument();
});

it('cr11_c10b_a_text_field_takes_typed_values', async () => {
  await openSets(sets([cond('custom.table_shape', 'any_of', ['Round'])]));
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), 'custom.notes');
  await waitFor(() => expect(saves()).toHaveLength(1));
  expect(lastSave()![1][1]).toEqual({ key: 'custom.notes', test: 'any_of', values: [], unit: null });
  typeIn(await within(row(2)).findByRole('textbox', { name: 'Value of condition 2' }), 'chipped');
  await waitFor(() => expect(saves()).toHaveLength(2));
  expect(lastSave()![1][1]).toEqual({ key: 'custom.notes', test: 'any_of', values: ['chipped'], unit: null });
});

it('cr11_c10c_a_value_no_longer_among_the_choices_is_a_chip', async () => {
  await openSets(sets([cond('custom.table_shape', 'any_of', ['Round', 'Hexagon'], { stale_values: ['Hexagon'] })]));
  expect(within(row(1)).getByRole('checkbox', { name: 'Round' })).toBeChecked();
  expect(within(row(1)).queryByRole('checkbox', { name: /Hexagon/ })).not.toBeInTheDocument();
  expect(within(row(1)).queryByText(/no longer an option/)).not.toBeInTheDocument();
  fireEvent.click(within(row(1)).getByRole('button', { name: 'Remove Hexagon' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.table_shape', test: 'any_of', values: ['Round'], unit: null },
  ]));
});

it('cr11_c11a_a_yes_no_field_is_two_ticks', async () => {
  await openSets(sets([cond('custom.table_shape', 'any_of', ['Round'])]));
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), 'custom.folding');
  await waitFor(() => expect(saves()).toHaveLength(1));
  expect(lastSave()![1][1]).toEqual({ key: 'custom.folding', test: 'any_of', values: [], unit: null });
  fireEvent.click(await within(row(2)).findByRole('checkbox', { name: 'Yes' }));
  await waitFor(() => expect(saves()).toHaveLength(2));
  expect(lastSave()![1][1]).toEqual({ key: 'custom.folding', test: 'any_of', values: ['yes'], unit: null });
  expect(within(row(2)).getByRole('checkbox', { name: 'No' })).toBeInTheDocument();
  expect(within(row(2)).queryByRole('textbox')).not.toBeInTheDocument();
});

it('cr11_c11b_a_stored_yes_condition_shows_as_a_tick', async () => {
  await openSets(sets([cond('custom.folding', 'yes', [])]));
  expect(screen.getByRole('combobox', { name: 'Condition 1' })).toHaveTextContent('is any of');
  expect(within(row(1)).getByRole('checkbox', { name: 'Yes' })).toBeChecked();
  fireEvent.click(within(row(1)).getByRole('checkbox', { name: 'No' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.folding', test: 'any_of', values: ['yes', 'no'], unit: null },
  ]));
});

it('cr11_c12a_a_comma_in_a_number_field_is_saved_with_a_dot', async () => {
  await openSets(sets([cond('custom.extensions', 'is', ['2'])]));
  const value = within(row(1)).getByRole('textbox', { name: 'Value of condition 1' });
  fireEvent.change(value, { target: { value: '1,5' } });
  fireEvent.blur(value);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'is', values: ['1.5'], unit: null },
  ]));
  expect(screen.queryByText('Not a number')).not.toBeInTheDocument();
});

it('cr11_c12b_typed_numbers_for_is_any_of', async () => {
  await openSets(sets([cond('custom.extensions', 'any_of', ['2'])]));
  const box = within(row(1)).getByRole('textbox', { name: 'Value of condition 1' });
  typeIn(box, 'abc');
  expect(within(row(1)).getByText('Not a number')).toBeInTheDocument();
  expect(templateRuleConditionsSet).not.toHaveBeenCalled();
  typeIn(box, '1,5');
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'any_of', values: ['2', '1.5'], unit: null },
  ]));
});

it('cr11_c12c_between_with_a_comma', async () => {
  await openSets(sets([cond('custom.width', 'between', [], { unit: 'CENTIMETERS', state: 'incomplete' })]));
  const from = within(row(1)).getByRole('textbox', { name: 'From' });
  fireEvent.change(from, { target: { value: '120,5' } });
  fireEvent.blur(from);
  const to = within(row(1)).getByRole('textbox', { name: 'To' });
  fireEvent.change(to, { target: { value: '140' } });
  fireEvent.blur(to);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.width', test: 'between', values: ['120.5', '140'], unit: 'CENTIMETERS' },
  ]));
});

it('cr11_c13a_fields_that_could_not_be_read_say_so', async () => {
  vi.mocked(templateRuleFields).mockRejectedValue(new Error('no shop'));
  await openSets();
  expect(await screen.findByText('Fields could not be read')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: '+ condition' })).toBeDisabled();
  expect(screen.getByRole('combobox', { name: 'Property of condition 1' })).toHaveTextContent('Quantity');
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});
