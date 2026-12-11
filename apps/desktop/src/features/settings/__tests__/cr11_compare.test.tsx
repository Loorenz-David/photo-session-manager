import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import { templateRuleFields, templateRulesList, type Rule, type RuleShot } from '@/services/templateRules';
import {
  templateComparisonRemove, templateComparisonSet, templateComparisonsList, type Comparison,
} from '@/services/templateComparisons';

// CR11·U4 — Compare on the card (corrections master plan §5 CP5; book 10G §12 rule 6): rows CR11·C18–C19. Mocks copy
// `cr10_set_bar.test.tsx` plus the comparisons module; "Dining chair" (id 9) has D1 Front, D2 Side, D3 Corner (zoom 30,
// frame {0, 50}) and the set "Quantity 7–12" (id 51, D3 zoom 20).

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
vi.mock('@/services/templateComparisons', () => ({
  templateComparisonsList: vi.fn(), templateComparisonSet: vi.fn(), templateComparisonRemove: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const presets = (zoom = 0, frame_position = { x: 50, y: 50 }) => ({ split: false, shape: null as string | null, zoom, frame_position });
const c = (id: number, name: string, final_no = id, shoot_no = final_no) => ({
  id, final_no, shoot_no, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const armchairs = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front'), c(2, 'Side'), c(3, 'Detail')] });
const D1 = c(201, 'Front', 1);
const D2 = c(202, 'Side', 2);
const D3 = { ...c(203, 'Corner', 3), presets: presets(30, { x: 0, y: 50 }) };
const chair = (): Template => ({ id: 9, item_type: 'Dining chair', containers: [D1, D2, D3] });
const rule = (id: number, name: string, shots: RuleShot[], position = 1): Rule => ({
  id, position, name, display_name: name, sentence: `where ${name}`, usable: true, own_final: false, own_shooting: false, conditions: [], shots,
});
/** "Quantity 7–12": D1, D2 as the Original (or D2 left out), D3 changed to zoom 20. */
const rq = (leftOutD2 = false): Rule => rule(51, 'Quantity 7–12', [
  { container: D1, mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
  { container: leftOutD2 ? { ...D2, final_no: 0, shoot_no: 0 } : D2, mark: leftOutD2 ? 'left_out' : 'template', final_index: 2, shoot_index: 2, own_example: false, own_name: null, own_description: null },
  { container: { ...D3, final_no: leftOutD2 ? 2 : 3, presets: presets(20, { x: 0, y: 50 }) }, mark: 'changed', final_index: 3, shoot_index: 3, own_example: false, own_name: null, own_description: null },
]);
/** CR10's "Sets" on Armchairs (id 41), its shots as the Original's. */
const sets = (): Rule => rule(41, 'Sets', armchairs().containers.map((container, i) => ({
  container, mark: 'template' as const, final_index: i + 1, shoot_index: i + 1, own_example: false, own_name: null, own_description: null,
})));
const compared = (rule_id: number | null, container_id: number, other_shot = { ...D3, example_path: '/tmp/203.jpg' }): Comparison => ({
  rule_id, container_id, other_template_id: 9, other_item_type: 'Dining chair', other_rule_id: null, other_set_name: 'Original', other_shot,
});

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([
    { id: 8, item_type: 'Armchairs', container_count: 3 }, { id: 9, item_type: 'Dining chair', container_count: 3 },
    { id: 10, item_type: 'Table', container_count: 3 },
  ]);
  vi.mocked(getTemplate).mockImplementation(async type => (type === 'Dining chair' ? chair() : armchairs()));
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockImplementation(async id => (id === 9 ? [rq()] : []));
  vi.mocked(templateComparisonsList).mockResolvedValue([]);
  vi.mocked(templateComparisonSet).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.sets = null; });

async function open() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId('template-card-1');
  await screen.findByRole('button', { name: '+ Set' });
  await waitFor(() => expect(templateComparisonsList).toHaveBeenCalledWith(8));
}
const card = (id: number) => screen.getByTestId(`template-card-${id}`);
const dialog = () => screen.getByRole('dialog', { name: 'Compare with another shot' });
const buttonNames = (root: HTMLElement) => within(root).getAllByRole('button').map(b => b.getAttribute('aria-label') ?? b.textContent ?? '');

it('cr11_c18a_the_picker_steps_through_type_set_and_shot', async () => {
  await open();
  fireEvent.click(within(card(2)).getByRole('button', { name: 'Compare Side' }));
  await within(dialog()).findByRole('button', { name: 'Dining chair' });
  expect(buttonNames(dialog()).filter(n => ['Armchairs', 'Dining chair', 'Table'].includes(n))).toEqual(['Armchairs', 'Dining chair', 'Table']);
  fireEvent.click(within(dialog()).getByRole('button', { name: 'Dining chair' }));
  await within(dialog()).findByRole('button', { name: 'Original' });
  expect(within(dialog()).getByRole('button', { name: 'Quantity 7–12' })).toBeInTheDocument();
  fireEvent.click(within(dialog()).getByRole('button', { name: 'Original' }));
  const thumbs = await within(dialog()).findAllByRole('button', { name: / · / });
  expect(thumbs.map(t => t.getAttribute('aria-label'))).toEqual(['1 · Front', '2 · Side', '3 · Corner']);
  fireEvent.click(within(dialog()).getByRole('button', { name: '3 · Corner' }));
  await waitFor(() => expect(templateComparisonSet).toHaveBeenCalledExactlyOnceWith(8, null, 2, 9, null, 203));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
});

it('cr11_c18b_a_set_of_the_other_type_offers_its_shots_without_left_out_ones', async () => {
  vi.mocked(templateRulesList).mockImplementation(async id => (id === 9 ? [rq(true)] : []));
  await open();
  fireEvent.click(within(card(2)).getByRole('button', { name: 'Compare Side' }));
  fireEvent.click(await within(dialog()).findByRole('button', { name: 'Dining chair' }));
  fireEvent.click(await within(dialog()).findByRole('button', { name: 'Quantity 7–12' }));
  const thumbs = await within(dialog()).findAllByRole('button', { name: / · / });
  expect(thumbs.map(t => t.getAttribute('aria-label'))).toEqual(['1 · Front', '2 · Corner']);
  fireEvent.click(within(dialog()).getByRole('button', { name: '2 · Corner' }));
  await waitFor(() => expect(templateComparisonSet).toHaveBeenCalledExactlyOnceWith(8, null, 2, 9, 51, 203));
});

it('cr11_c18c_only_the_own_type_can_still_be_compared', async () => {
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: 'Armchairs', container_count: 3 }]);
  await open();
  fireEvent.click(within(card(2)).getByRole('button', { name: 'Compare Side' }));
  expect(await within(dialog()).findByRole('button', { name: 'Armchairs' })).toBeInTheDocument();
  expect(within(dialog()).queryByText('No other item type has a template yet.')).not.toBeInTheDocument();
  fireEvent.click(within(dialog()).getByRole('button', { name: 'Armchairs' }));
  fireEvent.click(await within(dialog()).findByRole('button', { name: 'Original' }));
  fireEvent.click(await within(dialog()).findByRole('button', { name: '1 · Front' }));
  await waitFor(() => expect(templateComparisonSet).toHaveBeenCalledExactlyOnceWith(8, null, 2, 8, null, 1));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
});

it('cr11_c19a_the_comparison_shows_beside_the_own_shot', async () => {
  vi.mocked(templateComparisonsList).mockResolvedValue([compared(null, 2)]);
  await open();
  await waitFor(() => expect(card(2)).toHaveAttribute('data-comparing'));
  expect(within(card(2)).getByTestId('compare-own')).toBeInTheDocument();
  const other = within(card(2)).getByTestId('compare-other');
  const crop = other.querySelector<HTMLElement>('.preset-crop')!;
  expect(parseFloat(crop.style.left)).toBeCloseTo(0, 2);
  expect(parseFloat(crop.style.width)).toBeCloseTo(70, 2);
  expect(crop).not.toHaveAttribute('data-movable');
  expect(other.querySelector('.preset-source img')).toHaveAttribute('src', 'asset:/tmp/203.jpg');
  expect(within(card(2)).getByTestId('compare-caption')).toHaveTextContent('Dining chair · Original · Corner');
  expect(within(card(1)).queryByTestId('compare-other')).not.toBeInTheDocument();
  expect(within(card(3)).queryByTestId('compare-other')).not.toBeInTheDocument();
});

it('cr11_c19b_x_removes_the_comparison', async () => {
  vi.mocked(templateComparisonsList).mockResolvedValue([compared(null, 2)]);
  vi.mocked(templateComparisonRemove).mockResolvedValue([]);
  await open();
  fireEvent.click(await within(card(2)).findByRole('button', { name: 'Remove comparison' }));
  await waitFor(() => expect(templateComparisonRemove).toHaveBeenCalledExactlyOnceWith(8, null, 2));
  await waitFor(() => expect(within(card(2)).queryByTestId('compare-other')).not.toBeInTheDocument());
});

it('cr11_c19c_a_comparison_shows_only_in_its_set', async () => {
  vi.mocked(templateRulesList).mockImplementation(async id => (id === 9 ? [rq()] : [sets()]));
  vi.mocked(templateComparisonsList).mockResolvedValue([compared(null, 2), compared(41, 1, { ...D1, example_path: '/tmp/201.jpg' })]);
  await open();
  await waitFor(() => expect(within(card(2)).getByTestId('compare-other')).toBeInTheDocument());
  expect(screen.getAllByTestId('compare-other')).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Sets' }));
  await screen.findByTestId('set-line');
  expect(screen.getAllByTestId('compare-other')).toHaveLength(1);
  expect(within(card(1)).getByTestId('compare-other')).toBeInTheDocument();
});

it('cr11_c19d_a_failed_read_shows_no_comparison_and_no_alert', async () => {
  vi.mocked(templateComparisonsList).mockRejectedValue(new Error('no database'));
  await open();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  expect(screen.queryByTestId('compare-other')).not.toBeInTheDocument();
  for (const [id, title] of [[1, 'Front'], [2, 'Side'], [3, 'Detail']] as const) {
    expect(within(card(id)).getByRole('button', { name: `Compare ${title}` })).toBeInTheDocument();
  }
});
