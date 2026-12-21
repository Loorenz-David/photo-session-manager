/**
 * NE11·C7 (`plans/NE11_looks_settings.md`; `10M` MC-ND9 §1; book `10K` ND15): the Look select of a template shot in
 * Settings › Shooting templates, on the Original's shot and on a set's change of a type shot ("Unchanged" or a look).
 * The template, rule and looks services are mocked.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(), setShotLook: vi.fn(), setRuleShotLook: vi.fn(), setAddedShotLook: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/looks', () => ({ looksList: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

import { getTemplate, listTemplates, setPresets, setRuleShotLook, setShotLook, type Template } from '@/services/templates';
import { templateRuleFields, templateRuleShotSet, templateRulesList, type Rule } from '@/services/templateRules';
import { looksList, type LookView } from '@/services/looks';
import { chooseValue, optionsOf } from '@/test/select';
import { TemplatesSection } from '../TemplatesSection';

const MAIN = 7;
const B = 9;
const lookView = (id: number, name: string): LookView => ({
  id, name, revision: { rev: 1, global: {}, subject: {}, background: {} }, matched: 'none', where_used: { places: [], photos: 0 }, reference_photo_id: null,
});
const presets = (look?: number) => ({ split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 }, ...(look === undefined ? {} : { look }) });
const c = (id: number, name: string, final_no = id, shoot_no = id, look?: number) => ({
  id, final_no, shoot_no, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(look), name, description: null as string | null,
});
const template = (frontLook?: number): Template => ({ id: 8, item_type: 'Table', containers: [c(1, 'Front', 1, 1, frontLook), c(2, 'Side')] });
/** A set whose Side shot has its own look (`MAIN`), or follows the Original's (none). */
const rule = (sideLook?: number): Rule => ({
  id: 41, position: 1, name: null, display_name: 'Extensions is 2', sentence: 'Table where Extensions is 2', usable: true, own_final: false, own_shooting: false,
  conditions: [{ key: 'custom.extensions', label: 'Extensions', kind: 'integer', test: 'is', values: ['2'], unit: null, state: 'ready', stale_values: [] }],
  shots: [
    { container: c(1, 'Front', 1, 1), mark: 'template', final_index: 1, shoot_index: 1, own_example: false, own_name: null, own_description: null },
    { container: c(2, 'Side', 2, 2, sideLook), mark: sideLook === undefined ? 'template' : 'changed', final_index: 2, shoot_index: 2, own_example: false, own_name: null, own_description: null },
  ],
});

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(template());
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockResolvedValue([rule(MAIN)]);
  vi.mocked(looksList).mockResolvedValue([lookView(MAIN, 'Main shot'), lookView(B, 'Detail')]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openTable() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Table' } });
  await screen.findByRole('button', { name: '+ Set' });
}
const card = (id: number) => screen.getByTestId(`template-card-${id}`);

it('ne11_c7a_a_shots_look_and_a_sets_change_of_it', async () => {
  vi.mocked(setShotLook).mockResolvedValue(template(B));
  vi.mocked(setRuleShotLook).mockResolvedValueOnce([rule()]).mockResolvedValueOnce([rule(B)]);
  await openTable();
  // The Original's shot: the select offers Settings' main look first, then the looks.
  const front = within(card(1)).getByRole('combobox', { name: 'Look container 1' });
  await waitFor(async () => expect(await optionsOf(front)).toEqual(["Settings' main look", 'Main shot', 'Detail']));
  await chooseValue(front, String(B));
  await waitFor(() => expect(setShotLook).toHaveBeenCalledExactlyOnceWith(1, B, expect.any(String)));
  expect(setPresets).not.toHaveBeenCalled();

  // The set's change of the Side shot: Unchanged (no look of its own), then look B.
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Extensions is 2' }));
  await screen.findByTestId('set-line');
  const side = () => within(card(2)).getByRole('combobox', { name: 'Look container 2' });
  expect(await optionsOf(side())).toEqual(['Unchanged', "Settings' main look", 'Main shot', 'Detail']);
  await chooseValue(side(), 'unchanged');
  await waitFor(() => expect(setRuleShotLook).toHaveBeenCalledTimes(1));
  expect(setRuleShotLook).toHaveBeenLastCalledWith(41, 2, true, null, expect.any(String));
  await chooseValue(side(), String(B));
  await waitFor(() => expect(setRuleShotLook).toHaveBeenCalledTimes(2));
  expect(setRuleShotLook).toHaveBeenLastCalledWith(41, 2, false, B, expect.any(String));
  expect(templateRuleShotSet).not.toHaveBeenCalled();
});
