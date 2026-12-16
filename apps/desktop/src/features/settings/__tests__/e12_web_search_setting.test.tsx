import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ResearchSettings } from '@/services/settings';

vi.mock('@/services/research', () => ({
  researchSecretsState: vi.fn(), setResearchSecrets: vi.fn(), addResearchSite: vi.fn(),
  removeResearchSite: vi.fn(), reorderResearchSites: vi.fn(), resetResearchSettings: vi.fn(), exportResearch: vi.fn(),
}));
vi.mock('@/services/attributes', () => ({ listDefinitions: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn() }));
vi.mock('@/services/settings', () => ({ saveResearchSettings: vi.fn(), pickFolder: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { ResearchSection } from '@/features/settings/ResearchSection';
import { listDefinitions } from '@/services/attributes';
import { researchSecretsState } from '@/services/research';
import { saveResearchSettings } from '@/services/settings';

const setting = (extra: Partial<ResearchSettings> = {}): ResearchSettings => ({
  source_link_key: '', source_wait_seconds: 120, attribution_keys: [], fill_keys: [], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] },
  trusted_sites: [], web_search: false, max_pages: 10, stages: { observe: { model: '', effort: '', image_long_edge: 1024 } },
  max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 30,
  call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' }, trusted_keys: [], ...extra,
});
const webSearch = () => screen.getByRole('checkbox', { name: 'Search the web automatically' });
const save = () => fireEvent.click(screen.getByRole('button', { name: 'Save research settings' }));

beforeEach(() => {
  vi.mocked(researchSecretsState).mockResolvedValue({ model: false, search: false, reader: false });
  vi.mocked(listDefinitions).mockResolvedValue([]);
  vi.mocked(saveResearchSettings).mockImplementation(async value => value);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('e12_c1a_the_web_search_switch_shows_and_saves_the_setting', async () => {
  render(<ResearchSection research={setting()} shopDomain="shop.example" />);
  expect(webSearch()).not.toBeChecked();
  fireEvent.click(webSearch());
  expect(webSearch()).toBeChecked();
  save();
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveResearchSettings).mock.calls[0][0].web_search).toBe(true);
});

it('e12_c1b_turning_it_off_is_saved', async () => {
  render(<ResearchSection research={setting({ web_search: true })} shopDomain="shop.example" />);
  expect(webSearch()).toBeChecked();
  fireEvent.click(webSearch());
  save();
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveResearchSettings).mock.calls[0][0].web_search).toBe(false);
});
