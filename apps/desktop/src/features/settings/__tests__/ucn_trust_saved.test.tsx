import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ResearchSettings, Settings } from '@/services/settings';

vi.mock('@/services/research', () => ({ researchSecretsState: vi.fn(), trustRecords: vi.fn(), addResearchSite: vi.fn(), removeResearchSite: vi.fn(), reorderResearchSites: vi.fn(), resetResearchSettings: vi.fn(), exportResearch: vi.fn() }));
vi.mock('@/services/attributes', () => ({ listDefinitions: vi.fn() }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveResearchSettings: vi.fn(), pickFolder: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn() }));
vi.mock('../CameraSection', () => ({ CameraSection: () => null }));
vi.mock('../StorageSection', () => ({ StorageSection: () => null }));
vi.mock('../PhoneSection', () => ({ PhoneSection: () => null }));
vi.mock('../StockSection', () => ({ StockSection: () => null }));
vi.mock('../PricingSection', () => ({ PricingSection: () => null }));
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => null }));
vi.mock('../WriterSection', () => ({ WriterSection: () => null }));
vi.mock('../SpendingSection', () => ({ SpendingSection: () => null }));
vi.mock('../IllustratorSection', () => ({ IllustratorSection: () => null }));
vi.mock('../TapePage', () => ({ TapePage: () => null }));
vi.mock('../DrawingsFieldPill', () => ({ DrawingsFieldPill: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { ResearchSection } from '../ResearchSection';
import { LegacyPages } from '../LegacyPages';
import { windowClient, qk } from '@/lib/query';
import { listDefinitions } from '@/services/attributes';
import { researchSecretsState, trustRecords, addResearchSite, resetResearchSettings } from '@/services/research';
import { getSettings, saveResearchSettings } from '@/services/settings';
import { listStyles } from '@/services/styles';

const initial = (): ResearchSettings => ({
  source_link_key: '', source_wait_seconds: 120, attribution_keys: [], fill_keys: ['country', 'wood'], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] }, trusted_sites: [], web_search: false, max_pages: 10,
  stages: { observe: { model: '', effort: '', image_long_edge: 1024 } }, max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 45,
  call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' }, trusted_keys: [],
});
const defs = ['country', 'wood'].map(key => ({ integration: 'shopify', key, label: key === 'country' ? 'Country of origin' : 'Wood', core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true }));
const saved = () => windowClient().getQueryData<Settings>(qk.settings())!.research!;
const sw = (key: string) => within(within(screen.getByRole('list', { name: 'Fields that need no approval' })).getAllByRole('listitem').find(row => row.getAttribute('data-trust') === key)!).getByRole('switch', { name: "Doesn't need my approval" });
function open() { return render(<ResearchSection research={saved()} shopDomain={null} />); }
function reopen(view: ReturnType<typeof render>) { view.unmount(); return open(); }
beforeEach(() => {
  windowClient().clear();
  windowClient().setQueryData(qk.settings(), { research: initial() } as Settings);
  vi.mocked(researchSecretsState).mockResolvedValue({ model: false, search: false, reader: false });
  vi.mocked(trustRecords).mockResolvedValue([]);
  vi.mocked(listDefinitions).mockResolvedValue(defs as never);
  vi.mocked(saveResearchSettings).mockImplementation(async value => value);
  vi.mocked(listStyles).mockResolvedValue({ user: [], built_in: [] });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); windowClient().clear(); });

it('ucn_c1a_first_switch_stays_after_reopen', async () => {
  windowClient().clear();
  vi.mocked(getSettings).mockResolvedValue({
    research: initial(), integration: null, document_id: null, default_document_id: '/tmp/doc',
    preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
    output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
    effective_preview_delay_s: 15, theme: 'light', sku_prefix: null,
    camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  } as Settings);
  let view = render(<LegacyPages section="research" />);
  await screen.findByRole('list', { name: 'Fields that need no approval' });
  fireEvent.click(sw('country'));
  await waitFor(() => expect(saved().trusted_keys).toEqual(['country']));
  view.unmount();
  view = render(<LegacyPages section="research" />);
  await screen.findByRole('list', { name: 'Fields that need no approval' });
  expect(sw('country')).toBeChecked(); expect(sw('wood')).not.toBeChecked(); view.unmount();
  expect(getSettings).toHaveBeenCalledTimes(1);
});
it('ucn_c1b_second_switch_keeps_first', async () => {
  open(); fireEvent.click(sw('country')); await waitFor(() => expect(saved().trusted_keys).toEqual(['country']));
  fireEvent.click(sw('wood')); await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(2));
  expect(new Set(vi.mocked(saveResearchSettings).mock.calls[1][0].trusted_keys)).toEqual(new Set(['country', 'wood']));
});
it('ucn_c2a_save_keeps_switch_and_amount', async () => {
  let view = open(); fireEvent.click(sw('country')); await waitFor(() => expect(saved().trusted_keys).toEqual(['country']));
  fireEvent.change(screen.getByLabelText('Per run (USD)'), { target: { value: '0.75' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save research settings' }));
  await waitFor(() => expect(saved().max_cost_per_run).toBe('0.75'));
  expect(vi.mocked(saveResearchSettings).mock.lastCall?.[0].trusted_keys).toEqual(['country']);
  view = reopen(view); expect(screen.getByLabelText('Per run (USD)')).toHaveValue('0.75'); expect(sw('country')).toBeChecked(); view.unmount();
});
it('ucn_c2b_site_answer_is_kept_for_next_switch', async () => {
  vi.mocked(addResearchSite).mockResolvedValue(['pamono.com']);
  let view = open(); fireEvent.change(screen.getByLabelText('Add a trusted site'), { target: { value: 'pamono.com' } });
  fireEvent.click(screen.getByRole('button', { name: 'Add site' }));
  await waitFor(() => expect(saved().trusted_sites).toEqual(['pamono.com']));
  view = reopen(view); expect(screen.getByText('pamono.com')).toBeInTheDocument();
  fireEvent.click(sw('country'));
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalled());
  expect(vi.mocked(saveResearchSettings).mock.lastCall?.[0].trusted_sites).toEqual(['pamono.com']); view.unmount();
});
it('ucn_c2c_reset_answer_is_kept', async () => {
  vi.mocked(resetResearchSettings).mockResolvedValue(JSON.stringify({ ...initial(), record_days: 30 }));
  let view = open(); fireEvent.click(screen.getByRole('button', { name: 'Reset research settings to defaults' }));
  fireEvent.click(screen.getByRole('button', { name: 'Confirm reset' }));
  await waitFor(() => expect(saved().record_days).toBe(30));
  view = reopen(view); expect(screen.getByLabelText('Keep research records (days)')).toHaveValue(30); view.unmount();
});
it('ucn_c3a_refusal_restores_switch_and_says_why_beside_it', async () => {
  vi.mocked(saveResearchSettings).mockRejectedValueOnce({ code: 'invalid_value', message: 'record_days must be at least 2' });
  let view = open(); fireEvent.click(sw('country'));
  await waitFor(() => expect(document.querySelector('[data-trust-error]')).toHaveTextContent('record_days must be at least 2'));
  expect(sw('country')).not.toBeChecked();
  expect(document.querySelector('[data-trust-error]')?.previousElementSibling?.querySelector('[aria-label="Fields that need no approval"]')).toBeInTheDocument();
  view = reopen(view); expect(sw('country')).not.toBeChecked(); view.unmount();
});
it('ucn_c3b_saves_wait_and_second_contains_both', async () => {
  let release!: (value: ResearchSettings) => void;
  vi.mocked(saveResearchSettings).mockImplementationOnce(() => new Promise(resolve => { release = resolve; }));
  let view = open(); fireEvent.click(sw('country'));
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(1));
  fireEvent.click(sw('wood')); expect(saveResearchSettings).toHaveBeenCalledTimes(1);
  release(vi.mocked(saveResearchSettings).mock.calls[0][0]);
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(2));
  expect(new Set(vi.mocked(saveResearchSettings).mock.calls[1][0].trusted_keys)).toEqual(new Set(['country', 'wood']));
  await waitFor(() => expect(new Set(saved().trusted_keys)).toEqual(new Set(['country', 'wood'])));
  view = reopen(view); expect(sw('country')).toBeChecked(); expect(sw('wood')).toBeChecked(); view.unmount();
});
