/**
 * CR29·U3 — Details and its AI review kept in the window's client (`plans/CR29_screens_kept_in_the_window.md` rows
 * CR29·C10–C12; `master_plan_corrections.md` §5 KS5, KS2, KS3, QC3, QC5). `FormDialog` opened and closed (rendered with
 * `open` true / false); services mocked as `p11_form_ui` and `a11_ai_review_tab` mock them; `listen` of
 * `@tauri-apps/api/event` faked so a test can emit `research_changed` and `session_rev`. Item I of session S, local;
 * its form F has Width = 80 (`manual`) and Designer = "Wegner" (`ai`, `suggested`, high).
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';
import type { WriterStatus } from '@/services/writer';

const bus = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = bus.handlers.get(name) ?? new Set();
    set.add(handler);
    bus.handlers.set(name, set);
    return () => { set.delete(handler); };
  }),
}));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(), acceptSuggestion: vi.fn(), resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchStatus: vi.fn(), runResearch: vi.fn() }));
vi.mock('@/services/writer', () => ({
  writerStatus: vi.fn(), writerRequest: vi.fn(), writerFindingAnswer: vi.fn(), writerFindingDismiss: vi.fn(),
  writerNote: vi.fn(async () => { throw new Error('no note'); }), writerLookAgain: vi.fn(),
}));
vi.mock('@/services/items', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/items')>()), listItemTypes: vi.fn() }));
vi.mock('@/services/screens', () => ({ screenShown: vi.fn() }));
vi.mock('@/features/form/StockFields', () => ({ StockFields: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { toast } from 'sonner';
import { FormDialog } from '@/features/form/FormDialog';
import { useShown } from '@/lib/query';
import { acceptSuggestion, getForm } from '@/services/attributes';
import { listItemTypes } from '@/services/items';
import { researchStatus } from '@/services/research';
import { screenShown } from '@/services/screens';
import { writerStatus } from '@/services/writer';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const S = 4;
const ITEM: Item = { id: 7, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
const I = ITEM.id;

function def(key: string, label: string): Definition {
  return { integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true };
}
function value(key: string, text: string, extra: Partial<AttributeValue> = {}): AttributeValue {
  return { item_id: I, key, value: JSON.stringify(text), valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true, ...extra };
}
function field(definition: Definition, stored: AttributeValue | null = null): FormField {
  return { definition, value: stored, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
}
function formOf(details: FormField[]): Form {
  const g = (group: Definition['group'], fields: FormField[]) => ({ group, fields, filled: fields.filter(f => f.value).length, total: fields.length });
  return { item_id: I, item_type_from_integration: false, groups: [g('details', details), g('condition', []), g('product', [])] };
}
const width = () => field(def('width', 'Width'), value('width', '80', { provenance: 'manual', ai_status: null, ai_confidence: null }));
const designer = (extra: Partial<AttributeValue> = {}) => field(def('designer', 'Designer'), value('designer', 'Wegner', extra));
const F = () => formOf([width(), designer()]);
const research = (): ResearchStatus => ({ reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 1, to_review: 1, can_run: true, wait_ends_at: null, queue: null } as unknown as ResearchStatus);
const written = (): WriterStatus => ({
  reason: null, run: { id: 9, cost_micro_usd: 0, state: 'finished', trigger: 'write', stage_reached: 'write', error: null }, texts: [], attempts: [], regenerated: [],
  findings: [{ id: 12, kind: 'finding', type: 'field_vs_field', keys: ['designer'], text_field: '', text: 'texts written', mode: 'note' }],
  steps: [], cost_micro_usd: 0, inputs: { fields: 0, note: 0, listings: [] }, stale_main: false, stale_condition: false, can_write: true, finished_at: null, not_offered: [], note_changed: false,
} as unknown as WriterStatus);

const never = <T,>() => new Promise<T>(() => undefined);
function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((done, fail) => { resolve = done; reject = fail; });
  return { promise, resolve, reject };
}
function emit(name: string, payload: unknown) {
  act(() => { bus.handlers.get(name)?.forEach(handler => handler({ payload })); });
}
const settle = () => act(async () => { await new Promise(done => setTimeout(done, 20)); });
const count = () => document.querySelector('[data-review-count]')?.textContent;
const reviewRows = () => [...document.querySelectorAll('[data-review-row]')].map(row => row.getAttribute('data-review-row'));
const detailsShown = () => vi.mocked(screenShown).mock.calls.filter(call => call[0] === 'details');
const formCalls = () => vi.mocked(getForm).mock.calls.filter(call => call[0] === I).length;

/** The shown form of `form:I`, as a part beside the dialog reads it (QC5). */
let probed: Form | undefined;
function Probe() {
  probed = useShown<Form>(`form:${I}`);
  return null;
}
function Details({ open, reviewFirst = false }: { open: boolean; reviewFirst?: boolean }) {
  return (
    <>
      <FormDialog open={open} onOpenChange={() => undefined} item={ITEM} photos={[]} sessionId={S} reviewFirst={reviewFirst} onItemChanged={() => undefined} />
      <Probe />
    </>
  );
}

beforeEach(() => {
  probed = undefined;
  vi.mocked(researchStatus).mockResolvedValue(research());
  vi.mocked(writerStatus).mockResolvedValue(written());
  vi.mocked(listItemTypes).mockResolvedValue(['Chair', 'Table']);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** Details opened with F answered, then closed; the calls so far forgotten. */
async function openAndClose(reviewFirst = false) {
  vi.mocked(getForm).mockResolvedValue(F());
  const view = render(<Details open reviewFirst={reviewFirst} />);
  await screen.findByRole('region', { name: reviewFirst ? 'AI review' : 'Details fields' });
  await waitFor(() => expect(count()).toBe('1'));
  await settle();
  const shown = reviewFirst ? screen.getByRole('region', { name: 'AI review' }).textContent : null;
  view.rerender(<Details open={false} reviewFirst={reviewFirst} />);
  await settle();
  vi.mocked(getForm).mockReset();
  vi.mocked(researchStatus).mockClear();
  vi.mocked(writerStatus).mockClear();
  vi.mocked(listItemTypes).mockClear();
  vi.mocked(screenShown).mockClear();
  return { view, shown };
}

describe('CR29·C10 Details at once', () => {
  it('cr29_c10a_details_opens_with_the_kept_form', async () => {
    const { view } = await openAndClose();
    vi.mocked(getForm).mockReturnValue(never());
    vi.mocked(researchStatus).mockReturnValue(never());
    vi.mocked(writerStatus).mockReturnValue(never());
    view.rerender(<Details open />);
    expect(screen.getByLabelText('Width')).toHaveValue('80');
    expect(screen.getByLabelText('Designer')).toHaveValue('Wegner');
    expect(count()).toBe('1');
    await settle();
    expect(detailsShown()).toEqual([['details', I, expect.any(Number), 'kept']]);
    expect(formCalls()).toBe(1);
  });

  it('cr29_c10b_then_brought_up_to_date', async () => {
    const { view } = await openAndClose();
    const later = deferred<Form>();
    vi.mocked(getForm).mockReturnValue(later.promise);
    view.rerender(<Details open />);
    expect(count()).toBe('1');
    await act(async () => { later.resolve(formOf([width(), designer({ ai_status: 'accepted' })])); await later.promise; });
    await waitFor(() => expect(count()).toBe('0'));
    expect(screen.getByLabelText('Designer')).toHaveValue('Wegner');
  });

  it('cr29_c10c_a_first_open_shows_where_the_fields_go', async () => {
    const later = deferred<Form>();
    vi.mocked(getForm).mockReturnValue(later.promise);
    render(<Details open />);
    expect(screen.getByRole('heading', { name: 'Chair' })).toBeInTheDocument();
    expect(screen.getByRole('combobox', { name: 'Item type' })).toHaveValue('Chair');
    expect(within(screen.getByRole('list', { name: 'Steps' })).getAllByRole('listitem').map(step => step.textContent)).toEqual(['Details', 'Condition', 'Product', 'AI review']);
    expect(screen.getByText('Loading the form…')).toBeInTheDocument();
    expect(screen.queryByLabelText('Width')).not.toBeInTheDocument();
    expect(screen.queryByLabelText('Designer')).not.toBeInTheDocument();
    await settle();
    expect(detailsShown()).toEqual([]);
    await act(async () => { later.resolve(F()); await later.promise; });
    expect(await screen.findByLabelText('Width')).toHaveValue('80');
    await settle();
    expect(detailsShown()).toEqual([['details', I, expect.any(Number), 'read']]);
  });

  it('cr29_c10d_research_writer_and_types_as_when_last_closed', async () => {
    const { view, shown } = await openAndClose(true);
    expect(shown).toContain('texts written');
    vi.mocked(getForm).mockReturnValue(never());
    vi.mocked(researchStatus).mockReturnValue(never());
    vi.mocked(writerStatus).mockReturnValue(never());
    vi.mocked(listItemTypes).mockReturnValue(never());
    view.rerender(<Details open reviewFirst />);
    expect(screen.getByRole('region', { name: 'AI review' }).textContent).toBe(shown);
    expect(screen.getByRole('button', { name: /Research/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Show item types' }));
    expect(within(screen.getByRole('listbox', { name: 'Item types' })).getAllByRole('option').map(option => option.textContent)).toEqual(['Chair', 'Table']);
  });
});

describe('CR29·C11 current while closed', () => {
  it('cr29_c11a_a_research_change_while_closed', async () => {
    const { view } = await openAndClose();
    vi.mocked(getForm).mockResolvedValue(formOf([width(), designer(), field(def('maker', 'Maker'), value('maker', 'Fritz Hansen'))]));
    emit('research_changed', { session_id: S });
    await settle();
    expect(formCalls()).toBe(1);
    expect(vi.mocked(researchStatus).mock.calls).toEqual([[S]]);
    vi.mocked(getForm).mockReturnValue(never());
    view.rerender(<Details open />);
    expect(screen.getByLabelText('Maker')).toHaveValue('Fritz Hansen');
  });

  it('cr29_c11b_the_sessions_revision_while_closed', async () => {
    await openAndClose();
    const first = deferred<Form>();
    vi.mocked(getForm).mockReturnValueOnce(first.promise).mockResolvedValue(F());
    emit('session_rev', { session_id: S, rev: 30 });
    emit('session_rev', { session_id: S, rev: 30 });
    await settle();
    expect(formCalls()).toBe(1);
    await act(async () => { first.resolve(F()); await first.promise; });
    await settle();
    expect(formCalls()).toBe(2);
  });
});

describe('CR29·C12 never written from', () => {
  const REQUEST = expect.stringMatching(/^[a-z0-9]{8}-\d+$/);
  const accept = () => fireEvent.click(within(screen.getByRole('listitem', { name: 'Designer' })).getByRole('button', { name: 'Accept' }));

  it('cr29_c12a_a_decision_goes_on_the_lane_and_its_answer_is_kept', async () => {
    const { view } = await openAndClose(true);
    vi.mocked(getForm).mockReturnValue(never());
    view.rerender(<Details open reviewFirst />);
    const answered = deferred<AttributeValue>();
    vi.mocked(acceptSuggestion).mockReturnValue(answered.promise);
    accept();
    await settle();
    expect(acceptSuggestion).toHaveBeenCalledExactlyOnceWith(I, 'designer', REQUEST);
    await act(async () => { answered.resolve(value('designer', 'Wegner', { ai_status: 'accepted', updated_at: 2 })); await answered.promise; });
    view.rerender(<Details open={false} reviewFirst />);
    await settle();
    view.rerender(<Details open reviewFirst />);
    expect(count()).toBe('0');
    expect(reviewRows()).toEqual([]);
  });

  it('cr29_c12b_the_decision_in_the_client', async () => {
    vi.mocked(getForm).mockResolvedValue(F());
    render(<Details open reviewFirst />);
    await screen.findByRole('listitem', { name: 'Designer' });
    vi.mocked(acceptSuggestion).mockReturnValue(never());
    accept();
    await waitFor(() => expect(probed?.groups[0].fields.find(f => f.definition.key === 'designer')?.value?.ai_status).toBe('accepted'));
    expect(acceptSuggestion).toHaveBeenCalledOnce();
  });

  it('cr29_c12c_a_refused_decision_rolls_back', async () => {
    vi.mocked(getForm).mockResolvedValue(F());
    render(<Details open reviewFirst />);
    await screen.findByRole('listitem', { name: 'Designer' });
    const refused = deferred<AttributeValue>();
    vi.mocked(acceptSuggestion).mockReturnValue(refused.promise);
    accept();
    const designerStatus = () => probed?.groups[0].fields.find(f => f.definition.key === 'designer')?.value?.ai_status;
    await waitFor(() => expect(designerStatus()).toBe('accepted'));
    await act(async () => { refused.reject(new Error('stale')); await refused.promise.catch(() => undefined); });
    await waitFor(() => expect(designerStatus()).toBe('suggested'));
    expect(toast.error).toHaveBeenCalledTimes(1);
    expect(toast.error).toHaveBeenCalledWith('Could not accept: stale');
  });
});
