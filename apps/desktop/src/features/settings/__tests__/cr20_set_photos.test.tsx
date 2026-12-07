import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, pickExampleFiles, type Template } from '@/services/templates';
import {
  templateRuleFields, templateRulesList, templateRuleTypeExampleReset, templateRuleTypeExampleSet, templateRuleTypeLabelSet,
  type Rule, type RuleShot,
} from '@/services/templateRules';

// CR20·U2 — a set's own photo, name and description on a type card (corrections master plan §5 OP5, RE4 v12, §6 v12;
// book 10G §15 (1), (2)): rows CR20·C10(a)–(d). Fixture: template "Armchairs" with Front (1) and Back (2), and the set
// "Sets" (41).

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
  templateRuleOrderReset: vi.fn(), templateRuleTypeExampleSet: vi.fn(), templateRuleTypeExampleReset: vi.fn(),
  templateRuleTypeLabelSet: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const S = 41;
const BACK = 2;
const presets = () => ({ split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } });
const c = (id: number, name: string, description: string | null = null) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description,
});
const t = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front'), c(BACK, 'Back', 'Stand behind')] });
const shot = (container: ReturnType<typeof c>, own: Partial<RuleShot> = {}): RuleShot => ({
  container, mark: 'template', final_index: container.id, shoot_index: container.id,
  own_example: false, own_name: null, own_description: null, ...own,
});
const sets = (back: RuleShot = shot(c(BACK, 'Back', 'Stand behind'))): Rule => ({
  id: S, position: 1, name: 'Sets', display_name: 'Sets', sentence: 'Armchairs where Extensions is 2', usable: true,
  own_final: false, own_shooting: false,
  conditions: [{ key: 'custom.extensions', label: 'Extensions', kind: 'integer', test: 'is', values: ['2'], unit: null, state: 'ready', stale_values: [] }],
  shots: [shot(c(1, 'Front')), back],
});
/** Back with the set's own photo: Changed. */
const ownPhoto = () => sets(shot({ ...c(BACK, 'Back', 'Stand behind'), example_file: 'own.jpg', example_path: '/tmp/own.jpg' },
  { mark: 'changed', own_example: true }));

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockResolvedValue([sets()]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openTemplate() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByRole('button', { name: '+ Set' });
}
async function openSets() {
  await openTemplate();
  fireEvent.click(screen.getByRole('button', { name: 'Choose set' }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name: 'Sets' }));
  await screen.findByTestId('set-line');
}
const card = (id: number) => screen.getByTestId(`template-card-${id}`);

it('cr20_c10a_replace_photo_on_a_type_card_in_a_set_gives_the_set_its_own', async () => {
  vi.mocked(pickExampleFiles).mockResolvedValue(['/tmp/own.jpg']);
  vi.mocked(templateRuleTypeExampleSet).mockResolvedValue([ownPhoto()]);
  await openSets();
  fireEvent.click(within(card(BACK)).getByRole('button', { name: 'Replace photo, Back' }));
  await waitFor(() => expect(templateRuleTypeExampleSet).toHaveBeenCalledExactlyOnceWith(S, BACK, '/tmp/own.jpg'));
  await waitFor(() => expect(within(card(BACK)).getByText('Changed')).toBeInTheDocument());
  expect(within(card(BACK)).getByRole('button', { name: "Use the Original's photo" })).toBeInTheDocument();
});

it('cr20_c10b_use_the_originals_photo_resets_and_shows_only_with_an_own_photo', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([ownPhoto()]);
  vi.mocked(templateRuleTypeExampleReset).mockResolvedValue([sets()]);
  await openSets();
  fireEvent.click(within(card(BACK)).getByRole('button', { name: "Use the Original's photo" }));
  await waitFor(() => expect(templateRuleTypeExampleReset).toHaveBeenCalledExactlyOnceWith(S, BACK, expect.any(String)));
  await waitFor(() => expect(within(card(BACK)).queryByRole('button', { name: "Use the Original's photo" })).not.toBeInTheDocument());
  expect(within(card(1)).queryByRole('button', { name: "Use the Original's photo" })).not.toBeInTheDocument();
});

it('cr20_c10c_the_name_in_a_set_is_the_sets_own_over_the_originals', async () => {
  vi.mocked(templateRuleTypeLabelSet).mockResolvedValue([sets()]);
  await openSets();
  const name = within(card(BACK)).getByRole('textbox', { name: 'Name of container 2' });
  expect(name).toHaveAttribute('placeholder', 'Back');
  expect(name).toHaveValue('');
  fireEvent.change(name, { target: { value: 'Back, low' } });
  fireEvent.keyDown(name, { key: 'Escape' });
  expect(name).toHaveValue('');
  expect(templateRuleTypeLabelSet).not.toHaveBeenCalled();
  fireEvent.change(name, { target: { value: 'Back, low' } });
  fireEvent.blur(name);
  await waitFor(() => expect(templateRuleTypeLabelSet).toHaveBeenCalledExactlyOnceWith(S, BACK, 'Back, low', '', expect.any(String)));
});

it('cr20_c10d_the_add_tile_names_the_set', async () => {
  await openSets();
  expect(screen.getByRole('button', { name: /Add shot to Sets/ })).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Show the Original' }));
  await waitFor(() => expect(screen.getByRole('button', { name: /Add container/ })).toBeInTheDocument());
  expect(screen.queryByRole('button', { name: /Add shot to/ })).not.toBeInTheDocument();
});
