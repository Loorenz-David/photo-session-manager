import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, removeContainer, type Template } from '@/services/templates';
import {
  templateRuleAdd, templateRuleDelete, templateRuleFields, templateRuleNameSet, templateRuleShotRemove, templateRuleShotSet,
  templateRulesList, templateRulesReorder, type Rule, type RuleField, type RuleShot,
} from '@/services/templateRules';

// CR10·U2 — the set bar, the set's frame and line, × that says what it does (corrections master plan §5 RE5, RE4
// amended; book 10G §12 rules 1–3): rows CR10·C8–C13.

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
const t = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const FIELDS: RuleField[] = [
  { key: 'custom.quantity', label: 'Quantity', kind: 'choice', choices: ['1', '2', '3', '4', '5', '6'], units: [], numeric: false, default_unit: null },
  { key: 'custom.shape', label: 'Shape', kind: 'choice', choices: ['Round', 'Square'], units: [], numeric: false, default_unit: null },
];
const plain = (): RuleShot[] => [
  { container: c(1, 'Front'), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
  { container: c(2, 'Side'), mark: 'template', final_index: 2, shoot_index: 2, own_example: false, own_name: null, own_description: null },
  { container: c(3, 'Detail'), mark: 'template', final_index: 3, shoot_index: 3, own_example: false, own_name: null, own_description: null },
];
const set = (id: number, position: number, name: string | null, display_name: string, sentence: string, shots = plain()): Rule => ({
  id, position, name, display_name, sentence, usable: true, own_final: false, own_shooting: false, conditions: [], shots,
});
const sets: Rule = {
  ...set(41, 1, 'Sets', 'Sets', 'Armchairs where Quantity is 1–5', [
    { container: c(1, 'Front', 1, 1), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
    { container: { ...c(T, 'Top view', 2, 3), example_file: null, example_path: null }, mark: 'added', final_index: 2, shoot_index: 4, own_example: false, own_name: null, own_description: null },
    { container: { ...c(2, 'Side', 3, 2), presets: presets(10) }, mark: 'changed', final_index: 3, shoot_index: 2, own_example: false, own_name: null, own_description: null },
    { container: c(3, 'Detail', 0, 0), mark: 'left_out', final_index: 4, shoot_index: 3, own_example: false, own_name: null, own_description: null },
  ]),
  conditions: [{
    key: 'custom.quantity', label: 'Quantity', kind: 'choice', test: 'any_of', values: ['1', '2', '3', '4', '5'], unit: null,
    state: 'ready', stale_values: [],
  }],
};
const round = set(42, 2, null, 'Shape is Round', 'Armchairs where Shape is Round');
const newSet: Rule = { ...set(46, 1, null, 'New set', 'Armchairs: add a condition'), usable: false };
const five: Rule[] = ['Sets', 'Two', 'Three', 'Four', 'Five'].map((name, n) => set(41 + n, n + 1, name, name, `Armchairs where Quantity is ${n + 1}`,
  name === 'Four' ? plain().map(s => s.container.id === 2 ? { ...s, mark: 'changed', container: { ...s.container, presets: presets(20) } } : s) : plain()));

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue(FIELDS);
  vi.mocked(templateRulesList).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.sets = null; });

/** Opens "Armchairs" and waits until its sets are read. */
async function open() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId('template-card-1');
  await screen.findByRole('button', { name: '+ Set' });
}
const current = () => screen.getByTestId('set-current');
const cardIds = () => screen.getAllByTestId(/template-card-/).map(card => card.getAttribute('data-testid')!.replace('template-card-', ''));
const cards = () => document.querySelector('.template-cards')!;
/** The list's rows, by the name of the button that opens each. */
const rowNames = () => within(screen.getByRole('list', { name: 'Sets' })).getAllByRole('button')
  .map(button => button.getAttribute('aria-label')!).filter(name => !name.startsWith('Drag set '));
async function chooseSet(name: string) {
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name }));
}

it('cr10_c8a_the_set_bar_shows_the_original_first_then_the_sets', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets, round]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  expect(within(current()).getByText('Original')).toBeInTheDocument();
  expect(within(current()).getByText('Used when no set matches')).toBeInTheDocument();
  await screen.findByRole('list', { name: 'Sets' });
  expect(rowNames()).toEqual(['Original', 'Sets', 'Shape is Round']);
  expect(within(screen.getByTestId('set-row-41')).getByText('Armchairs where Quantity is 1–5')).toBeInTheDocument();
  expect(within(screen.getByTestId('set-row-41')).getByText('3 shots changed')).toBeInTheDocument();
  expect(within(screen.getByTestId('set-row-42')).getByText('No changes')).toBeInTheDocument();
  expect(cardIds()).toEqual(['1', '2', '3']);
  expect(document.querySelectorAll('.template-card[data-mark]')).toHaveLength(0);
  expect(cards()).not.toHaveAttribute('data-set-frame');
});

it('cr10_c8b_a_failed_read_says_so_quietly_and_the_original_stays_usable', async () => {
  vi.mocked(templateRulesList).mockRejectedValue(new Error('no database'));
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  expect(await within(await screen.findByRole('region', { name: 'Set bar' })).findByText('Sets could not be read.')).toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: '+ Set' })).not.toBeInTheDocument();
  expect(cardIds()).toEqual(['1', '2', '3']);
  expect(screen.getByRole('combobox', { name: 'Shape container 1' })).toBeInTheDocument();
});

it('cr10_c9a_previous_and_next_step_through_the_sets_and_stop_at_the_ends', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets, round]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  expect(within(current()).getByText('Sets')).toBeInTheDocument();
  expect(cardIds()).toEqual(['1', String(T), '2', '3']);
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  expect(within(current()).getByText('Shape is Round')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Next set' })).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Previous set' }));
  fireEvent.click(screen.getByRole('button', { name: 'Previous set' }));
  expect(within(current()).getByText('Original')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Previous set' })).toBeDisabled();
});

it('cr10_c9b_the_list_jumps_to_any_set', async () => {
  vi.mocked(templateRulesList).mockResolvedValue(five);
  await open();
  await chooseSet('Four');
  expect(within(current()).getByText('Four')).toBeInTheDocument();
  expect(screen.getByTestId('template-card-2')).toHaveAttribute('data-mark', 'changed');
  await waitFor(() => expect(screen.queryByRole('list', { name: 'Sets' })).not.toBeInTheDocument());
});

it('cr10_c10a_plus_set_adds_and_opens_a_new_set', async () => {
  vi.mocked(templateRuleAdd).mockResolvedValue([newSet]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: '+ Set' }));
  await waitFor(() => expect(templateRuleAdd).toHaveBeenCalledExactlyOnceWith(8));
  await waitFor(() => expect(within(current()).getByText('New set')).toBeInTheDocument());
  const name = screen.getByRole('textbox', { name: 'Name of set' });
  expect(name).toHaveAttribute('placeholder', 'New set');
  expect(name).toHaveValue('');
  const property = screen.getByRole('combobox', { name: 'Property of condition 1' });
  expect(FIELDS.map(f => f.label)).not.toContain(property.textContent);
  expect(screen.queryByRole('combobox', { name: 'Property of condition 2' })).not.toBeInTheDocument();
});

it('cr10_c10b_the_set_is_named_in_the_bar', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  vi.mocked(templateRuleNameSet).mockResolvedValue([{ ...sets, name: 'Small sets', display_name: 'Small sets' }]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  const name = screen.getByRole('textbox', { name: 'Name of set' });
  name.focus();
  fireEvent.change(name, { target: { value: 'Small sets' } });
  fireEvent.keyDown(name, { key: 'Enter' });
  await waitFor(() => expect(templateRuleNameSet).toHaveBeenCalledExactlyOnceWith(41, 'Small sets'));
});

it('cr10_c10c_the_set_is_deleted_in_the_bar_after_asking', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  vi.mocked(templateRuleDelete).mockResolvedValue([]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  fireEvent.click(screen.getByRole('button', { name: 'Delete set Sets' }));
  expect(await screen.findByText('Delete the set “Sets”?')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Keep' }));
  expect(templateRuleDelete).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete set Sets' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
  await waitFor(() => expect(templateRuleDelete).toHaveBeenCalledExactlyOnceWith(41));
  await waitFor(() => expect(within(current()).getByText('Original')).toBeInTheDocument());
});

it('cr10_c10d_the_original_has_no_conditions_name_or_delete', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  await open();
  expect(screen.queryByRole('textbox', { name: 'Name of set' })).not.toBeInTheDocument();
  expect(screen.queryByRole('combobox', { name: 'Property of condition 1' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /^Delete set / })).not.toBeInTheDocument();
  expect(screen.getByText('A set changes the shots for items with given properties. Items that match no set use the Original.')).toBeInTheDocument();
});

it('cr10_c11a_dragging_in_the_list_sets_the_priority_at_once', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets, round]);
  vi.mocked(templateRulesReorder).mockReturnValue(new Promise(() => {}));
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  await screen.findByRole('list', { name: 'Sets' });
  await waitFor(() => expect(drag.sets).not.toBeNull());
  act(() => drag.sets!({ active: { id: 42 }, over: { id: 41 } }));
  expect(templateRulesReorder).toHaveBeenCalledExactlyOnceWith(8, [42, 41]);
  expect(rowNames()).toEqual(['Original', 'Shape is Round', 'Sets']);
  expect(screen.queryByRole('button', { name: 'Drag set Original' })).not.toBeInTheDocument();
});

it('cr10_c12a_a_set_frames_the_cards_and_names_itself_in_a_line', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  expect(cards()).toHaveAttribute('data-set-frame');
  expect(screen.getByTestId('set-line')).toHaveTextContent('Editing set Sets: changes apply only to Armchairs where Quantity is 1–5 · Original');
  expect(within(screen.getByTestId('template-card-2')).getByText('Changed')).toBeInTheDocument();
  expect(within(screen.getByTestId(`template-card-${T}`)).getByText('Added')).toBeInTheDocument();
  expect(within(screen.getByTestId('template-card-3')).getByText('Left out')).toBeInTheDocument();
  expect(within(screen.getByTestId('template-card-3')).getByRole('button', { name: 'Bring back Detail' })).toBeInTheDocument();
});

it('cr10_c12b_the_line_steps_back_to_the_original_with_no_marks', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  fireEvent.click(screen.getByRole('button', { name: 'Show the Original' }));
  expect(cardIds()).toEqual(['1', '2', '3']);
  expect(cards()).not.toHaveAttribute('data-set-frame');
  expect(screen.queryByTestId('set-line')).not.toBeInTheDocument();
  expect(document.querySelectorAll('.template-card[data-mark]')).toHaveLength(0);
});

it('cr10_c12c_a_set_not_used_yet_says_so_in_the_line', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([newSet]);
  await open();
  await chooseSet('New set');
  expect(screen.getByTestId('set-line')).toHaveTextContent('Editing set New set: not used until its conditions are complete · Original');
});

it('cr10_c13a_x_on_the_original_deletes_the_shot_after_asking', async () => {
  vi.mocked(removeContainer).mockResolvedValue({ ...t(), containers: t().containers.filter(x => x.id !== 1) });
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Delete shot Front' }));
  expect(await screen.findByText('Delete Front and its example photo?')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Keep' }));
  expect(removeContainer).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete shot Front' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Delete shot' }));
  await waitFor(() => expect(removeContainer).toHaveBeenCalledExactlyOnceWith(1));
});

it('cr10_c13b_x_in_a_set_leaves_the_shot_out_without_asking', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  vi.mocked(templateRuleShotSet).mockResolvedValue([sets]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  fireEvent.click(screen.getByRole('button', { name: 'Leave out Front in this set' }));
  await waitFor(() => expect(templateRuleShotSet).toHaveBeenCalledExactlyOnceWith(41, 1,
    { left_out: true, split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, expect.any(String)));
  expect(screen.queryByText(/and its example photo\?/)).not.toBeInTheDocument();
});

it('cr10_c13c_x_on_an_added_shot_deletes_it_after_asking', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([sets]);
  vi.mocked(templateRuleShotRemove).mockResolvedValue([sets]);
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  fireEvent.click(screen.getByRole('button', { name: 'Delete shot Top view' }));
  await screen.findByText('Delete Top view and its example photo?');
  expect(templateRuleShotRemove).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Delete shot' }));
  await waitFor(() => expect(templateRuleShotRemove).toHaveBeenCalledExactlyOnceWith(T));
});
