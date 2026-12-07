import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { addContainer, getTemplate, listTemplates, removeContainer, setPresets, type Template } from '@/services/templates';
import {
  templateRuleFields, templateRuleShotAdd, templateRuleShotLabelSet, templateRuleShotRemove, templateRuleShotSet,
  templateRuleShotsOrderSet, templateRulesList, type Rule,
} from '@/services/templateRules';
import { chooseValue } from '@/test/select';

// CR9·U2 — the rule's shots on the same cards (corrections master plan §5 RE4; book 10G §11 rule 6):
// rows CR9·C8–C11. CR10·U2: a set is opened through the set bar, the Original comes back with the line's "Original",
// and × says "Leave out … in this set" / "Delete shot …" (RE4 amended).

/** The drag ends of the editor's two sorts (the cards' and the set list's), captured from the real DndContexts. */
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

const T = 1099511627777;
const presets = (zoom = 0) => ({ split: false, shape: null as string | null, zoom, frame_position: { x: 50, y: 50 } });
const c = (id: number, name: string, final_no = id, shoot_no = id) => ({
  id, final_no, shoot_no, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const t = (): Template => ({ id: 8, item_type: 'Table', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const rule2: Rule = {
  id: 41, position: 1, name: null, display_name: 'Extensions is 2', sentence: 'Table where Extensions is 2', usable: true, own_final: false, own_shooting: false,
  conditions: [{ key: 'custom.extensions', label: 'Extensions', kind: 'integer', test: 'is', values: ['2'], unit: null, state: 'ready', stale_values: [] }],
  shots: [
    { container: c(1, 'Front', 1, 1), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
    { container: { ...c(T, 'Top view', 2, 4), example_file: null, example_path: null }, mark: 'added', final_index: 2, shoot_index: 4, own_example: false, own_name: null, own_description: null },
    { container: { ...c(2, 'Side', 3, 2), presets: presets(10) }, mark: 'changed', final_index: 3, shoot_index: 2, own_example: false, own_name: null, own_description: null },
    { container: c(3, 'Detail', 4, 3), mark: 'template', final_index: 4, shoot_index: 3, own_example: false, own_name: null, own_description: null },
  ],
};
/** rule2 with Detail left out (numbered 0, at its type position). */
const detailLeftOut: Rule = {
  ...rule2,
  shots: rule2.shots.map(s => s.container.id === 3 ? { ...s, mark: 'left_out', container: { ...s.container, final_no: 0, shoot_no: 0 } } : s),
};

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockResolvedValue([rule2]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.sets = null; });

/** Opens "Table" and, through the set bar, rule2's set. */
async function selectRule2() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Table' } });
  await screen.findByRole('button', { name: '+ Set' });
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Extensions is 2' }));
  await screen.findByTestId(`template-card-${T}`);
}
const cardIds = () => screen.getAllByTestId(/template-card-/).map(card => Number(card.getAttribute('data-testid')!.split('-').pop()));
const card = (id: number) => screen.getByTestId(`template-card-${id}`);
const numbers = () => cardIds().map(id => card(id).querySelector('.template-card-number')?.textContent ?? null);

it('cr9_c8a_a_selected_rule_shows_its_shots_marked_in_final_order', async () => {
  await selectRule2();
  expect(cardIds()).toEqual([1, T, 2, 3]);
  expect(numbers()).toEqual(['1', '2', '3', '4']);
  expect(card(T)).toHaveAttribute('data-mark', 'added');
  expect(within(card(T)).getByText('Added')).toBeInTheDocument();
  expect(card(2)).toHaveAttribute('data-mark', 'changed');
  expect(within(card(2)).getByText('Changed')).toBeInTheDocument();
  expect(card(1)).not.toHaveAttribute('data-mark');
  expect(card(3)).not.toHaveAttribute('data-mark');
  expect(within(card(2)).getByRole('status', { name: 'Zoom of container 3' })).toHaveTextContent('10 % · 1.11×');
});

it('cr9_c8b_shooting_order_then_back_to_the_types_cards', async () => {
  await selectRule2();
  fireEvent.click(screen.getByRole('button', { name: 'Shooting order' }));
  expect(cardIds()).toEqual([1, 2, 3, T]);
  expect(numbers()).toEqual(['1', '2', '3', '4']);
  fireEvent.click(screen.getByRole('button', { name: 'Show the Original' }));
  await waitFor(() => expect(cardIds()).toEqual([1, 2, 3]));
  expect(document.querySelectorAll('[data-mark]')).toHaveLength(0);
});

it('cr9_c9a_framing_a_type_card_in_a_rule_saves_the_rules_change', async () => {
  vi.mocked(templateRuleShotSet).mockResolvedValue([rule2]);
  await selectRule2();
  await chooseValue(within(card(2)).getByRole('combobox', { name: 'Shape container 3' }), '1:1');
  await waitFor(() => expect(templateRuleShotSet).toHaveBeenCalledExactlyOnceWith(41, 2,
    { left_out: false, split: false, shape: '1:1', zoom: 10, frame_position: { x: 50, y: 50 } }, expect.any(String)));
  expect(setPresets).not.toHaveBeenCalled();
});

it('cr9_c9b_leaving_out_a_type_card_and_bringing_it_back', async () => {
  vi.mocked(templateRuleShotSet).mockResolvedValueOnce([detailLeftOut]).mockResolvedValueOnce([rule2]);
  await selectRule2();
  fireEvent.click(within(card(3)).getByRole('button', { name: 'Leave out Detail in this set' }));
  await waitFor(() => expect(templateRuleShotSet).toHaveBeenCalledExactlyOnceWith(41, 3,
    { left_out: true, split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, expect.any(String)));
  expect(screen.queryByRole('button', { name: 'Keep' })).not.toBeInTheDocument();
  await waitFor(() => expect(card(3)).toHaveAttribute('data-mark', 'left_out'));
  expect(within(card(3)).getByText('Left out')).toBeInTheDocument();
  expect(card(3).querySelector('.template-card-number')).toBeNull();
  fireEvent.click(within(card(3)).getByRole('button', { name: 'Bring back Detail' }));
  await waitFor(() => expect(templateRuleShotSet).toHaveBeenNthCalledWith(2, 41, 3,
    { left_out: false, split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, expect.any(String)));
});

// CR20 OP5 (RE4 v12): a type card in a set now names and replaces the set's own photo (cr20_set_photos.test.tsx); it
// still cannot delete the type's shot.
it('cr9_c9c_a_type_card_in_a_rule_cannot_remove_the_types_shot', async () => {
  await selectRule2();
  expect(within(card(1)).queryByRole('button', { name: 'Delete shot Front' })).not.toBeInTheDocument();
  fireEvent.click(within(card(1)).getByRole('button', { name: 'Leave out Front in this set' }));
  expect(removeContainer).not.toHaveBeenCalled();
});

it('cr9_c10a_the_add_tile_adds_a_rule_shot', async () => {
  vi.mocked(templateRuleShotAdd).mockResolvedValue([rule2]);
  await selectRule2();
  expect(screen.getByRole('button', { name: /Add shot/ })).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Add without a photo' }));
  await waitFor(() => expect(templateRuleShotAdd).toHaveBeenCalledExactlyOnceWith(41, null));
  expect(addContainer).not.toHaveBeenCalled();
});

it('cr9_c10b_an_added_card_is_a_full_card_over_the_rule_shot_commands', async () => {
  vi.mocked(templateRuleShotLabelSet).mockResolvedValue([rule2]);
  vi.mocked(templateRuleShotRemove).mockResolvedValue([rule2]);
  await selectRule2();
  const name = within(card(T)).getByRole('textbox', { name: 'Name of container 2' });
  fireEvent.change(name, { target: { value: 'Top' } });
  fireEvent.blur(name);
  await waitFor(() => expect(templateRuleShotLabelSet).toHaveBeenCalledExactlyOnceWith(T, 'Top', '', expect.any(String)));
  fireEvent.click(within(card(T)).getByRole('button', { name: 'Delete shot Top view' }));
  expect(templateRuleShotRemove).not.toHaveBeenCalled();
  fireEvent.click(await screen.findByRole('button', { name: 'Delete shot' }));
  await waitFor(() => expect(templateRuleShotRemove).toHaveBeenCalledExactlyOnceWith(T));
});

it('cr9_c11a_dragging_an_added_card_in_final_order', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockResolvedValue([rule2]);
  await selectRule2();
  act(() => drag.cards!({ active: { id: T }, over: { id: 3 } }));
  await waitFor(() => expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(41, false, [1, 2, 3, T], expect.any(String)));
});

// CR10·U3 (RE6): a type card in a set drags too; its second half (a type card's drop) is CR10·C14(c).
it('cr9_c11b_dragging_an_added_card_in_shooting_order', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockResolvedValue([rule2]);
  await selectRule2();
  fireEvent.click(screen.getByRole('button', { name: 'Shooting order' }));
  act(() => drag.cards!({ active: { id: T }, over: { id: 1 } }));
  await waitFor(() => expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(41, true, [T, 1, 2, 3], expect.any(String)));
});
