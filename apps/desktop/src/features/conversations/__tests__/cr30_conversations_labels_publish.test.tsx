/**
 * CR30·U2 — conversations, labels, research spending and publish through the window's one client
 * (`plans/CR30_window_reads_one_client.md` rows CR30·C5–C8; `master_plan_corrections.md` §5 QC2, QC3; MC-L1.6; IA8; book
 * 11 rule 7 "opening a panel or dialog that shows data already brought reads nothing again"). The parts are mounted as
 * their suites mount them, with their services mocked; the Mac's events arrive through the mocked Tauri `listen`, so
 * the bridge hears them as in the app. Reads are counted on the mocked services.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { ConversationList, ConversationListRow, ConversationsSettings } from '@/services/conversations';
import type { LabelPage, LabelRow } from '@/services/labels';
import type { PreviewDto, PublishActivityDto } from '@/services/publish';
import type { SessionPage } from '@/services/sessions';

/** The Tauri event bridge: every `listen` handler by event name. */
const bridge = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = bridge.handlers.get(name) ?? new Set();
    set.add(handler);
    bridge.handlers.set(name, set);
    return () => { set.delete(handler); };
  }),
}));
vi.mock('@/services/conversations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/conversations')>()),
  conversationsList: vi.fn(), conversationsCounts: vi.fn(), conversationsSettingsGet: vi.fn(), conversationsSessionBadges: vi.fn(async () => []),
}));
vi.mock('@/services/labels', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/labels')>()),
  labelsStatus: vi.fn(async () => ({ access: { state: 'allowed', reason: null }, labels: [] })),
  labelsSummary: vi.fn(), labelsList: vi.fn(), labelsSelectAll: vi.fn(), labelsOpen: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  sessionsPage: vi.fn(), previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchOverview: vi.fn(async () => []), researchSpending: vi.fn(),
}));
vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishPreview: vi.fn(), publishActivity: vi.fn(), publishConfirm: vi.fn(), publishCancel: vi.fn(),
}));
vi.mock('@/features/settings/SettingsNav', async importOriginal => ({
  ...(await importOriginal<typeof import('@/features/settings/SettingsNav')>()),
  openSettingsSection: vi.fn(),
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { ConversationsButton } from '@/features/conversations/ConversationsButton';
import { ConversationsPanel } from '@/features/conversations/ConversationsPanel';
import { ConversationsContext, useConversations } from '@/features/conversations/useConversations';
import { LABELS_REFRESH_MS } from '@/features/labels/labelPages';
import { PublishPopover } from '@/features/publish/PublishPopover';
import { PublishActivityPanel } from '@/features/publish/PublishProgress';
import { SessionActionsMenu } from '@/features/sessions/DeleteSession';
import { SessionsPage } from '@/features/sessions/SessionsPage';
import { PricingSection } from '@/features/settings/PricingSection';
import { SpendingSection } from '@/features/settings/SpendingSection';
import { conversationsCounts, conversationsList, conversationsSettingsGet } from '@/services/conversations';
import { labelsList, labelsSummary } from '@/services/labels';
import { publishActivity, publishPreview } from '@/services/publish';
import { researchSpending } from '@/services/research';
import { sessionsPage } from '@/services/sessions';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.pointerType = init.pointerType ?? 'mouse';
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

function emit(name: string, payload: unknown) {
  bridge.handlers.get(name)?.forEach(handler => handler({ payload }));
}
async function settle(ms = 30) {
  await act(() => new Promise(resolve => setTimeout(resolve, ms)));
}
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}
const never = <T,>() => new Promise<T>(() => undefined);

// ---- fixtures ----
function conversationRow(id: string, sku: string): ConversationListRow {
  return {
    product_id: `p-${id}`, questions: 1, id, sku, product_title: `Product ${id}`, topic: `Topic ${id}`, status: 'open', blocking: false, waiting: false,
    last_line: 'Is the glass original?', last_activity_at: 1_795_176_000_000, has_news: true, session_id: null,
  } as ConversationListRow;
}
const conversations = (rows: ConversationListRow[]): ConversationList => ({ state: 'ready', problem: null, rows, news_elsewhere: 0 });
const STORE_GONE: ConversationsSettings = {
  server: 'https://pricing.example', server_default: 'https://pricing.example', key_saved: true, sound: true, banner: true,
  connection: { state: 'store_gone', store_name: 'Dev store', shop: 'shop-a.myshopify.com', visible_stores: [], last_ok_at: null, last_error: null, last_error_at: null },
  labels: 'off',
} as ConversationsSettings;
const COUNTS = { total: 214, has_price: 180, missing_price: 34, missing_price_tag: 60, printed: 168, not_printed: 46 };
function product(n: number): LabelRow {
  return {
    product_id: String(n), commerce_id: `gid://shopify/Product/${n}`, sku: `TEST-${n}`, title: `Test table ${n}`, product_type: 'Test tables',
    price_minor: 890000, marker: { status: 'not_printed', printed_at: null, has_price: true, reset: null }, created_at: Date.now() - 60_000, session: null, picture_path: null,
  } as LabelRow;
}
const PAGE_1: LabelPage = { rows: Array.from({ length: 25 }, (_, i) => product(i + 1)), next_cursor: 'c1', counts: COUNTS, work_from: '2026-11-19' };
function sessionAnswer(): SessionPage {
  const row: SessionRowResponse_Serialize = {
    id: 90, sku: 'SKU-90', item_type: '', title: 'Item 90', main_count: 2, condition_count: 1, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: Date.now(), created_at: Date.now(), cover_preview_path: null,
    cover_pending: false, arranged: false, publish: null, changes: null,
  };
  return { groups: [{ label: 'Today', total: 1, rows: [row] }], counts: { open: 1, published: 0, all: 1 }, unassigned_count: 0, page: 1, pages: 1, total: 1 };
}
const A = 31, B = 32, S = 40;
function preview(name: string): PreviewDto {
  const item = (sessionId: number, sku: string) => ({
    session_id: sessionId, name, sku, main: [1], condition: [], main_thumbnails: [null], condition_thumbnails: [], details_filled: 3, details_total: 4,
    unreviewed: 0, announced_removals: [], create_item: false, researching: false, n_withheld: 0, conflicts: [], details_only: false, drawings_sent: 0, drawings_approved_now: 0, drawings_flagged_now: 0, drawings_not_ready: 0,
  });
  return { items: [item(A, 'SKU-A'), item(B, 'SKU-B')], summary: `${name}: 2 products` } as unknown as PreviewDto;
}
const activity = (text: string): PublishActivityDto => ({ item_id: 7, text, percent: 40, elapsed_ms: 5000, masters_ready: null, error: null, retry: null, can_cancel: false } as unknown as PublishActivityDto);

beforeEach(() => {
  vi.mocked(conversationsList).mockResolvedValue(conversations([conversationRow('a', 'BEYO-1'), conversationRow('b', 'BEYO-2')]));
  vi.mocked(conversationsCounts).mockResolvedValue({ here: 2, elsewhere: 0 });
  vi.mocked(conversationsSettingsGet).mockResolvedValue(STORE_GONE);
  vi.mocked(sessionsPage).mockImplementation(async () => sessionAnswer());
  vi.mocked(labelsList).mockResolvedValue(PAGE_1);
  vi.mocked(labelsSummary).mockResolvedValue({ missing_price_tag: 12 });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.clearAllMocks();
});

// ---- CR30·C5 conversations ----
function Harness() {
  const state = useConversations(undefined);
  return (
    <ConversationsContext.Provider value={state}>
      <ConversationsButton />
      <ConversationsPanel />
    </ConversationsContext.Provider>
  );
}
const panel = () => screen.queryByRole('dialog', { name: 'Conversations' });
const openPanel = () => act(() => { fireEvent.click(screen.getByRole('button', { name: 'Conversations' })); });
const closePanel = () => act(() => { fireEvent.click(within(panel()!).getByRole('button', { name: 'Close' })); });

describe('CR30·C5 conversations', () => {
  it('cr30_c5a_the_panel_opened_again_reads_nothing', async () => {
    render(<Harness />);
    await openPanel();
    await waitFor(() => expect(within(panel()!).getByText('BEYO-1')).toBeInTheDocument());
    await closePanel();
    expect(panel()).toBeNull();
    await openPanel();
    // The two conversations at the first render of the panel opened again.
    expect(within(panel()!).getByText('BEYO-1')).toBeInTheDocument();
    expect(within(panel()!).getByText('BEYO-2')).toBeInTheDocument();
    await settle();
    expect(conversationsList).toHaveBeenCalledTimes(1);
  });

  it('cr30_c5b_a_change_while_closed_is_read_before_the_panel_opens', async () => {
    render(<Harness />);
    await openPanel();
    await waitFor(() => expect(within(panel()!).getByText('BEYO-1')).toBeInTheDocument());
    await closePanel();
    await settle();
    expect(conversationsList).toHaveBeenCalledTimes(1);
    expect(conversationsCounts).toHaveBeenCalledTimes(1);
    vi.mocked(conversationsList).mockResolvedValue(conversations([conversationRow('c', 'BEYO-3')]));
    await act(async () => { emit('conversations_changed', { toasts: [], more: 0 }); });
    await settle();
    // Both read before the panel opens again.
    expect(conversationsList).toHaveBeenCalledTimes(2);
    expect(conversationsCounts).toHaveBeenCalledTimes(2);
    await openPanel();
    expect(within(panel()!).getByText('BEYO-3')).toBeInTheDocument();
    expect(within(panel()!).queryByText('BEYO-1')).toBeNull();
  });

  it('cr30_c5c_pricing_settings_read_once_for_the_labels_box_the_menu_and_settings', async () => {
    vi.mocked(labelsList).mockRejectedValue(Object.assign(new Error('Labels are off'), { code: 'labels_off', data: { reason: 'store_gone' } }));
    const page = render(<SessionsPage navigate={() => undefined} />);
    await screen.findByTestId('session-row-90');
    fireEvent.click(screen.getByTestId('filter-labels'));
    await screen.findByText('This key is no longer tied to shop-a.myshopify.com');
    page.unmount();
    const menu = render(<SessionActionsMenu sessionId={2} onDeleted={() => undefined} label={{ session_id: 2, product_id: 'P1', marker: null }} labelsAccess={{ state: 'off', reason: 'store_gone' }} />);
    fireEvent.pointerDown(screen.getByRole('button', { name: 'Session actions' }), { button: 0 });
    await waitFor(() => expect(screen.getByRole('menuitem', { name: /Generate label/ })).toHaveTextContent('This key is no longer tied to shop-a.myshopify.com'));
    menu.unmount();
    render(<PricingSection />);
    expect(await screen.findByRole('region', { name: 'Pricing' })).toHaveTextContent('This key is no longer tied to shop-a.myshopify.com');
    await settle();
    expect(conversationsSettingsGet).toHaveBeenCalledTimes(1);
  });
});

// ---- CR30·C6 labels ----
describe('CR30·C6 labels', () => {
  it('cr30_c6a_the_labels_box_shows_its_kept_page_when_it_comes_back', async () => {
    render(<SessionsPage navigate={() => undefined} />);
    await screen.findByTestId('session-row-90');
    fireEvent.click(screen.getByTestId('filter-labels'));
    await screen.findByTestId('label-row-1');
    fireEvent.click(screen.getByTestId('filter-open'));
    await screen.findByTestId('session-row-90');
    vi.mocked(labelsList).mockImplementation(() => never());
    act(() => { fireEvent.click(screen.getByTestId('filter-labels')); });
    // Page 1's labels at the first render of the box, while its own ask is pending.
    expect(screen.getByTestId('label-row-1')).toBeInTheDocument();
    expect(screen.getByTestId('label-row-25')).toBeInTheDocument();
  });

  it('cr30_c6b_five_label_changes_in_one_window_ask_the_number_once', async () => {
    render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(screen.getByTestId('count-labels').textContent).toBe('12'));
    await settle();
    const before = vi.mocked(labelsSummary).mock.calls.length;
    vi.mocked(labelsSummary).mockResolvedValue({ missing_price_tag: 11 });
    await act(async () => {
      for (let n = 0; n < 5; n++) emit('labels_changed', { product_ids: [String(n)], access: false });
    });
    await waitFor(() => expect(screen.getByTestId('count-labels').textContent).toBe('11'));
    // Still inside LABELS_REFRESH_MS of the first: one call caused by the five.
    await settle(Math.min(200, LABELS_REFRESH_MS / 4));
    expect(vi.mocked(labelsSummary).mock.calls.length - before).toBe(1);
    expect(labelsList).not.toHaveBeenCalled();
  });
});

// ---- CR30·C7 publish ----
describe('CR30·C7 publish', () => {
  it('cr30_c7a_publish_progress_during_a_read_costs_one_more_read', async () => {
    const first = deferred<PublishActivityDto>();
    vi.mocked(publishActivity).mockImplementationOnce(() => first.promise).mockResolvedValue(activity('Uploading 2 of 5'));
    render(<PublishActivityPanel sessionId={S} />);
    await settle(5);
    expect(publishActivity).toHaveBeenCalledTimes(1);
    await act(async () => {
      emit('publish_progress', { session_id: S, item_id: 7, step: 'upload', uploaded: 1, total: 5 });
      emit('publish_progress', { session_id: S, item_id: 7, step: 'upload', uploaded: 2, total: 5 });
    });
    await act(async () => { first.resolve(activity('Uploading 1 of 5')); });
    await screen.findByText('Uploading 2 of 5');
    await settle(50);
    expect(publishActivity).toHaveBeenCalledTimes(2);
  });

  it('cr30_c7b_the_confirmation_opened_again_reads_nothing', async () => {
    vi.mocked(publishPreview).mockResolvedValue(preview('First'));
    const view = render(<PublishPopover sessionIds={[A, B]} onClose={() => undefined} />);
    await screen.findByTestId('publish-summary');
    view.unmount();
    render(<PublishPopover sessionIds={[A, B]} onClose={() => undefined} />);
    expect(screen.getByTestId('publish-summary')).toHaveTextContent('First: 2 products');
    await settle();
    expect(publishPreview).toHaveBeenCalledTimes(1);
  });

  it('cr30_c7c_a_revision_while_closed_shows_the_kept_preview_then_reads', async () => {
    vi.mocked(publishPreview).mockResolvedValue(preview('First'));
    const view = render(<PublishPopover sessionIds={[A, B]} onClose={() => undefined} />);
    await screen.findByTestId('publish-summary');
    view.unmount();
    await act(async () => { emit('session_rev', { session_id: A, rev: 15 }); });
    await settle();
    expect(publishPreview).toHaveBeenCalledTimes(1);
    const second = deferred<PreviewDto>();
    vi.mocked(publishPreview).mockImplementation(() => second.promise);
    render(<PublishPopover sessionIds={[A, B]} onClose={() => undefined} />);
    expect(screen.getByTestId('publish-summary')).toHaveTextContent('First: 2 products');
    await settle();
    expect(publishPreview).toHaveBeenCalledTimes(2);
    await act(async () => { second.resolve(preview('Second')); });
    expect(await screen.findByText('Second: 2 products')).toBeInTheDocument();
  });
});

// ---- CR30·C8 research spending ----
describe('CR30·C8 research spending', () => {
  const report = (total: number) => ({
    today: { total_micro_usd: total, by_source: [], by_stage: [], earlier_micro_usd: 0 },
    month: { total_micro_usd: total, by_source: [], by_stage: [], earlier_micro_usd: 0 },
    total: { total_micro_usd: total, by_source: [], by_stage: [], earlier_micro_usd: 0 },
    sessions: [],
  });

  it('cr30_c8a_a_research_change_reads_spending_when_shown_again', async () => {
    vi.mocked(researchSpending).mockResolvedValue(report(1_000_000) as never);
    const view = render(<SpendingSection active />);
    await screen.findByRole('heading', { name: 'Today $1.00' });
    view.unmount();
    vi.mocked(researchSpending).mockResolvedValue(report(2_000_000) as never);
    await act(async () => { emit('research_changed', { session_id: S }); });
    await settle();
    expect(researchSpending).toHaveBeenCalledTimes(1);
    render(<SpendingSection active />);
    expect(await screen.findByRole('heading', { name: 'Today $2.00' })).toBeInTheDocument();
    expect(researchSpending).toHaveBeenCalledTimes(2);
  });
});
