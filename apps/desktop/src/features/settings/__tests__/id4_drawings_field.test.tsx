import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Settings } from '@/services/settings';
import type { DrawingsFieldStatusDto } from '@/services/bindings';

vi.mock('@/services/bindings', async importOriginal => {
  const original = await importOriginal<typeof import('@/services/bindings')>();
  return { ...original, commands: { ...original.commands, dimensionDrawingsFieldStatus: vi.fn() } };
});
vi.mock('@/services/illustrations', () => ({
  illustratorSettingsGet: vi.fn().mockResolvedValue(null), illustratorSettingsSave: vi.fn(), illustratorExamples: vi.fn().mockResolvedValue([]),
  illustratorExampleAdd: vi.fn(), pickStyleExample: vi.fn(), illustrationUrl: (path: string) => `asset://${path}`,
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
vi.mock('../IllustratorSection', () => ({ IllustratorSection: () => <h2>Illustrator</h2> }));
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2> }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { commands } from '@/services/bindings';
import { getSettings } from '@/services/settings';
import { SettingsPage } from '../SettingsPage';

const KEY = 'custom.test_illustration_drawings';
const shown = (key: string): Settings => ({
  default_shape: '1:1', master_recipe: 'PSM Master',
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 }, document_id: '/tmp/session', effective_document_id: '/tmp/session', default_document_id: '/tmp/session',
  preview_recipe: 'PSM Preview', output_format: { long_edge: 2048, quality: 90 }, style_name: 'PSM House', export_folder: '/tmp/out', preview_delay_s: 15, effective_preview_delay_s: 15,
  theme: 'light', sku_prefix: null, research: {},
  integration: { kind: 'shopify', shop_domain: 'shop.myshopify.com', api_version: '2026-10', client_id: 'client-id', client_secret: '••••1234', condition_photos_key: 'custom.damage_report', dimension_illustrations_key: key },
} as Settings);

const answer = (status: DrawingsFieldStatusDto) =>
  vi.mocked(commands.dimensionDrawingsFieldStatus).mockResolvedValue({ status: 'ok', data: status });

beforeEach(() => {
  vi.mocked(getSettings).mockResolvedValue(shown(KEY));
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

/** The drawings key's row in Settings → Shopify, once the status was read. */
async function drawingsRow() {
  const field = await screen.findByLabelText('Dimension drawings key');
  await waitFor(() => expect(commands.dimensionDrawingsFieldStatus).toHaveBeenCalled());
  return field.closest('div.flex-col') as HTMLElement;
}

it.each([
  ['found', 'Found'],
  ['missing', 'Not found in the shop'],
  ['not_file_list', 'Not a file list'],
] as [DrawingsFieldStatusDto, string][])('id4_c4b_status_%s_shows_its_pill', async (status, text) => {
  answer(status);
  render(<SettingsPage />);
  const row = await drawingsRow();
  const pill = await waitFor(() => {
    const element = row.querySelector('[data-drawings-field-status]');
    expect(element).not.toBeNull();
    return element as HTMLElement;
  });
  expect(pill).toHaveTextContent(new RegExp(`^${text}$`));
  expect(pill).toHaveAttribute('data-drawings-field-status', status);
});

it('id4_c4b_status_unset_shows_no_pill', async () => {
  vi.mocked(getSettings).mockResolvedValue(shown(''));
  answer('unset');
  render(<SettingsPage />);
  const row = await drawingsRow();
  await waitFor(() => expect(vi.mocked(commands.dimensionDrawingsFieldStatus).mock.results[0]?.value).resolves.toBeDefined());
  expect(row.querySelector('[data-drawings-field-status]')).toBeNull();
  for (const text of ['Found', 'Not found in the shop', 'Not a file list']) expect(screen.queryByText(text)).toBeNull();
});
