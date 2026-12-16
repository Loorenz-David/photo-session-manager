/**
 * CR22·U5 — the AI review page on the item's lane (`plans/CR22_instant_everywhere.md` rows CR22·C14–C15;
 * `master_plan_corrections.md` §5 IA1, IA5 (a) by answer and (b); book 08A §7 (a) IR v12; book 11 "Instant actions, one
 * standard" decision 3). The form dialog's AI review tab (CR17's fixture: A high, B low with a prior, C medium) and the
 * service calls it makes; each decision's mock is held until the test answers it.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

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


const REQUEST = expect.stringMatching(/^[a-z0-9]{8}-\d+$/);

describe('CR22·C14 a decision shows at once and its answer is the stored field', () => {
  it('cr22_c14a_the_answer_row_becomes_the_field_without_a_form_read', async () => {
    await openOnReview(form([A(), B(), C()]));
    const accepted = held<AttributeValue>();
    vi.mocked(acceptSuggestion).mockReturnValue(accepted.promise);
    fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
    await flush();
    expect(rowKeys()).toEqual(['b', 'c']);
    expect(acceptSuggestion).toHaveBeenCalledExactlyOnceWith(7, 'a', REQUEST);
    // The backend stores the value as it now is (a later edit elsewhere): that row is what the field shows.
    await act(async () => { accepted.resolve(ai('a', 'Hans J. Wegner', { ai_status: 'accepted', updated_at: 2 })); });
    await flush();
    expect(rowKeys()).toEqual(['b', 'c']);
    fireEvent.click(screen.getByRole('tab', { name: /Details/ }));
    const details = await screen.findByRole('region', { name: 'Details fields' });
    expect(within(details).getByDisplayValue('Hans J. Wegner')).toBeInTheDocument();
    expect(getForm).not.toHaveBeenCalled();
  });

  it('cr22_c14b_two_decisions_show_at_once_and_go_one_at_a_time', async () => {
    await openOnReview(form([A(), B(), C()]));
    const all = held<number>();
    const kept = held<AttributeValue>();
    vi.mocked(acceptAllSuggestions).mockReturnValue(all.promise);
    vi.mocked(resolveConflict).mockReturnValue(kept.promise as never);
    fireEvent.click(screen.getByRole('button', { name: /Accept all/ }));
    await flush();
    expect(rowKeys()).toEqual(['b']);
    fireEvent.click(within(row('Wood')).getByRole('button', { name: 'Keep previous' }));
    await flush();
    expect(rowKeys()).toEqual([]);
    expect(acceptAllSuggestions).toHaveBeenCalledExactlyOnceWith(7, REQUEST);
    expect(resolveConflict).not.toHaveBeenCalled();
    await act(async () => { all.resolve(2); });
    await flush();
    expect(resolveConflict).toHaveBeenCalledExactlyOnceWith(7, 'b', 'keep_previous', undefined, REQUEST);
    expect(rowKeys()).toEqual([]);
  });
});

describe('CR22·C15 a refusal and moving on', () => {
  it('cr22_c15a_a_refused_decision_goes_back_and_the_next_still_goes', async () => {
    await openOnReview(form([A(), B(), C()]));
    const refused = held<AttributeValue>();
    const cleared = held<void>();
    vi.mocked(acceptSuggestion).mockReturnValue(refused.promise);
    vi.mocked(clearAttribute).mockReturnValue(cleared.promise);
    fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
    fireEvent.click(within(row('Era')).getByRole('button', { name: 'Dismiss' }));
    await flush();
    expect(rowKeys()).toEqual(['b']);
    await act(async () => { refused.reject(Object.assign(new Error('stale'), { code: 'invalid_value' })); });
    await flush();
    expect(toast.error).toHaveBeenCalledWith('Could not accept: stale');
    expect(rowKeys()).toEqual(['a', 'b']);
    expect(clearAttribute).toHaveBeenCalledExactlyOnceWith(7, 'c', REQUEST);
    await act(async () => { cleared.resolve(); });
    await flush();
    expect(rowKeys()).toEqual(['a', 'b']);
  });

  it('cr22_c15b_next_to_review_opens_at_once_and_both_decisions_still_go', async () => {
    const onNext = vi.fn();
    const onOpenChange = vi.fn();
    await openOnReview(form([A(), C()]), { review: { left: 1, onNext }, onOpenChange });
    const accepted = held<AttributeValue>();
    const cleared = held<void>();
    vi.mocked(acceptSuggestion).mockReturnValue(accepted.promise);
    vi.mocked(clearAttribute).mockReturnValue(cleared.promise);
    fireEvent.click(within(row('Designer')).getByRole('button', { name: 'Accept' }));
    fireEvent.click(within(row('Era')).getByRole('button', { name: 'Dismiss' }));
    await flush();
    fireEvent.click(screen.getByRole('button', { name: /Next to review/ }));
    expect(onOpenChange).toHaveBeenCalledWith(false);
    expect(onNext).toHaveBeenCalledTimes(1);
    cleanup();
    await act(async () => { accepted.resolve(ai('a', 'Wegner', { ai_status: 'accepted' })); });
    await flush();
    expect(acceptSuggestion).toHaveBeenCalledExactlyOnceWith(7, 'a', REQUEST);
    expect(clearAttribute).toHaveBeenCalledExactlyOnceWith(7, 'c', REQUEST);
  });
});
