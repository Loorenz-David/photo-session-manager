import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import {
  templateRuleAdd, templateRuleConditionsSet, templateRuleDelete, templateRuleFields, templateRuleNameSet, templateRulesList,
  templateRulesReorder, type ConditionInput, type Rule, type RuleCondition, type RuleField,
} from '@/services/templateRules';
import { chooseValue, optionsOf } from '@/test/select';

// CR9·U1 — the Rules list and the conditions (corrections master plan §5 RE3; book 10G §11 rule 6):
// rows CR9·C2–C7.

/** The drag ends of the editor's two sorts (the cards' and the rules'), captured from the real DndContexts. */
const drag = vi.hoisted(() => ({ cards: null as null | ((event: unknown) => void), rules: null as null | ((event: unknown) => void) }));
vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return {
    ...real,
    DndContext: (props: ComponentProps<typeof real.DndContext>) => {
      if (props.id === 'template-rules') drag.rules = props.onDragEnd as (event: unknown) => void;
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
const t = (): Template => ({ id: 8, item_type: 'Table', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const FIELDS: RuleField[] = [
  { key: 'custom.extensions', label: 'Extensions', kind: 'integer', choices: [], units: [] },
  { key: 'custom.table_shape', label: 'Shape', kind: 'choice', choices: ['Round', 'Square', 'Oval'], units: [] },
  { key: 'custom.width', label: 'Width', kind: 'dimension', choices: [], units: [{ code: 'CENTIMETERS', short: 'cm' }, { code: 'MILLIMETERS', short: 'mm' }] },
  { key: 'custom.folding', label: 'Folding', kind: 'boolean', choices: [], units: [] },
];
const ext2: RuleCondition = {
  key: 'custom.extensions', label: 'Extensions', kind: 'integer', test: 'is', values: ['2'], unit: null, state: 'ready', stale_values: [],
};
const shape = (values: string[], stale: string[] = []): RuleCondition => ({
  key: 'custom.table_shape', label: 'Shape', kind: 'choice', test: 'any_of', values, unit: null,
  state: values.length ? 'ready' : 'incomplete', stale_values: stale,
});
const rule2: Rule = {
  id: 41, position: 1, name: null, display_name: 'Extensions is 2', sentence: 'Table where Extensions is 2', usable: true, own_final: false, own_shooting: false,
  conditions: [ext2],
  shots: [
    { container: c(1, 'Front', 1, 1), mark: 'template', final_index: 1, shoot_index: 1 },
    { container: { ...c(1099511627777, 'Top view', 2, 4), example_file: null, example_path: null }, mark: 'added', final_index: 2, shoot_index: 4 },
    { container: { ...c(2, 'Side', 3, 2), presets: presets(10) }, mark: 'changed', final_index: 3, shoot_index: 2 },
    { container: c(3, 'Detail', 4, 3), mark: 'template', final_index: 4, shoot_index: 3 },
  ],
};
const newRule: Rule = { ...rule2, id: 42, display_name: 'New rule', sentence: 'Table: add a condition', usable: false, conditions: [] };
const ruleRound: Rule = { ...rule2, id: 43, position: 2, display_name: 'Shape is Round', sentence: 'Table where Shape is Round', conditions: [shape(['Round'])] };

/** The service's answer to a conditions write, as far as these rows need it: the rule with those conditions. */
function echo(rule: Rule) {
  return async (_id: number, inputs: ConditionInput[]): Promise<Rule[]> => [{
    ...rule,
    conditions: inputs.map(input => {
      const field = FIELDS.find(f => f.key === input.key)!;
      const ready = input.test === 'yes' || input.test === 'no' || (input.test === 'between' ? input.values.length === 2 : input.values.length > 0);
      return { key: input.key, label: field.label, kind: field.kind, test: input.test, values: input.values, unit: input.unit, state: ready ? 'ready' : 'incomplete', stale_values: [] };
    }),
  }];
}

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue(FIELDS);
  vi.mocked(templateRulesList).mockResolvedValue([rule2]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.rules = null; });

async function open() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Table' } });
  await screen.findByTestId('template-card-1');
  await screen.findByRole('heading', { name: 'Rules' });
}
/** Opens "Table" and selects the rule whose sentence is `sentence`. */
async function select(sentence = 'Table where Extensions is 2') {
  await open();
  fireEvent.click(await screen.findByRole('button', { name: sentence }));
  await screen.findByRole('combobox', { name: 'Property of condition 1' });
}
const row = (k: number) => screen.getByTestId(`rule-condition-${k}`);
const lastSave = () => vi.mocked(templateRuleConditionsSet).mock.calls.at(-1);

it('cr9_c2a_plus_rule_adds_and_selects_a_rule_with_an_empty_condition_row', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([]);
  vi.mocked(templateRuleAdd).mockResolvedValue([newRule]);
  await open();
  expect(templateRulesList).toHaveBeenCalledExactlyOnceWith(8);
  const heading = screen.getByRole('heading', { name: 'Rules' });
  expect(document.querySelector('.template-cards')!.compareDocumentPosition(heading) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: '+ Rule' }));
  await waitFor(() => expect(templateRuleAdd).toHaveBeenCalledExactlyOnceWith(8));
  const pressed = await screen.findByRole('button', { name: 'Table: add a condition' });
  await waitFor(() => expect(pressed).toHaveAttribute('aria-pressed', 'true'));
  expect(screen.getByRole('textbox', { name: 'Name of rule 1' })).toHaveAttribute('placeholder', 'New rule');
  const property = screen.getByRole('combobox', { name: 'Property of condition 1' });
  expect(FIELDS.map(f => f.label)).not.toContain(property.textContent);
  expect(screen.queryByRole('combobox', { name: 'Property of condition 2' })).not.toBeInTheDocument();
});

it('cr9_c2b_a_row_shows_the_written_name_as_placeholder_and_the_sentence', async () => {
  await open();
  const name = screen.getByRole('textbox', { name: 'Name of rule 1' });
  expect(name).toHaveValue('');
  expect(name).toHaveAttribute('placeholder', 'Extensions is 2');
  expect(screen.getByText('Table where Extensions is 2')).toBeInTheDocument();
});

it('cr9_c2c_a_failed_rules_read_shows_quietly_and_the_cards_stay', async () => {
  vi.mocked(templateRulesList).mockRejectedValue(new Error('no database'));
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Table' } });
  expect(await screen.findByText('Rules could not be read.')).toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  expect(screen.getAllByTestId(/template-card-/)).toHaveLength(3);
});

it('cr9_c3a_choosing_a_property_saves_the_condition_with_the_kinds_first_test', async () => {
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule2));
  await select();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  const property = screen.getByRole('combobox', { name: 'Property of condition 2' });
  expect(await optionsOf(property)).toEqual(['Extensions', 'Shape', 'Width', 'Folding']);
  await chooseValue(property, 'custom.table_shape');
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
    { key: 'custom.table_shape', test: 'any_of', values: [], unit: null },
  ]));
});

it('cr9_c3b_ticking_options_of_a_choice_saves_each_and_offers_only_is_any_of', async () => {
  const withShape = { ...rule2, conditions: [ext2, shape([])] };
  vi.mocked(templateRulesList).mockResolvedValue([withShape]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(withShape));
  await select();
  fireEvent.click(within(row(2)).getByRole('checkbox', { name: 'Round' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(within(row(2)).getByRole('checkbox', { name: 'Round' })).toBeChecked());
  fireEvent.click(within(row(2)).getByRole('checkbox', { name: 'Oval' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledTimes(2));
  expect(lastSave()).toEqual([41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
    { key: 'custom.table_shape', test: 'any_of', values: ['Round', 'Oval'], unit: null },
  ]]);
  expect(await optionsOf(screen.getByRole('combobox', { name: 'Condition 2' }))).toEqual(['is any of']);
});

it('cr9_c3b_unticking_the_last_option_saves_the_condition_with_no_values', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([ruleRound]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(ruleRound));
  await select('Table where Shape is Round');
  fireEvent.click(within(row(1)).getByRole('checkbox', { name: 'Round' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(43, [
    { key: 'custom.table_shape', test: 'any_of', values: [], unit: null },
  ]));
  expect(within(row(1)).getByRole('checkbox', { name: 'Round' })).not.toBeChecked();
  expect(within(row(1)).getByText('Pick a value')).toBeInTheDocument();
});

it('cr9_c3c_a_yes_no_property_saves_is_yes_then_is_no_with_no_value_field', async () => {
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule2));
  await select();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), 'custom.folding');
  await waitFor(() => expect(lastSave()).toEqual([41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
    { key: 'custom.folding', test: 'yes', values: [], unit: null },
  ]]));
  await chooseValue(await screen.findByRole('combobox', { name: 'Condition 2' }), 'no');
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledTimes(2));
  expect(lastSave()![1][1]).toEqual({ key: 'custom.folding', test: 'no', values: [], unit: null });
  expect(within(row(2)).queryByRole('textbox')).not.toBeInTheDocument();
  expect(within(row(2)).queryByRole('checkbox')).not.toBeInTheDocument();
});

it('cr9_c4a_a_number_between_saves_once_both_bounds_parse', async () => {
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule2));
  await select();
  const test = screen.getByRole('combobox', { name: 'Condition 1' });
  expect(await optionsOf(test)).toEqual(['is', 'at least', 'at most', 'between']);
  await chooseValue(test, 'between');
  const from = within(row(1)).getByRole('textbox', { name: 'From' });
  fireEvent.change(from, { target: { value: '7' } });
  fireEvent.blur(from);
  expect(templateRuleConditionsSet).not.toHaveBeenCalled();
  expect(within(row(1)).getByText('Pick a value')).toBeInTheDocument();
  const to = within(row(1)).getByRole('textbox', { name: 'To' });
  fireEvent.change(to, { target: { value: '12' } });
  fireEvent.blur(to);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'between', values: ['7', '12'], unit: null },
  ]));
});

it('cr9_c4b_a_dimension_saves_with_the_fields_first_unit_shown_beside_the_number', async () => {
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(rule2));
  await select();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), 'custom.width');
  await chooseValue(await screen.findByRole('combobox', { name: 'Condition 2' }), 'at_least');
  const value = within(row(2)).getByRole('textbox', { name: 'Value of condition 2' });
  fireEvent.change(value, { target: { value: '120' } });
  fireEvent.blur(value);
  await waitFor(() => expect(lastSave()).toEqual([41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
    { key: 'custom.width', test: 'at_least', values: ['120'], unit: 'CENTIMETERS' },
  ]]));
  expect(within(row(2)).getByText('cm')).toBeInTheDocument();
});

it('cr9_c4c_removing_a_condition_saves_the_list_without_it', async () => {
  const two = { ...rule2, conditions: [ext2, shape(['Round'])] };
  vi.mocked(templateRulesList).mockResolvedValue([two]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(two));
  await select();
  fireEvent.click(screen.getByRole('button', { name: 'Remove condition 2' }));
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
  ]));
});

it('cr9_c5a_renaming_saves_the_name_and_blank_goes_back_to_the_written_name', async () => {
  vi.mocked(templateRuleNameSet).mockResolvedValueOnce([{ ...rule2, name: '2 ext', display_name: '2 ext' }]).mockResolvedValueOnce([rule2]);
  await open();
  const name = screen.getByRole('textbox', { name: 'Name of rule 1' });
  name.focus();
  fireEvent.change(name, { target: { value: '2 ext' } });
  fireEvent.keyDown(name, { key: 'Enter' });
  await waitFor(() => expect(templateRuleNameSet).toHaveBeenCalledExactlyOnceWith(41, '2 ext'));
  const renamed = await screen.findByDisplayValue('2 ext');
  fireEvent.change(renamed, { target: { value: '' } });
  fireEvent.blur(renamed);
  await waitFor(() => expect(templateRuleNameSet).toHaveBeenNthCalledWith(2, 41, ''));
});

it('cr9_c6a_dragging_a_rule_reorders_the_list_at_once', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([rule2, ruleRound]);
  vi.mocked(templateRulesReorder).mockReturnValue(new Promise(() => {}));
  await open();
  await waitFor(() => expect(drag.rules).not.toBeNull());
  act(() => drag.rules!({ active: { id: 43 }, over: { id: 41 } }));
  expect(templateRulesReorder).toHaveBeenCalledExactlyOnceWith(8, [43, 41]);
  expect(screen.getAllByTestId(/rule-row-/).map(r => r.getAttribute('data-testid'))).toEqual(['rule-row-43', 'rule-row-41']);
});

it('cr9_c6b_deleting_a_rule_asks_first', async () => {
  vi.mocked(templateRuleDelete).mockResolvedValue([]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Delete rule Extensions is 2' }));
  expect(await screen.findByText('Delete the rule “Extensions is 2”?')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Keep' }));
  expect(templateRuleDelete).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete rule Extensions is 2' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(templateRuleDelete).toHaveBeenCalledExactlyOnceWith(41));
  await waitFor(() => expect(screen.queryAllByTestId(/rule-row-/)).toHaveLength(0));
});

it('cr9_c7a_an_unavailable_condition_says_it_is_no_longer_in_the_form', async () => {
  const legs: RuleCondition = { key: 'custom.legs', label: 'custom.legs', kind: 'integer', test: 'is', values: ['4'], unit: null, state: 'unavailable', stale_values: [] };
  const sentence = 'Table where Extensions is 2 — not used until every condition is complete';
  vi.mocked(templateRulesList).mockResolvedValue([{ ...rule2, sentence, usable: false, conditions: [ext2, legs] }]);
  await select(sentence);
  expect(within(row(2)).getByText('No longer in the Table form')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: sentence })).toBeInTheDocument();
});

it('cr9_c7b_a_stale_option_is_ticked_and_once_unticked_not_offered', async () => {
  const stale = { ...rule2, conditions: [ext2, shape(['Round', 'Hexagon'], ['Hexagon'])] };
  vi.mocked(templateRulesList).mockResolvedValue([stale]);
  vi.mocked(templateRuleConditionsSet).mockImplementation(echo(stale));
  await select();
  expect(within(row(2)).getByRole('checkbox', { name: 'Round' })).toBeChecked();
  const hexagon = within(row(2)).getByRole('checkbox', { name: 'Hexagon (no longer an option)' });
  expect(hexagon).toBeChecked();
  fireEvent.click(hexagon);
  await waitFor(() => expect(templateRuleConditionsSet).toHaveBeenCalledExactlyOnceWith(41, [
    { key: 'custom.extensions', test: 'is', values: ['2'], unit: null },
    { key: 'custom.table_shape', test: 'any_of', values: ['Round'], unit: null },
  ]));
  await waitFor(() => expect(within(row(2)).queryByRole('checkbox', { name: /Hexagon/ })).not.toBeInTheDocument());
});

it('cr9_c7c_an_incomplete_condition_asks_for_a_value', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([{ ...rule2, usable: false, conditions: [{ ...ext2, values: [], state: 'incomplete' }] }]);
  await select('Table where Extensions is 2');
  expect(within(row(1)).getByText('Pick a value')).toBeInTheDocument();
});

it('cr9_c7d_a_failed_save_is_shown_and_the_stored_rules_are_read_again', async () => {
  vi.mocked(templateRuleConditionsSet).mockRejectedValue(new Error('not a number'));
  await select();
  const value = within(row(1)).getByRole('textbox', { name: 'Value of condition 1' });
  fireEvent.change(value, { target: { value: '3' } });
  fireEvent.blur(value);
  expect(await screen.findByRole('alert')).toHaveTextContent('not a number');
  await waitFor(() => expect(templateRulesList).toHaveBeenCalledTimes(2));
  expect(vi.mocked(templateRulesList).mock.calls[1]).toEqual([8]);
});

it('cr9_c7e_the_read_back_follows_the_saved_rule', async () => {
  const saved = { ...rule2, display_name: 'Extensions is 2 and Shape is Round', sentence: 'Table where Extensions is 2 and Shape is Round', conditions: [ext2, shape(['Round'])] };
  vi.mocked(templateRuleConditionsSet).mockResolvedValue([saved]);
  await select();
  fireEvent.click(screen.getByRole('button', { name: '+ condition' }));
  await chooseValue(screen.getByRole('combobox', { name: 'Property of condition 2' }), 'custom.table_shape');
  expect(await screen.findByRole('button', { name: 'Table where Extensions is 2 and Shape is Round' })).toBeInTheDocument();
  expect(screen.getByRole('textbox', { name: 'Name of rule 1' })).toHaveAttribute('placeholder', 'Extensions is 2 and Shape is Round');
});
