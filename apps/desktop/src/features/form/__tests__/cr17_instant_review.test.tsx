import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

// CR17·U3 — the review page answers at the tap (corrections master plan §5 IR; book 08A §7 (a) amendment):
// rows CR17·C8–C10. Boundary: the form dialog's AI review tab and the service calls it makes.

vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(),
  listDefinitions: vi.fn(),
  setAttributeValue: vi.fn(),
  clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(),
  acceptSuggestion: vi.fn(),
  resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchStatus: vi.fn(),
  runResearch: vi.fn(),
}));
vi.mock('@/services/events', () => ({ onResearchChanged: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/form/ItemTypePicker', () => ({ ItemTypePicker: () => null, useItemTypes: () => ({ types: [], failed: false }) }));
vi.mock('@/features/form/StockFields', () => ({ StockFields: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { toast } from 'sonner';
import { FormDialog } from '@/features/form/FormDialog';
import { acceptAllSuggestions, acceptSuggestion, clearAttribute, getForm, resolveConflict } from '@/services/attributes';
import { researchStatus } from '@/services/research';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const ITEM: Item = { id: 7, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };

const def = (key: string, label: string): Definition =>
  ({ integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true });
const ai = (key: string, value: string, extra: Partial<AttributeValue> = {}): AttributeValue =>
  ({ item_id: ITEM.id, key, value: JSON.stringify(value), valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true, ...extra });
const field = (definition: Definition, value: AttributeValue | null = null): FormField =>
  ({ definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] });
const form = (details: FormField[]): Form => ({
  item_id: ITEM.id,
  item_type_from_integration: false,
  groups: [
    { group: 'details', fields: details, filled: details.filter(f => f.value).length, total: details.length },
    { group: 'condition', fields: [], filled: 0, total: 0 },
    { group: 'product', fields: [], filled: 0, total: 0 },
  ],
});
const status = (): ResearchStatus =>
  ({ reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null }) as ResearchStatus;

/** A (high, empty before), B (low, before "Oak" from Shopify), C (medium, empty before). */
const A = () => field(def('a', 'Designer'), ai('a', 'Wegner'));
const B = () => field(def('b', 'Wood'), ai('b', 'Teak', { ai_confidence: 'low', ai_prior: { value: JSON.stringify('Oak'), valid: true, provenance: 'integration' } }));
const C = () => field(def('c', 'Era'), ai('c', '1950s', { ai_confidence: 'medium' }));

function held<T = unknown>() {
  let resolve!: (value: T) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
const flush = () => act(async () => { await Promise.resolve(); await Promise.resolve(); });
const rowKeys = () => [...document.querySelectorAll('[data-review-row]')].map(row => row.getAttribute('data-review-row'));
const count = () => document.querySelector('[data-review-count]')?.textContent;
const row = (label: string) => screen.getByRole('listitem', { name: label });

async function openOnReview(stored: Form, extra: Partial<Parameters<typeof FormDialog>[0]> = {}) {
  vi.mocked(getForm).mockResolvedValue(stored);
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} sessionId={4} position={{ step: 'review', scroll: 0 }} onItemChanged={() => undefined} {...extra} />);
  await screen.findByRole('region', { name: 'AI review' });
  await screen.findAllByRole('listitem');
  vi.mocked(getForm).mockClear();
}

beforeEach(() => { vi.mocked(researchStatus).mockResolvedValue(status()); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr17_c8a_looks_right_leaves_the_list_at_once', async () => {
  await openOnReview(form([A(), B(), C()]));
  vi.mocked(acceptSuggestion).mockReturnValue(held<AttributeValue>().promise);
  const accept = within(row('Designer')).getByRole('button', { name: 'Accept' });
  fireEvent.click(accept);
  await flush();
  expect(rowKeys()).toEqual(['b', 'c']);
  expect(count()).toBe('2');
  expect(accept).not.toHaveAttribute('aria-busy');
  expect(acceptSuggestion).toHaveBeenCalledTimes(1);
  expect(acceptSuggestion).toHaveBeenCalledWith(7, 'a', expect.any(String));
});

it('cr17_c8b_keep_previous_shows_the_previous_value_at_once', async () => {
  await openOnReview(form([A(), B(), C()]));
  vi.mocked(resolveConflict).mockReturnValue(held<AttributeValue>().promise as never);
  fireEvent.click(within(row('Wood')).getByRole('button', { name: 'Keep previous' }));
  await flush();
  expect(rowKeys()).toEqual(['a', 'c']);
  fireEvent.click(screen.getByRole('tab', { name: /Details/ }));
  const details = await screen.findByRole('region', { name: 'Details fields' });
  expect(within(details).getByDisplayValue('Oak')).toBeInTheDocument();
  expect(resolveConflict).toHaveBeenCalledWith(7, 'b', 'keep_previous', undefined, expect.any(String));
});

it('cr17_c8c_accept_all_takes_all_but_the_low_one_at_once', async () => {
  await openOnReview(form([A(), B(), C()]));
  vi.mocked(acceptAllSuggestions).mockReturnValue(held<number>().promise);
  fireEvent.click(screen.getByRole('button', { name: /Accept all/ }));
  await flush();
  expect(rowKeys()).toEqual(['b']);
  expect(acceptAllSuggestions).toHaveBeenCalledTimes(1);
});

it('cr17_c9a_the_work_goes_in_order_and_the_form_is_read_once_after', async () => {
  await openOnReview(form([A(), B(), C()]));
  const accepted = held<AttributeValue>();
  const cleared = held<void>();
  vi.mocked(acceptSuggestion).mockReturnValue(accepted.promise);
  vi.mocked(clearAttribute).mockReturnValue(cleared.promise);
  fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
  fireEvent.click(within(row('Era')).getByRole('button', { name: 'Dismiss' }));
  await flush();
  expect(rowKeys()).toEqual(['b']);
  expect(acceptSuggestion).toHaveBeenCalledTimes(1);
  expect(clearAttribute).not.toHaveBeenCalled();
  await act(async () => { accepted.resolve({} as AttributeValue); });
  await flush();
  expect(clearAttribute).toHaveBeenCalledWith(7, 'c', expect.any(String));
  expect(getForm).not.toHaveBeenCalled();
  vi.mocked(getForm).mockResolvedValue(form([
    field(def('a', 'Designer'), ai('a', 'Wegner', { ai_status: 'accepted' })), B(), field(def('c', 'Era')),
  ]));
  await act(async () => { cleared.resolve(); });
  await flush();
  // CR22 (IA5 (a) by answer, IR v12): each answer is the stored field; no form read follows the decisions.
  expect(getForm).not.toHaveBeenCalled();
  expect(rowKeys()).toEqual(['b']);
});

it('cr17_c9b_a_refusal_brings_the_suggestion_back_with_its_reason', async () => {
  await openOnReview(form([A(), B(), C()]));
  const refused = held<AttributeValue>();
  vi.mocked(acceptSuggestion).mockReturnValue(refused.promise);
  fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
  await flush();
  expect(rowKeys()).toEqual(['b', 'c']);
  await act(async () => { refused.reject(new Error('Field changed')); });
  await flush();
  expect(rowKeys()).toEqual(['a', 'b', 'c']);
  expect(toast.error).toHaveBeenCalledWith('Could not accept: Field changed');
  expect(getForm).toHaveBeenCalledTimes(1);
});

it('cr17_c10a_the_last_decision_shows_the_checked_state_at_once', async () => {
  await openOnReview(form([A()]), { review: { left: 1, onNext: () => undefined } });
  const first = held<AttributeValue>();
  vi.mocked(acceptSuggestion).mockReturnValue(first.promise);
  fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
  await flush();
  expect(screen.getByText('All checked ✓')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: /Next to review/ })).toBeInTheDocument();
  // CR22: the item's lane outlives the dialog (an unanswered decision would still show when it opens again), so the
  // decision is answered before the item opens again.
  await act(async () => { first.resolve({} as AttributeValue); });
  // Without a review queue the checked state is said in the tab's sentence.
  cleanup();
  await openOnReview(form([A()]));
  vi.mocked(acceptSuggestion).mockReturnValue(held<AttributeValue>().promise);
  fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
  await flush();
  expect(screen.getByText('Every AI suggestion on this item has been checked.')).toBeInTheDocument();
});

it('cr17_c10b_moving_on_never_waits_and_the_call_still_goes', async () => {
  const onNext = vi.fn();
  const onOpenChange = vi.fn();
  await openOnReview(form([A()]), { review: { left: 1, onNext }, onOpenChange });
  const accepted = held<AttributeValue>();
  vi.mocked(acceptSuggestion).mockReturnValue(accepted.promise);
  fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
  await flush();
  fireEvent.click(screen.getByRole('button', { name: /Next to review/ }));
  expect(onOpenChange).toHaveBeenCalledWith(false);
  expect(onNext).toHaveBeenCalledTimes(1);
  await act(async () => { accepted.resolve({} as AttributeValue); });
  await flush();
  expect(acceptSuggestion).toHaveBeenCalledTimes(1);
  expect(acceptSuggestion).toHaveBeenCalledWith(7, 'a', expect.any(String));
});
