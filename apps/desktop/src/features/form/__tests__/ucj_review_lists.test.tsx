/**
 * UCj·U2 — the form reads the one predicate (`plans/UCj_trusted_fields_screens.md` rows UCj·C4–C7; book 08A §7B.3–7B.4,
 * 08B MC-A12; master plan WR). The Details form, its AI review tab and the Research panel are rendered with their
 * services mocked; each value carries the server's `waits_for_review` (a trusted suggestion: `false`).
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(), acceptSuggestion: vi.fn(), resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchStatus: vi.fn(), runResearch: vi.fn(),
}));
vi.mock('@/services/writer', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/writer')>()),
  writerRequest: vi.fn(async () => undefined), writerStatus: vi.fn(async () => null),
}));
vi.mock('@/services/events', () => ({ onResearchChanged: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/form/ItemTypePicker', () => ({ ItemTypePicker: () => null, useItemTypes: () => ({ types: [], failed: false }) }));
vi.mock('@/features/form/StockFields', () => ({ StockFields: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { FormDialog, toReview } from '@/features/form/FormDialog';
import { ResearchPanel } from '@/features/form/ResearchPanel';
import { acceptAllKeys } from '@/features/form/useReviewDecisions';
import { forgetViews } from '@/lib/instant/changes';
import { acceptSuggestion, getForm } from '@/services/attributes';
import { researchStatus } from '@/services/research';
import { writerRequest } from '@/services/writer';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const SESSION = 4;
const ITEM: Item = { id: 7, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };

function def(key: string, label: string): Definition {
  return { integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true };
}
/** An `ai` suggestion; `waits` is the server's `waits_for_review` (`false`: trusted, filled in without waiting). */
function ai(key: string, value: string, waits: boolean, extra: Partial<AttributeValue> = {}): AttributeValue {
  return { item_id: ITEM.id, key, value: JSON.stringify(value), valid: true, provenance: 'ai', ai_confidence: 'medium', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: waits, ...extra };
}
function human(key: string, value: string): AttributeValue {
  return { ...ai(key, value, false), provenance: 'human', ai_confidence: null, ai_status: null };
}
function field(definition: Definition, value: AttributeValue | null = null): FormField {
  return { definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
}
function form(details: FormField[]): Form {
  return { item_id: ITEM.id, item_type_from_integration: false, groups: [{ group: 'details', fields: details, filled: details.length, total: details.length }] };
}
function status(extra: Partial<ResearchStatus> = {}): ResearchStatus {
  return { reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null, ...extra };
}

const country = (extra: Partial<AttributeValue> = {}) => field(def('country', 'Country'), ai('country', 'Denmark', false, extra));
const wood = (extra: Partial<AttributeValue> = {}) => field(def('wood', 'Wood'), ai('wood', 'Teak', true, extra));
const era = (extra: Partial<AttributeValue> = {}) => field(def('era', 'Era'), ai('era', '1960s', true, extra));
/** Country trusted, Wood and Era waiting (UCj·C4 (a)). */
const threeSuggestions = () => form([country(), wood(), era()]);

const renderForm = (review?: { left: number; onNext: () => void }) =>
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} sessionId={SESSION} reviewFirst review={review} onItemChanged={() => undefined} />);
const reviewTab = () => screen.findByRole('tab', { name: /AI review/ });
async function openReviewTab() {
  fireEvent.click(await reviewTab());
  return screen.findByRole('region', { name: 'AI review' });
}
const rowKeys = () => [...document.querySelectorAll('[data-review-row]')].map(row => row.getAttribute('data-review-row'));
const badge = () => document.querySelector('[data-review-count]')?.textContent;

beforeEach(() => {
  vi.mocked(researchStatus).mockResolvedValue(status());
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('ucj_c4a_trusted_suggestions_are_neither_listed_nor_counted', async () => {
  vi.mocked(getForm).mockResolvedValue(threeSuggestions());
  renderForm();
  await openReviewTab();
  await waitFor(() => expect(rowKeys()).toEqual(['wood', 'era']));
  expect(badge()).toBe('2');
});

it('ucj_c4b_to_review_counts_the_waiting_values', () => {
  expect(toReview(threeSuggestions().groups[0].fields)).toBe(2);
});

it('ucj_c4c_a_trusted_conflict_is_still_listed', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country({ waits_for_review: true, conflict: true, ai_prior: { value: '"Sweden"', provenance: 'integration' } as AttributeValue['ai_prior'] }), wood(), era()]));
  renderForm();
  await openReviewTab();
  await waitFor(() => expect(rowKeys()).toEqual(['country', 'wood', 'era']));
  expect(badge()).toBe('3');
});

it('ucj_c4d_values_without_the_answer_are_listed_as_before', async () => {
  const older = threeSuggestions();
  for (const f of older.groups[0].fields) delete (f.value as Partial<AttributeValue>).waits_for_review;
  older.groups[0].fields.push(field(def('color', 'Color'), human('color', 'Oak')));
  vi.mocked(getForm).mockResolvedValue(older);
  renderForm();
  await openReviewTab();
  await waitFor(() => expect(rowKeys()).toEqual(['country', 'wood', 'era']));
  expect(badge()).toBe('3');
});

it('ucj_c5a_only_trusted_suggestions_do_not_land_on_ai_review', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country(), field(def('wood', 'Wood'), ai('wood', 'Teak', false))]));
  renderForm();
  expect(await screen.findByRole('region', { name: 'Details fields' })).toBeInTheDocument();
  expect(await reviewTab()).toHaveAttribute('aria-selected', 'false');
  expect(screen.queryByRole('region', { name: 'AI review' })).not.toBeInTheDocument();
});

it('ucj_c5b_only_trusted_suggestions_are_all_checked_and_ask_the_writer_on_close', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country(), field(def('wood', 'Wood'), ai('wood', 'Teak', false))]));
  renderForm({ left: 0, onNext: vi.fn() });
  await openReviewTab();
  expect(await screen.findByText('All checked ✓')).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Close' }));
  await waitFor(() => expect(writerRequest).toHaveBeenCalledTimes(1));
  expect(writerRequest).toHaveBeenCalledWith(SESSION, 'all_checked');
  cleanup();
  expect(writerRequest).toHaveBeenCalledTimes(1);
});

it('ucj_c5c_one_waiting_value_lands_on_ai_review_without_all_checked', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country(), wood()]));
  renderForm({ left: 0, onNext: vi.fn() });
  expect(await screen.findByRole('region', { name: 'AI review' })).toBeInTheDocument();
  expect(await reviewTab()).toHaveAttribute('aria-selected', 'true');
  expect(rowKeys()).toEqual(['wood']);
  expect(screen.queryByText('All checked ✓')).not.toBeInTheDocument();
});

/** Country trusted (medium), Wood waiting (medium), Era waiting (low) (UCj·C6). */
const acceptAllForm = () => form([country(), wood(), era({ ai_confidence: 'low' })]);

it('ucj_c6a_accept_all_leaves_trusted_rows_alone', () => {
  expect(acceptAllKeys(acceptAllForm())).toEqual(['wood']);
});

it('ucj_c6b_the_research_panel_counts_only_waiting_rows', () => {
  render(<ResearchPanel status={status()} fields={acceptAllForm().groups[0].fields} focusKey={null} onFocus={() => undefined}
    onRun={async () => undefined} onAcceptAll={async () => undefined} onClose={() => undefined} />);
  expect(screen.getByRole('button', { name: 'Accept all (1)' })).toBeEnabled();
});

it('ucj_c6c_an_accepted_row_leaves_the_list_at_once', async () => {
  vi.mocked(getForm).mockResolvedValue(acceptAllForm());
  vi.mocked(acceptSuggestion).mockReturnValue(new Promise(() => undefined));
  renderForm();
  await openReviewTab();
  await waitFor(() => expect(rowKeys()).toEqual(['wood', 'era']));
  fireEvent.click(within(screen.getByRole('listitem', { name: 'Wood' })).getByRole('button', { name: 'Accept' }));
  expect(rowKeys()).toEqual(['era']);
  expect(badge()).toBe('1');
  expect(acceptSuggestion).toHaveBeenCalledTimes(1);
});

it('ucj_c7a_all_checked_says_how_many_trusted_values_were_filled_in', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country(), field(def('wood', 'Wood'), ai('wood', 'Teak', false)), field(def('era', 'Era'), ai('era', '1960s', true, { ai_status: 'accepted' }))]));
  renderForm({ left: 0, onNext: vi.fn() });
  const region = await openReviewTab();
  expect(await within(region).findByText('All checked ✓')).toBeInTheDocument();
  expect(within(region).getByText('2 AI values you trust are filled in without waiting for you.')).toBeInTheDocument();
});

it('ucj_c7b_one_trusted_value_is_said_alone_and_none_says_nothing', async () => {
  vi.mocked(getForm).mockResolvedValue(form([country()]));
  renderForm({ left: 0, onNext: vi.fn() });
  let region = await openReviewTab();
  expect(await within(region).findByText('All checked ✓')).toBeInTheDocument();
  expect(within(region).getByText('1 AI value you trust is filled in without waiting for you.')).toBeInTheDocument();
  cleanup();
  forgetViews();
  vi.mocked(getForm).mockResolvedValue(form([field(def('color', 'Color'), human('color', 'Oak'))]));
  renderForm({ left: 0, onNext: vi.fn() });
  region = await openReviewTab();
  expect(await within(region).findByText('Nothing to confirm')).toBeInTheDocument();
  expect(region.querySelector('[data-trusted-note]')).toBeNull();
  expect(within(region).queryByText(/you trust/)).not.toBeInTheDocument();
});
