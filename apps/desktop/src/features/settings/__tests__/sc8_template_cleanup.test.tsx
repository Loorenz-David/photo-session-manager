/**
 * SC8·C6(a), C6(b) (`plans/SC8_studio_set_page.md`; book `10L` §Domain model, `10M` MC-SR13 §1): a template shot's
 * Clean-up group in Settings › Shooting templates — Remove rollers off and a left margin of 20 % saved as the shot's
 * clean-up; a margin above 50 % refused in the field and not sent. The template, rule and looks services are mocked.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(), setShotLook: vi.fn(), setRuleShotLook: vi.fn(), setAddedShotLook: vi.fn(),
  setShotCleanup: vi.fn(), setRuleShotCleanup: vi.fn(), setAddedShotCleanup: vi.fn(),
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

import { getTemplate, listTemplates, setPresets, setShotCleanup, type CleanupPreset, type Template } from '@/services/templates';
import { templateRuleFields, templateRulesList } from '@/services/templateRules';
import { looksList } from '@/services/looks';
import { TemplatesSection } from '../TemplatesSection';

const presets = (cleanup?: CleanupPreset) => ({ split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 }, ...(cleanup ? { cleanup: { ...cleanup, margins: cleanup.margins ?? null } } : {}) });
const c = (id: number, name: string, cleanup?: CleanupPreset) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(cleanup), name, description: null as string | null,
});
const template = (frontCleanup?: CleanupPreset): Template => ({ id: 8, item_type: 'Table', containers: [c(1, 'Front', frontCleanup), c(2, 'Side')] });

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(template());
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockResolvedValue([]);
  vi.mocked(looksList).mockResolvedValue([]);
  // The service answers the template with the shot's clean-up saved.
  vi.mocked(setShotCleanup).mockImplementation(async (_id, cleanup) => template(cleanup ?? undefined));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openTable() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Table' } });
  await screen.findByTestId('template-card-1');
}
const group = () => within(screen.getByTestId('template-card-1')).getByRole('group', { name: 'Clean-up container 1' });

it('sc8_c6a_remove_rollers_off_and_left_margin_20_saved', async () => {
  await openTable();
  const rollers = within(group()).getByRole('switch', { name: 'Remove rollers' });
  expect(rollers).toHaveAttribute('aria-checked', 'true');
  expect(within(group()).getByRole('switch', { name: 'Replace what is outside the set' })).toHaveAttribute('aria-checked', 'true');
  fireEvent.click(rollers);
  await waitFor(() => expect(setShotCleanup).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(within(group()).getByRole('switch', { name: 'Remove rollers' })).toHaveAttribute('aria-checked', 'false'));
  const left = within(group()).getByRole('spinbutton', { name: 'Left margin container 1' });
  fireEvent.change(left, { target: { value: '20' } });
  fireEvent.blur(left);
  await waitFor(() => expect(setShotCleanup).toHaveBeenCalledTimes(2));
  expect(setShotCleanup).toHaveBeenLastCalledWith(1, { rollers: false, set_extension: true, margins: { left: 0.2 } }, expect.any(String));
  expect(setPresets).not.toHaveBeenCalled();
});

it('sc8_c6b_a_margin_above_50_is_refused_in_the_field', async () => {
  await openTable();
  const left = within(group()).getByRole('spinbutton', { name: 'Left margin container 1' });
  fireEvent.change(left, { target: { value: '60' } });
  fireEvent.blur(left);
  expect(await within(group()).findByRole('alert')).toHaveTextContent('At most 50 %');
  fireEvent.keyDown(left, { key: 'Enter' });
  expect(setShotCleanup).not.toHaveBeenCalled();
});
