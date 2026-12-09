import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Settings } from '@/services/settings';

vi.mock('@/services/illustrations', () => ({
  illustratorSettingsGet: vi.fn(), illustratorSettingsSave: vi.fn(), illustratorExamples: vi.fn(), illustratorExampleAdd: vi.fn(), pickStyleExample: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/templates', () => ({ listTemplates: vi.fn().mockResolvedValue([]), getTemplate: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('../StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../PhoneSection', () => ({ PhoneSection: () => <h2>Phone</h2> }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('../WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('../DimensionsSection', () => ({ OldViewsPage: () => <h2>Dimensions</h2> }));
vi.mock('../dimensions/MeasurementsPage', () => ({ MeasurementsPage: () => <h2>Measurements</h2> }));
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2> }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { toast } from 'sonner';
import { illustratorExampleAdd, illustratorExamples, illustratorSettingsGet, illustratorSettingsSave, pickStyleExample } from '@/services/illustrations';
import { getSettings, saveSettings } from '@/services/settings';
import { chooseValue } from '@/test/select';
import { IllustratorSection, type IllustratorSettings } from '../IllustratorSection';
import { SettingsPage } from '../SettingsPage';
import { forgetViews } from '@/lib/instant/changes';

const SHIPPED = 'Redraw only the furniture piece in this photo as a clean, minimalist technical product illustration.';
const slot = (patch: Partial<IllustratorSettings> = {}): IllustratorSettings => ({
  auto: true, needs_approval: true, max_corrections: 5,
  export: { shape: '1:1' },
  style: { instruction: SHIPPED, examples: [] },
  models: { style: { model: 'gpt-image-2', quality: 'medium' }, check: { model: 'gpt-5.4-mini', effort: 'low' }, spots: { model: 'gpt-5.4-mini', effort: 'low' } },
  prices: [{ provider: 'openai', model: 'gpt-image-2', unit: 'image', usd_per_million: null, fallback_call_usd: '0.04' }],
  ...patch,
});
/** The engine's slot: a patch's top-level fields replace the stored ones; a style without an instruction reads the shipped text. */
let stored: IllustratorSettings;
const shown: Settings = {
  default_shape: '1:1', master_recipe: 'PSM Master',
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 }, document_id: '/tmp/session', effective_document_id: '/tmp/session', default_document_id: '/tmp/session',
  preview_recipe: 'PSM Preview', output_format: { long_edge: 2048, quality: 90 }, style_name: 'PSM House', export_folder: '/tmp/out', preview_delay_s: 15, effective_preview_delay_s: 15,
  theme: 'light', sku_prefix: null, research: {},
  integration: { kind: 'shopify', shop_domain: 'shop.myshopify.com', api_version: '2026-10', client_id: 'client-id', client_secret: '••••1234', condition_photos_key: 'custom.damage_report', dimension_illustrations_key: '' },
} as Settings;

beforeEach(() => {
  stored = slot();
  vi.mocked(illustratorSettingsGet).mockImplementation(async () => stored);
  vi.mocked(illustratorSettingsSave).mockImplementation(async patch => {
    const next = { ...stored, ...patch } as IllustratorSettings;
    next.style = { instruction: SHIPPED, examples: [], ...(next.style as Partial<IllustratorSettings['style']>) };
    stored = next;
    return stored;
  });
  vi.mocked(illustratorExamples).mockImplementation(async () => stored.style.examples.map(sha => ({ sha, path: `/data/dimension_guide/examples/${sha}.png` })));
  vi.mocked(getSettings).mockResolvedValue(shown);
  vi.mocked(saveSettings).mockImplementation(async patch => ({ ...shown, integration: { ...shown.integration!, ...patch.integration } }) as Settings);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const open = async () => {
  render(<IllustratorSection active />);
  return screen.findByRole('switch', { name: 'Draw automatically' });
};
const saves = () => vi.mocked(illustratorSettingsSave).mock.calls.map(call => call[0]);

it('id3_c12a_illustrator_listed_after_writer_and_hidden_without_research', async () => {
  const page = render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  const labels = within(screen.getByRole('navigation', { name: 'Settings sections' })).getAllByRole('button').map(button => button.textContent);
  expect(labels).toContain('Illustrator');
  expect(labels.indexOf('Illustrator')).toBeGreaterThan(labels.indexOf('Writer'));
  page.unmount();
  // CR30 (re-derived): the settings are the window's kept answer; another app's settings need a fresh window (a reload).
  forgetViews();

  vi.mocked(getSettings).mockResolvedValue({ ...shown, research: undefined } as Settings);
  render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  const nav = within(screen.getByRole('navigation', { name: 'Settings sections' }));
  expect(nav.queryByRole('button', { name: 'Illustrator' })).toBeNull();
  expect(nav.queryByRole('button', { name: 'Research' })).toBeNull();
});

it('id3_c12b_toggles_save_their_own_field', async () => {
  const auto = await open();
  expect(auto).toHaveAttribute('aria-checked', 'true');
  fireEvent.click(auto);
  await waitFor(() => expect(auto).toHaveAttribute('aria-checked', 'false'));
  const approve = screen.getByRole('switch', { name: 'Approve before publishing' });
  fireEvent.click(approve);
  await waitFor(() => expect(approve).toHaveAttribute('aria-checked', 'false'));
  expect(saves()).toEqual([{ auto: false }, { needs_approval: false }]);
});

it('id3_c12c_corrections_saved_and_the_server_refusal_shown', async () => {
  await open();
  const field = () => screen.getByRole('spinbutton', { name: 'Corrections per drawing per day' });
  fireEvent.change(field(), { target: { value: '3' } });
  fireEvent.blur(field());
  await waitFor(() => expect(saves()).toEqual([{ max_corrections: 3 }]));
  await waitFor(() => expect(field()).toHaveValue(3));

  vi.mocked(illustratorSettingsSave).mockRejectedValueOnce({ code: 'invalid_value', message: 'invalid_value: max_corrections must be 0–20' });
  fireEvent.change(field(), { target: { value: '25' } });
  fireEvent.blur(field());
  expect(await screen.findByRole('alert')).toHaveTextContent('invalid_value: max_corrections must be 0–20');
  expect(saves()[1]).toEqual({ max_corrections: 25 });
  expect(stored.max_corrections).toBe(3);
});

it('id3_c13a_instruction_saved_on_leaving_the_field_and_reset_restores_the_shipped_text', async () => {
  stored = slot({ style: { instruction: SHIPPED, examples: ['aaa'] } });
  await open();
  const field = () => screen.getByRole('textbox', { name: 'House style instruction' });
  expect(field()).toHaveValue(SHIPPED);
  fireEvent.change(field(), { target: { value: 'Thick blue lines.' } });
  expect(illustratorSettingsSave).not.toHaveBeenCalled();
  fireEvent.blur(field());
  // The slot replaces `style` whole, so the examples travel with the instruction.
  await waitFor(() => expect(saves()).toEqual([{ style: { instruction: 'Thick blue lines.', examples: ['aaa'] } }]));
  await waitFor(() => expect(field()).toHaveValue('Thick blue lines.'));

  fireEvent.click(screen.getByRole('button', { name: 'Reset' }));
  await waitFor(() => expect(field()).toHaveValue(SHIPPED));
  expect(stored.style).toEqual({ instruction: SHIPPED, examples: ['aaa'] });
});

it('id3_c13b_example_added_with_its_thumbnail_and_no_fourth', async () => {
  vi.mocked(pickStyleExample).mockResolvedValue('/Users/me/Desktop/look.png');
  vi.mocked(illustratorExampleAdd).mockResolvedValue('abc123');
  await open();
  const group = within(screen.getByRole('group', { name: 'Example drawings' }));
  fireEvent.click(group.getByRole('button', { name: '＋ Example' }));
  expect(await group.findByRole('img', { name: 'Example 1' })).toHaveAttribute('src', 'asset:///data/dimension_guide/examples/abc123.png');
  expect(illustratorExampleAdd).toHaveBeenCalledWith('/Users/me/Desktop/look.png');
  expect(saves()).toEqual([{ style: { instruction: SHIPPED, examples: ['abc123'] } }]);
  expect(group.getByRole('button', { name: '＋ Example' })).toBeEnabled();
  cleanup();
  // CR30 (re-derived): the illustrator settings are the window's kept answer; other stored settings need a fresh window.
  forgetViews();

  stored = slot({ style: { instruction: SHIPPED, examples: ['a1', 'b2', 'c3'] } });
  await open();
  const full = within(screen.getByRole('group', { name: 'Example drawings' }));
  expect(await full.findAllByRole('img')).toHaveLength(3);
  expect(full.getByRole('button', { name: '＋ Example' })).toBeDisabled();
});

it('id3_c13c_example_removed', async () => {
  stored = slot({ style: { instruction: SHIPPED, examples: ['a1', 'b2'] } });
  await open();
  const group = within(screen.getByRole('group', { name: 'Example drawings' }));
  await group.findByRole('img', { name: 'Example 2' });
  fireEvent.click(group.getByRole('button', { name: 'Remove example 1' }));
  await waitFor(() => expect(saves()).toEqual([{ style: { instruction: SHIPPED, examples: ['b2'] } }]));
  await waitFor(() => expect(group.getAllByRole('img')).toHaveLength(1));
  expect(group.getByRole('img', { name: 'Example 1' })).toHaveAttribute('src', 'asset:///data/dimension_guide/examples/b2.png');
});

it('id3_c14a_numbers_are_centimetres_with_no_control', async () => {
  await open();
  const row = screen.getByText('Numbers').closest('.illustrator-row') as HTMLElement;
  expect(within(row).getByText('cm')).toBeInTheDocument();
  expect(within(row).getByText('Centimetres, plain number — "120 cm".')).toBeInTheDocument();
  expect(row.querySelector('input, select, textarea, button')).toBeNull();
});

it('id3_c14b_models_and_prices_editable', async () => {
  await open();
  expect(screen.queryByRole('group', { name: 'Models' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Edit' }));
  const models = within(screen.getByRole('group', { name: 'Models' }));
  expect(models.getByLabelText('Style model')).toHaveValue('gpt-image-2');
  expect(models.getByLabelText('Style quality')).toHaveTextContent('medium');
  expect(models.getByLabelText('Check model')).toHaveValue('gpt-5.4-mini');
  expect(models.getByLabelText('Check effort')).toHaveValue('low');
  expect(models.getByLabelText('Spots model')).toHaveValue('gpt-5.4-mini');
  expect(models.getByLabelText('Spots effort')).toHaveValue('low');
  expect(models.getByLabelText('Price 1 model')).toHaveValue('gpt-image-2');
  expect(models.getByLabelText('Price 1 USD per call')).toHaveValue('0.04');

  await chooseValue(models.getByLabelText('Style quality'), 'high');
  fireEvent.change(models.getByLabelText('Spots effort'), { target: { value: 'medium' } });
  fireEvent.change(models.getByLabelText('Price 1 USD per call'), { target: { value: '0.17' } });
  fireEvent.click(models.getByRole('button', { name: 'Add price row' }));
  fireEvent.change(models.getByLabelText('Price 2 provider'), { target: { value: 'openai' } });
  fireEvent.change(models.getByLabelText('Price 2 model'), { target: { value: 'gpt-image-2-mini' } });
  fireEvent.click(models.getByRole('button', { name: 'Save models' }));
  await waitFor(() => expect(saves()).toEqual([{
    models: { style: { model: 'gpt-image-2', quality: 'high' }, check: { model: 'gpt-5.4-mini', effort: 'low' }, spots: { model: 'gpt-5.4-mini', effort: 'medium' } },
    prices: [
      { provider: 'openai', model: 'gpt-image-2', unit: 'image', usd_per_million: null, fallback_call_usd: '0.17' },
      { provider: 'openai', model: 'gpt-image-2-mini', unit: null, usd_per_million: null, fallback_call_usd: null },
    ],
  }]));
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Models' })).toBeNull());
});

it('id3_c14c_blank_model_refused_and_nothing_else_changes', async () => {
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Edit' }));
  const models = within(screen.getByRole('group', { name: 'Models' }));
  vi.mocked(illustratorSettingsSave).mockRejectedValueOnce({ code: 'invalid_value', message: 'invalid_value: models.check.model must not be blank' });
  fireEvent.change(models.getByLabelText('Check model'), { target: { value: '' } });
  fireEvent.click(models.getByRole('button', { name: 'Save models' }));
  expect(await models.findByRole('alert')).toHaveTextContent('invalid_value: models.check.model must not be blank');
  // The editor stays open with what was typed; the saved slot and the other fields are as before.
  expect(models.getByLabelText('Check model')).toHaveValue('');
  expect(stored).toEqual(slot());
  expect(screen.getByRole('switch', { name: 'Draw automatically' })).toHaveAttribute('aria-checked', 'true');
  expect(screen.getByRole('spinbutton', { name: 'Corrections per drawing per day' })).toHaveValue(5);
});

const openShopify = async () => {
  render(<SettingsPage />);
  return await screen.findByLabelText('Dimension drawings key') as HTMLInputElement;
};

it('id3_c15a_drawings_key_travels_in_the_integration_patch', async () => {
  const field = await openShopify();
  expect(field).toHaveValue('');
  fireEvent.change(field, { target: { value: 'custom.test_illustration_drawings' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save settings' }));
  await waitFor(() => expect(saveSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveSettings).mock.calls[0][0].integration).toMatchObject({
    condition_photos_key: 'custom.damage_report', dimension_illustrations_key: 'custom.test_illustration_drawings',
  });
  await waitFor(() => expect(field).toHaveValue('custom.test_illustration_drawings'));
});

it('id3_c15b_same_key_as_condition_photos_shows_invalid_value_on_the_field', async () => {
  vi.mocked(saveSettings).mockRejectedValue({ code: 'invalid_value', message: 'invalid_value: dimension_illustrations_key' });
  const field = await openShopify();
  fireEvent.change(field, { target: { value: 'custom.damage_report' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save settings' }));
  const alert = await screen.findByRole('alert');
  expect(alert).toHaveTextContent(/invalid value/i);
  expect(field).toHaveAttribute('aria-invalid', 'true');
  expect(document.getElementById(field.getAttribute('aria-describedby')!)).toContainElement(alert);
  // Not the ports message the same code means elsewhere on this page.
  expect(screen.queryByText(/Ports must be/)).toBeNull();
});

it('id3_c15c_empty_drawings_key_saved_empty', async () => {
  vi.mocked(getSettings).mockResolvedValue({ ...shown, integration: { ...shown.integration!, dimension_illustrations_key: 'custom.old' } } as Settings);
  const field = await openShopify();
  expect(field).toHaveValue('custom.old');
  fireEvent.change(field, { target: { value: '' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save settings' }));
  await waitFor(() => expect(saveSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveSettings).mock.calls[0][0].integration).toMatchObject({ dimension_illustrations_key: '' });
  await waitFor(() => expect(field).toHaveValue(''));
});

it('id3_c16a_engine_missing_shows_the_research_unavailable_message', async () => {
  vi.mocked(illustratorSettingsGet).mockRejectedValue({ code: 'research_unavailable', message: 'research_unavailable' });
  render(<IllustratorSection active />);
  expect(await screen.findByRole('alert')).toHaveTextContent('research_unavailable');
  expect(screen.queryByRole('switch')).toBeNull();
});

it('id3_c16b_slow_load_shows_loading_and_no_defaults', async () => {
  let answer: (value: IllustratorSettings) => void = () => undefined;
  vi.mocked(illustratorSettingsGet).mockReturnValue(new Promise(resolve => { answer = resolve as typeof answer; }));
  render(<IllustratorSection active />);
  expect(screen.getByText('Loading…')).toBeInTheDocument();
  expect(screen.queryByRole('switch')).toBeNull();
  expect(screen.queryByRole('textbox')).toBeNull();
  await act(async () => { answer(slot({ auto: false })); });
  expect(await screen.findByRole('switch', { name: 'Draw automatically' })).toHaveAttribute('aria-checked', 'false');
  expect(screen.queryByText('Loading…')).toBeNull();
});

it('id3_c16c_refused_save_puts_the_field_back_and_says_so', async () => {
  const auto = await open();
  vi.mocked(illustratorSettingsSave).mockRejectedValue({ code: 'storage', message: 'disk full' });
  fireEvent.click(auto);
  await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Not saved: disk full'));
  expect(auto).toHaveAttribute('aria-checked', 'true');

  const field = () => screen.getByRole('textbox', { name: 'House style instruction' });
  fireEvent.change(field(), { target: { value: 'Something else' } });
  fireEvent.blur(field());
  await waitFor(() => expect(toast.error).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(field()).toHaveValue(SHIPPED));
});
