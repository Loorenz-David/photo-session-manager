import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Definition } from '@/services/attributes';
import type { ResearchSettings } from '@/services/settings';
import type { WriterSettings } from '@/services/writer';

vi.mock('@/services/research', () => ({
  researchSecretsState: vi.fn(), setResearchSecrets: vi.fn(), addResearchSite: vi.fn(),
  removeResearchSite: vi.fn(), reorderResearchSites: vi.fn(), resetResearchSettings: vi.fn(), exportResearch: vi.fn(),
}));
vi.mock('@/services/writer', () => ({
  writerSettingsGet: vi.fn(), writerSettingsSave: vi.fn(), writerInstructionReset: vi.fn(),
  writerPreview: vi.fn(), writerSettingsExport: vi.fn(), writerSettingsImport: vi.fn(),
}));
vi.mock('@/services/attributes', () => ({ listDefinitions: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn() }));
vi.mock('@/services/settings', () => ({ saveResearchSettings: vi.fn(), pickFolder: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { ResearchSection } from '@/features/settings/ResearchSection';
import { testsOf } from '@/features/settings/RuleConditions';
import { WriterSection } from '@/features/settings/WriterSection';
import { listDefinitions } from '@/services/attributes';
import { researchSecretsState } from '@/services/research';
import { writerSettingsGet } from '@/services/writer';

const research = (): ResearchSettings => ({
  source_link_key: '', source_wait_seconds: 120, attribution_keys: [], fill_keys: [], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] },
  trusted_sites: [], web_search: false, max_pages: 10, stages: { observe: { model: '', effort: '', image_long_edge: 1024 } },
  max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 30,
  call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' }, trusted_keys: [],
});
const ZERO = { answered: 0, dismissed: 0 };
const writer = (): WriterSettings => ({
  auto: true, language: 'English', model: 'gpt-6.1-sol', effort: 'medium',
  instructions: {
    English: { text: null, effective_instruction: 'Write.', is_default: true, versions: [], newer_shipped: false },
    Swedish: { text: null, effective_instruction: 'Skriv.', is_default: true, versions: [], newer_shipped: false },
  },
  examples: { English: [], Swedish: [] },
  banned_extra: [],
  lengths: { title_max: 70, description_min_words: 60, description_max_words: 120, condition_max_words: 45, seo_title_max: 60, seo_description_min: 120, seo_description_max: 155 },
  visible_keys: null,
  safeguard: { field_vs_photos: 'ask', field_vs_field: 'note', field_vs_listings: 'note', missing_in_text: 'ask', text_vs_facts: 'ask' },
  max_questions: 3, shop_name: '', condition_report_key: 'custom.condition_report_description', damage_terms: {},
  grade_word: false, stability_sentence: false, title_formula: false, dimensions_line: false, trusted_keys: [],
  counts: { field_vs_photos: ZERO, field_vs_field: ZERO, field_vs_listings: ZERO, missing_in_text: ZERO, text_vs_facts: ZERO },
});
const def = (key: string, label: string, core_type: string): Definition => ({
  integration: 'shopify', key, label, core_type, choices: [], validations: '{}', group: 'details', description: null, writable: true,
});
const FIELDS = [def('measurements.extensions', 'Extensions', 'decimal_list'), def('measurements.width', 'Width', 'decimal')];

beforeEach(() => {
  vi.mocked(researchSecretsState).mockResolvedValue({ model: false, search: false, reader: false });
  vi.mocked(listDefinitions).mockResolvedValue(FIELDS);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr34_c24c_research_never_fills_a_list_field', async () => {
  render(<ResearchSection research={research()} shopDomain="shop.example" />);
  const group = () => screen.getByRole('group', { name: 'Fields research fills' });
  await waitFor(() => expect(within(group()).queryAllByRole('listitem')).toHaveLength(1));
  expect(within(group()).getAllByRole('listitem').map(element => element.getAttribute('data-field'))).toEqual(['measurements.width']);
});

it('cr34_c24d_a_list_field_takes_the_number_tests', () => {
  expect(testsOf('decimal_list')).toEqual(['is', 'greater_than', 'less_than', 'at_least', 'at_most', 'between', 'any_of']);
});

it('cr34_c24e_the_writer_sees_both_fields', async () => {
  vi.mocked(writerSettingsGet).mockResolvedValue(writer());
  render(<WriterSection research={research()} active />);
  expect(await screen.findByRole('checkbox', { name: 'Extensions (measurements.extensions)' })).toBeChecked();
  expect(screen.getByRole('checkbox', { name: 'Width (measurements.width)' })).toBeChecked();
});
