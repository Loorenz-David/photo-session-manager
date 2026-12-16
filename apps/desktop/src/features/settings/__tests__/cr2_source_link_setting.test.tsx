import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { chooseValue, optionsOf } from '@/test/select';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ResearchSettings } from '@/services/settings';
import type { Definition } from '@/services/attributes';
vi.mock('@/services/research', () => ({ researchSecretsState: vi.fn(async () => ({ model: false, search: false, reader: false })), setResearchSecrets: vi.fn(), addResearchSite: vi.fn(), removeResearchSite: vi.fn(), reorderResearchSites: vi.fn(), resetResearchSettings: vi.fn(), exportResearch: vi.fn() }));
vi.mock('@/services/attributes', () => ({ listDefinitions: vi.fn(async () => []) }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn() }));
vi.mock('@/services/settings', () => ({ saveResearchSettings: vi.fn(async value => value), pickFolder: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
import { ResearchSection } from '../ResearchSection';
import { listDefinitions } from '@/services/attributes';
import { saveResearchSettings } from '@/services/settings';

const research: ResearchSettings = { source_link_key: '', source_wait_seconds: 120, attribution_keys: [], fill_keys: [], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] }, trusted_sites: [], web_search: false, max_pages: 10, stages: {}, max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 30, call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' }, trusted_keys: [] };
const field = (key: string, label: string, core_type = 'text', writable = true, integration = 'shopify'): Definition => ({ integration, key, label, core_type, choices: [], validations: '{}', group: 'details', description: null, writable });
beforeEach(() => vi.mocked(listDefinitions).mockResolvedValue([field('custom.src_text', 'Src text'), field('custom.src_url', 'Src url', 'url'), field('custom.sources', 'Sources', 'tags'), field('custom.style', 'Style', 'choice'), field('custom.notes', 'Notes', 'textarea'), field('custom.locked', 'Locked', 'url', false), field('product.title', 'Title', 'text', true, 'core')]));
afterEach(() => { cleanup(); vi.clearAllMocks(); });
it('cr2_c11a_source_field_offers_only_writable_shop_text_url_and_list', async () => {
  render(<ResearchSection research={research} shopDomain="shop.myshopify.com" />);
  await waitFor(() => expect(screen.getByRole('combobox', { name: 'Source link field' })).toBeInTheDocument());
  const select = screen.getByRole('combobox', { name: 'Source link field' });
  expect(select).toBeInTheDocument();
  expect(await optionsOf(select)).toEqual(['None', 'Src text (custom.src_text)', 'Src url (custom.src_url)', 'Sources (custom.sources)']);
  await chooseValue(select, 'custom.sources');
  expect(select).toHaveTextContent('Sources (custom.sources)');
});
it('cr2_c11b_choice_saves_the_source_key', async () => {
  render(<ResearchSection research={research} shopDomain="shop.myshopify.com" />);
  await chooseValue(screen.getByRole('combobox', { name: 'Source link field' }), 'custom.sources');
  screen.getByRole('button', { name: 'Save research settings' }).click();
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledWith(expect.objectContaining({ source_link_key: 'custom.sources' })));
});
it('cr2_c11b_none_saves_an_empty_key', async () => {
  render(<ResearchSection research={{ ...research, source_link_key: 'custom.sources' }} shopDomain="shop.myshopify.com" />);
  await chooseValue(screen.getByRole('combobox', { name: 'Source link field' }), '');
  screen.getByRole('button', { name: 'Save research settings' }).click();
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledWith(expect.objectContaining({ source_link_key: '' })));
});
it('cr2_c11c_no_shop_explains_field_cannot_be_chosen', () => {
  render(<ResearchSection research={research} shopDomain={null} />);
  expect(screen.queryByRole('combobox', { name: 'Source link field' })).toBeNull();
  expect(screen.getAllByText('Connect a shop to choose fields').length).toBeGreaterThan(0);
});
