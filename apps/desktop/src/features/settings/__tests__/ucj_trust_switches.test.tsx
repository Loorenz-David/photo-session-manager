/**
 * UCj·U1 — the "Doesn't need my approval" switches and their record (`plans/UCj_trusted_fields_screens.md` rows
 * UCj·C1–C3; book 08A §7B.1–7B.2, 08C §7A.5; D-R12, D-R13, D-R15). Settings › Research and › Writer are rendered with
 * their services mocked; the window's query client is the app's own.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, renderHook, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Definition } from '@/services/attributes';
import type { SessionResearch, TrustRecord } from '@/services/research';
import type { SessionList } from '@/services/sessions';
import type { ResearchSettings } from '@/services/settings';
import type { WriterSettings } from '@/services/writer';

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => undefined) }));
vi.mock('@/services/research', () => ({
  researchSecretsState: vi.fn(), setResearchSecrets: vi.fn(), addResearchSite: vi.fn(), removeResearchSite: vi.fn(),
  reorderResearchSites: vi.fn(), resetResearchSettings: vi.fn(), exportResearch: vi.fn(), trustRecords: vi.fn(),
  researchOverview: vi.fn(), researchStatus: vi.fn(),
}));
vi.mock('@/services/attributes', () => ({ listDefinitions: vi.fn(), getForm: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn() }));
vi.mock('@/services/settings', () => ({ saveResearchSettings: vi.fn(), pickFolder: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), listSessions: vi.fn() }));
vi.mock('@/services/writer', () => ({
  writerSettingsGet: vi.fn(), writerSettingsSave: vi.fn(), writerInstructionReset: vi.fn(), writerPreview: vi.fn(),
  writerSettingsExport: vi.fn(), writerSettingsImport: vi.fn(), writerRequest: vi.fn(),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { windowClient } from '@/lib/query';
import { useReviewQueue } from '@/features/sessions/reviewQueue';
import { ResearchSection } from '@/features/settings/ResearchSection';
import { WriterSection } from '@/features/settings/WriterSection';
import { listDefinitions } from '@/services/attributes';
import { researchOverview, researchSecretsState, trustRecords } from '@/services/research';
import { listSessions } from '@/services/sessions';
import { saveResearchSettings } from '@/services/settings';
import { writerSettingsGet, writerSettingsSave } from '@/services/writer';

const SHOP = 'shop.example';
const SWITCH = "Doesn't need my approval";
const research = (extra: Partial<ResearchSettings> = {}): ResearchSettings => ({
  source_link_key: '', source_wait_seconds: 120, attribution_keys: [], fill_keys: [], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] },
  trusted_sites: [], web_search: false, max_pages: 10, stages: { observe: { model: '', effort: '', image_long_edge: 1024 } },
  max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 30,
  call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' }, trusted_keys: [], ...extra,
});
const def = (key: string, label: string): Definition => ({
  integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true,
});
const record = (key: string, accepted_unchanged: number, checked: number): TrustRecord => ({ key, accepted_unchanged, checked });
const ZERO = { answered: 0, dismissed: 0 };
function writer(extra: Partial<WriterSettings> = {}): WriterSettings {
  return {
    auto: true, language: 'English', model: 'gpt-6.1-sol', effort: 'medium',
    instructions: { English: { text: null, effective_instruction: 'Write.', is_default: true, versions: [], newer_shipped: false } },
    examples: { English: [] }, banned_extra: [],
    lengths: { title_max: 70, description_min_words: 60, description_max_words: 120, condition_max_words: 45, seo_title_max: 60, seo_description_min: 120, seo_description_max: 155 },
    visible_keys: null,
    safeguard: { field_vs_photos: 'ask', field_vs_field: 'note', field_vs_listings: 'note', missing_in_text: 'ask', text_vs_facts: 'ask' },
    max_questions: 3, shop_name: '', condition_report_key: 'custom.damage_report', damage_terms: {},
    grade_word: false, stability_sentence: false, title_formula: false, dimensions_line: false, trusted_keys: [],
    counts: { field_vs_photos: ZERO, field_vs_field: ZERO, field_vs_listings: ZERO, missing_in_text: ZERO, text_vs_facts: ZERO },
    ...extra,
  };
}
const WRITER_KEYS = ['product.title', 'product.description', 'custom.damage_report', 'product.seo_title', 'product.seo_description'];

const list = (name: string) => screen.getByRole('list', { name });
const trustRow = (name: string, key: string) => within(list(name)).getAllByRole('listitem').find(row => row.getAttribute('data-trust') === key)!;
const trustSwitch = (name: string, key: string) => within(trustRow(name, key)).getByRole('switch', { name: SWITCH });
const RESEARCH_LIST = 'Fields that need no approval';
const WRITER_LIST = 'Texts that need no approval';

beforeEach(() => {
  vi.mocked(researchSecretsState).mockResolvedValue({ model: false, search: false, reader: false });
  vi.mocked(listDefinitions).mockResolvedValue([def('country', 'Country of origin'), def('wood', 'Wood')]);
  vi.mocked(saveResearchSettings).mockImplementation(async value => value);
  vi.mocked(writerSettingsSave).mockImplementation(async value => value as WriterSettings);
  vi.mocked(trustRecords).mockImplementation(async keys => keys.map(key => (key === 'country' ? record(key, 6, 10) : record(key, 0, 0))));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openResearch(settings: ResearchSettings = research({ fill_keys: ['country', 'wood'] })) {
  const view = render(<ResearchSection research={settings} shopDomain={SHOP} />);
  await waitFor(() => expect(trustRow(RESEARCH_LIST, 'country')).toHaveTextContent('Country of origin'));
  return view;
}

it('ucj_c1a_each_filled_field_shows_its_switch_and_record', async () => {
  await openResearch();
  const rows = within(list(RESEARCH_LIST)).getAllByRole('listitem');
  expect(rows.map(row => row.getAttribute('data-trust'))).toEqual(['country', 'wood']);
  expect(trustRow(RESEARCH_LIST, 'wood')).toHaveTextContent('Wood');
  expect(trustSwitch(RESEARCH_LIST, 'country')).not.toBeChecked();
  expect(trustSwitch(RESEARCH_LIST, 'wood')).not.toBeChecked();
  await waitFor(() => expect(trustRow(RESEARCH_LIST, 'country')).toHaveTextContent('6 of 10 approved unchanged'));
  expect(trustRow(RESEARCH_LIST, 'wood')).toHaveTextContent('Not checked yet');
});

it('ucj_c1b_switching_a_field_on_saves_its_trust_at_once', async () => {
  await openResearch();
  fireEvent.click(trustSwitch(RESEARCH_LIST, 'country'));
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveResearchSettings).mock.calls[0][0].trusted_keys).toEqual(['country']);
  expect(trustSwitch(RESEARCH_LIST, 'country')).toBeChecked();
});

it('ucj_c1c_an_unticked_field_leaves_the_list_and_keeps_its_trust', async () => {
  await openResearch(research({ fill_keys: ['country', 'wood'], trusted_keys: ['country'] }));
  expect(trustSwitch(RESEARCH_LIST, 'country')).toBeChecked();
  const picker = screen.getByRole('group', { name: 'Fields research fills' });
  const country = within(picker).getAllByRole('listitem').find(row => row.getAttribute('data-field') === 'country')!;
  fireEvent.click(within(country).getByRole('checkbox'));
  await waitFor(() => expect(within(list(RESEARCH_LIST)).getAllByRole('listitem').map(row => row.getAttribute('data-trust'))).toEqual(['wood']));
  fireEvent.click(screen.getByRole('button', { name: 'Save research settings' }));
  await waitFor(() => expect(saveResearchSettings).toHaveBeenCalledTimes(1));
  expect(vi.mocked(saveResearchSettings).mock.calls[0][0].fill_keys).toEqual(['wood']);
  expect(vi.mocked(saveResearchSettings).mock.calls[0][0].trusted_keys).toEqual(['country']);
});

async function openWriter(settings: WriterSettings = writer()) {
  vi.mocked(writerSettingsGet).mockResolvedValue(settings);
  render(<WriterSection research={research()} active />);
  await screen.findByRole('list', { name: WRITER_LIST });
}

it('ucj_c2a_the_writer_lists_its_five_texts_with_switch_and_record', async () => {
  vi.mocked(trustRecords).mockImplementation(async keys => keys.map((key, index) => record(key, index, 10)));
  await openWriter();
  const rows = within(list(WRITER_LIST)).getAllByRole('listitem');
  expect(rows.map(row => row.getAttribute('data-trust'))).toEqual(WRITER_KEYS);
  expect(rows.map(row => row.querySelector('span')?.textContent)).toEqual(['Title', 'Description', 'Condition report', 'Search title', 'Search description']);
  expect(trustRow(WRITER_LIST, 'custom.damage_report')).toHaveTextContent('Condition report');
  for (const key of WRITER_KEYS) expect(trustSwitch(WRITER_LIST, key)).not.toBeChecked();
  await waitFor(() => expect(trustRow(WRITER_LIST, 'product.title')).toHaveTextContent('0 of 10 approved unchanged'));
  expect(trustRow(WRITER_LIST, 'custom.damage_report')).toHaveTextContent('2 of 10 approved unchanged');
  expect(trustRow(WRITER_LIST, 'product.seo_description')).toHaveTextContent('4 of 10 approved unchanged');
  expect(trustRecords).toHaveBeenCalledWith(WRITER_KEYS);
});

it('ucj_c2b_switching_the_title_on_saves_the_writer_trust', async () => {
  await openWriter();
  fireEvent.click(trustSwitch(WRITER_LIST, 'product.title'));
  await waitFor(() => expect(writerSettingsSave).toHaveBeenCalledTimes(1));
  expect(vi.mocked(writerSettingsSave).mock.calls[0][0].trusted_keys).toEqual(['product.title']);
  expect(trustSwitch(WRITER_LIST, 'product.title')).toBeChecked();
});

it('ucj_c3a_a_saved_switch_marks_forms_and_research_counts_changed', async () => {
  const client = windowClient();
  client.setQueryData(['form', 3], { fields: [] });
  client.setQueryData(['research', 'status', 7], { state: 'to_review' });
  client.setQueryData(['research', 'overview', null], []);
  client.setQueryData(['settings', 'app'], {});
  await openResearch();
  for (const key of [['form', 3], ['research', 'status', 7], ['research', 'overview', null]]) expect(client.getQueryState(key)?.isInvalidated).toBe(false);
  fireEvent.click(trustSwitch(RESEARCH_LIST, 'country'));
  await waitFor(() => expect(client.getQueryState(['form', 3])?.isInvalidated).toBe(true));
  expect(client.getQueryState(['research', 'status', 7])?.isInvalidated).toBe(true);
  expect(client.getQueryState(['research', 'overview', null])?.isInvalidated).toBe(true);
  expect(client.getQueryState(['settings', 'app'])?.isInvalidated).toBe(false);
});

it('ucj_c3b_the_records_are_read_once_for_the_list', async () => {
  const view = await openResearch();
  await waitFor(() => expect(trustRow(RESEARCH_LIST, 'country')).toHaveTextContent('6 of 10 approved unchanged'));
  view.rerender(<ResearchSection research={research({ fill_keys: ['country', 'wood'] })} shopDomain={SHOP} />);
  await act(async () => { await Promise.resolve(); });
  expect(trustRecords).toHaveBeenCalledTimes(1);
  expect(trustRecords).toHaveBeenCalledWith(['country', 'wood']);
});

it('ucj_c3c_a_failed_save_puts_the_switch_back_and_says_why', async () => {
  vi.mocked(saveResearchSettings).mockRejectedValue(new Error('The settings could not be saved.'));
  await openResearch();
  fireEvent.click(trustSwitch(RESEARCH_LIST, 'country'));
  await waitFor(() => expect(screen.getByRole('alert').closest('[data-trust-error]')).toHaveTextContent('The settings could not be saved.'));
  expect(trustSwitch(RESEARCH_LIST, 'country')).not.toBeChecked();
  expect(saveResearchSettings).toHaveBeenCalledTimes(1);
});

it('ucj_c3d_a_trust_save_drops_a_session_from_next_to_review', async () => {
  const overview = (state: string): SessionResearch => ({ session_id: 7, state, position: null, to_review: state === 'to_review' ? 2 : 0, reason: null, writer: null });
  const sessions = { groups: [{ rows: [{ id: 7 }, { id: 8 }] }] } as unknown as SessionList;
  vi.mocked(listSessions).mockResolvedValue(sessions);
  vi.mocked(researchOverview).mockResolvedValueOnce([overview('to_review')]).mockResolvedValue([overview('done')]);
  const queue = renderHook(() => useReviewQueue(8));
  await waitFor(() => expect(queue.result.current.waiting).toEqual([7]));
  expect(queue.result.current.left).toBe(1);
  await openResearch();
  fireEvent.click(trustSwitch(RESEARCH_LIST, 'country'));
  await waitFor(() => expect(queue.result.current.waiting).toEqual([]));
  expect(queue.result.current.left).toBe(0);
  expect(researchOverview).toHaveBeenCalledTimes(2);
});
