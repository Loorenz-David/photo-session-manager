import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, type Template } from '@/services/templates';
import { templateRuleFields, templateRuleOrderReset, templateRuleShotsOrderSet, templateRulesList, type Rule } from '@/services/templateRules';

// CR10·U3 — dragging the cards of a set into its own order, per order, and "Use the Original's order" (corrections
// master plan §5 RE6; book 10G §12 rule 4): rows CR10·C14.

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
const base = { id: 41, position: 1, name: 'Sets', display_name: 'Sets', sentence: 'Armchairs where Quantity is 1–5', usable: true, conditions: [] };
/** Final A1 T2 B3 C4, shooting A1 B2 C3 T4; T added, nothing left out. */
const ordered: Rule = {
  ...base, own_final: false, own_shooting: false,
  shots: [
    { container: c(1, 'Front', 1, 1), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
    { container: { ...c(T, 'Top view', 2, 4), example_file: null, example_path: null }, mark: 'added', final_index: 2, shoot_index: 4, own_example: false, own_name: null, own_description: null },
    { container: c(2, 'Side', 3, 2), mark: 'template', final_index: 3, shoot_index: 2, own_example: false, own_name: null, own_description: null },
    { container: c(3, 'Detail', 4, 3), mark: 'template', final_index: 4, shoot_index: 3, own_example: false, own_name: null, own_description: null },
  ],
};
/** As `ordered`, with C left out (unnumbered, at its type position). */
const sets: Rule = {
  ...ordered,
  shots: ordered.shots.map(s => s.container.id === 3 ? { ...s, mark: 'left_out', container: { ...s.container, final_no: 0, shoot_no: 0 } } : s),
};

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); drag.cards = null; drag.sets = null; });

/** Opens "Armchairs" and its first set. */
async function openSet(first: Rule) {
  vi.mocked(templateRulesList).mockResolvedValue([first]);
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByRole('button', { name: '+ Set' });
  fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
  await screen.findByTestId('set-line');
  await waitFor(() => expect(drag.cards).not.toBeNull());
}

it('cr10_c14a_any_card_of_a_set_drags_in_final_order', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockReturnValue(new Promise(() => {}));
  await openSet(ordered);
  for (const title of ['Front', 'Side', 'Detail', 'Top view']) expect(screen.getByRole('button', { name: `Drag ${title}` })).toBeInTheDocument();
  act(() => drag.cards!({ active: { id: 3 }, over: { id: T } }));
  expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(41, false, [1, 3, T, 2], expect.any(String));
});

it('cr10_c14b_an_own_order_is_marked_and_goes_back_to_the_originals', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockResolvedValue([{ ...ordered, own_final: true }]);
  vi.mocked(templateRuleOrderReset).mockResolvedValue([ordered]);
  await openSet(ordered);
  expect(screen.queryByText('Own order')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: "Use the Original's order" })).not.toBeInTheDocument();
  act(() => drag.cards!({ active: { id: 3 }, over: { id: T } }));
  expect(await screen.findByText('Own order')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: "Use the Original's order" }));
  await waitFor(() => expect(templateRuleOrderReset).toHaveBeenCalledExactlyOnceWith(41, false, expect.any(String)));
});

it('cr10_c14c_the_shooting_order_is_its_own', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockReturnValue(new Promise(() => {}));
  await openSet({ ...ordered, own_final: true, own_shooting: false });
  fireEvent.click(screen.getByRole('button', { name: 'Shooting order' }));
  expect(screen.queryByText('Own order')).not.toBeInTheDocument();
  act(() => drag.cards!({ active: { id: T }, over: { id: 1 } }));
  expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(41, true, [T, 1, 2, 3], expect.any(String));
});

it('cr10_c14d_a_left_out_card_keeps_its_place_and_does_not_drag', async () => {
  vi.mocked(templateRuleShotsOrderSet).mockReturnValue(new Promise(() => {}));
  await openSet(sets);
  expect(screen.queryByRole('button', { name: 'Drag Detail' })).not.toBeInTheDocument();
  act(() => drag.cards!({ active: { id: 2 }, over: { id: 1 } }));
  expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(41, false, [2, 1, T, 3], expect.any(String));
});
