/**
 * CR22·U3 — opening, switching and starting sessions (`plans/CR22_instant_everywhere.md` rows CR22·C10–C11;
 * `master_plan_corrections.md` §5 IA8 (the view cache); book 11 "Instant actions, one standard" decision 3; book 09
 * amendment SH1, card 1). C10 mounts the window as `App` composes it: the header, and the Sessions page or the
 * session's workspace (keyed by the session, so a switch mounts it anew); the Mac's events arrive through the mocked
 * Tauri `listen`, reads are counted on the mocked services. C11 mounts the New session dialog with its services mocked.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { Photo, SessionView } from '@/services/photos';
import type { SessionList } from '@/services/sessions';
import type { TemplateView } from '@/services/templates';

const bridge = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = bridge.handlers.get(name) ?? new Set();
    set.add(handler);
    bridge.handlers.set(name, set);
    return () => { set.delete(handler); };
  }),
}));
vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(), classifyPhoto: vi.fn(), deletePhoto: vi.fn(), reorderPhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(),
  importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(), sessionRow: vi.fn(), sessionsPage: vi.fn(), arrangeNext: vi.fn(), createSession: vi.fn(),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(async () => null), refreshRemote: vi.fn(), bringBack: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/publish', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/publish')>()), notificationsList: vi.fn(async () => []) }));
vi.mock('@/services/history', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/history')>()),
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined),
}));
vi.mock('@/services/previews', () => ({ setPreviewFocus: vi.fn() }));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/services/items', () => ({
  searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(async () => 'SKU-1'), createItem: vi.fn(), adoptItem: vi.fn(),
  listItemTypes: vi.fn(async () => ['Table', 'Chair']), refreshItem: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({ templateRuleKeys: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/attributes')>()), getForm: vi.fn(), setAttributeValue: vi.fn() }));
vi.mock('@/services/measuring', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/measuring')>()), sessionSequenceBegin: vi.fn() }));
vi.mock('@/features/form/FormDialog', () => ({ FormDialog: () => null }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/publish/PublishProgress', () => ({ PublishProgress: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { NewSessionDialog } from '@/features/sessions/NewSessionDialog';
import { SessionsPage } from '@/features/sessions/SessionsPage';
import { Header } from '@/features/shell/Header';
import { WorkspacePage } from '@/features/workspace/WorkspacePage';
import { getForm, type Form, type FormField } from '@/services/attributes';
import { adoptItem, refreshItem, searchItems, type Item } from '@/services/items';
import { getSessionView } from '@/services/photos';
import { createSession, listSessions, sessionRow, sessionsPage } from '@/services/sessions';
import { templateRuleKeys } from '@/services/templateRules';
import { getTemplateView } from '@/services/templates';
import { sessionSequenceBegin } from '@/services/measuring';
import { answerFromList } from './pageFromList';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

/** Sessions A, B (never opened) and C, each with its own photos and the fake Mac's revision for it. */
const A = 5;
const B = 7;
const C = 6;
const TITLES: Record<number, string> = { [A]: 'Oak chair', [B]: 'Walnut desk', [C]: 'Pine shelf' };
const mac: { rev: Record<number, number>; photos: Record<number, number[]> } = { rev: {}, photos: {} };

function photo(id: number, sessionId: number, position: number): Photo {
  return {
    id, session_id: sessionId, classification: 'main', position, captured_at: id * 10, original_preview_path: null, adjusted_preview_path: null, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
const sessionView = (sessionId: number): SessionView => ({
  rev: mac.rev[sessionId],
  session: { id: sessionId, item_id: sessionId * 10, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: mac.photos[sessionId].length, unreviewed_count: 0, main_count: mac.photos[sessionId].length, condition_count: 0, publish: null, changes: null },
  item: null,
  photos: mac.photos[sessionId].map((id, index) => photo(id, sessionId, index + 1)),
} as unknown as SessionView);
const templateView = (sessionId: number): TemplateView => ({ rev: mac.rev[sessionId], templated: false, template_id: null, containers: [], photos: [], differs: 0, can_shift_back: false, next_shot: null, rule_name: null, item_type: '', incoming: [] });
function row(id: number): SessionRowResponse_Serialize {
  return {
    id, sku: `SKU-${id}`, item_type: '', title: TITLES[id], main_count: 2, condition_count: 0, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false,
    arranged: false, publish: null, changes: null,
  };
}
const LIST: SessionList = { groups: [{ label: 'Today', rows: [row(A), row(B), row(C)] }], counts: { open: 3, published: 0, all: 3 }, unassigned_count: 0 };

const emit = (name: string, payload: unknown) => bridge.handlers.get(name)?.forEach(handler => handler({ payload }));
const signal = (sessionId: number, rev: number) => act(async () => { emit('session_rev', { session_id: sessionId, rev }); });
const settle = () => act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
const readsOf = (mock: typeof getSessionView | typeof getTemplateView, sessionId: number) => vi.mocked(mock).mock.calls.filter(([id]) => id === sessionId).length;

beforeEach(() => {
  Object.assign(mac, { rev: { [A]: 30, [B]: 50, [C]: 40 }, photos: { [A]: [51, 52], [B]: [71, 72], [C]: [61, 62] } });
  vi.mocked(getSessionView).mockImplementation(async id => sessionView(id));
  vi.mocked(getTemplateView).mockImplementation(async id => templateView(id));
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(sessionRow).mockImplementation(async id => LIST.groups[0].rows.find(candidate => candidate.id === id) ?? null);
  answerFromList(sessionsPage, listSessions);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
});

/** The window as `App` composes it: the header, then the Sessions page or the session's workspace. */
let go: (sessionId: number | undefined) => void = () => undefined;
function Window() {
  const [sessionId, setSessionId] = useState<number | undefined>(undefined);
  go = setSessionId;
  return (
    <>
      <Header sessionId={sessionId} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />
      {sessionId === undefined
        ? <SessionsPage navigate={setSessionId} />
        : <WorkspacePage key={sessionId} sessionId={sessionId} assignOpen={false} onAssignOpenChange={() => undefined} navigate={setSessionId} />}
    </>
  );
}

const shownPhotos = () => [...document.querySelectorAll('.photo-panel [data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));
/** The list row of `sessionId` (its open button). */
const listRow = (sessionId: number) => [...document.querySelectorAll<HTMLElement>('button.row-main')].find(button => button.textContent?.includes(TITLES[sessionId]))!;

async function showList() {
  render(<Window />);
  await waitFor(() => expect(listRow(A)).toBeDefined());
}
/** Opens `sessionId` from the list and waits until its photos show and its reads are done. */
async function openFromList(sessionId: number) {
  fireEvent.click(listRow(sessionId));
  await waitFor(() => expect(shownPhotos()).toEqual(mac.photos[sessionId]));
  await settle();
}
async function backToList() {
  act(() => go(undefined));
  await waitFor(() => expect(listRow(A)).toBeDefined());
}

describe('CR22·C10 a session opens and switches at once', () => {
  it('cr22_c10a_a_session_left_at_its_revision_opens_without_a_read', async () => {
    await showList();
    await openFromList(A);
    expect(readsOf(getSessionView, A)).toBe(1);
    await backToList();
    vi.mocked(getSessionView).mockClear();
    vi.mocked(getTemplateView).mockClear();
    fireEvent.click(listRow(A));
    expect(shownPhotos()).toEqual([51, 52]);
    await settle();
    expect(readsOf(getSessionView, A)).toBe(0);
    expect(readsOf(getTemplateView, A)).toBe(0);
  });

  it('cr22_c10b_a_session_whose_revision_moved_shows_its_last_view_then_reads_once', async () => {
    await showList();
    await openFromList(A);
    await backToList();
    vi.mocked(getSessionView).mockClear();
    vi.mocked(getTemplateView).mockClear();
    Object.assign(mac, { rev: { ...mac.rev, [A]: 31 }, photos: { ...mac.photos, [A]: [51, 52, 53] } });
    await signal(A, 31);
    let release!: () => void;
    vi.mocked(getSessionView).mockImplementationOnce(id => new Promise(resolve => { release = () => resolve(sessionView(id)); }));
    fireEvent.click(listRow(A));
    expect(shownPhotos()).toEqual([51, 52]);
    await waitFor(() => expect(readsOf(getSessionView, A)).toBe(1));
    await act(async () => { release(); });
    await waitFor(() => expect(shownPhotos()).toEqual([51, 52, 53]));
    await settle();
    expect(readsOf(getSessionView, A)).toBe(1);
    expect(readsOf(getTemplateView, A)).toBe(1);
  });

  it('cr22_c10c_a_session_never_opened_shows_its_header_from_the_list_row', async () => {
    await showList();
    vi.mocked(getSessionView).mockImplementation(() => new Promise(() => undefined));
    vi.mocked(sessionRow).mockImplementation(() => new Promise(() => undefined));
    fireEvent.click(listRow(B));
    expect(document.querySelector('.header-name')).toHaveTextContent('Walnut desk');
    expect(document.querySelector('.header-sku')).toHaveTextContent(`SKU-${B}`);
  });

  it('cr22_c10d_switching_to_a_session_read_earlier_shows_it_without_a_read', async () => {
    await showList();
    await openFromList(C);
    await backToList();
    await openFromList(A);
    vi.mocked(getSessionView).mockClear();
    vi.mocked(getTemplateView).mockClear();
    act(() => go(C));
    expect(shownPhotos()).toEqual([61, 62]);
    await settle();
    expect(readsOf(getSessionView, C)).toBe(0);
    expect(readsOf(getTemplateView, C)).toBe(0);
  });
});

/**
 * DS13 re-derivation (book 10I rule 17, MC-MT15 (2): "for a shop item whose type has set conditions or a guide, the shop's
 * values are read first … the pages are decided"): the window no longer reads the shop or the form itself. Once the
 * session exists it asks New session's sequence, and the Mac reads the shop before answering; the window opens the
 * session when that answer comes.
 */
describe('CR22·C11 starting a session awaits only local steps', () => {
  const item = (id: number, title: string, item_type: string, origin: Item['origin'] = 'local'): Item => ({
    id, sku: `SKU-${id}`, title, item_type, folder_key: `SKU-${id}`, barcode: null, origin, external_id: origin === 'local' ? null : `gid://shopify/Product/${id}`, created_at: 0, updated_at: 0,
  });
  const field = (key: string, label: string): FormField => ({
    definition: { integration: 'shopify', key, label, core_type: 'integer', choices: [], validations: '{}', group: 'details', description: null, writable: true },
    value: null, is_default: false, is_severity: false, selected: null, default: null, saved: [],
  });
  const form = (itemId: number, fields: FormField[]): Form => ({ item_id: itemId, groups: [{ group: 'details', fields, filled: 0, total: fields.length }], item_type_from_integration: false });

  /** Searches for `picked` and picks it; `createSession` answers session 90 when `answer` is called. */
  async function pick(picked: Item, onOpened: (id: number) => void) {
    vi.mocked(sessionSequenceBegin).mockResolvedValue({ page: 'session', measuring: { rev: 1, run: null, closed: null } } as Awaited<ReturnType<typeof sessionSequenceBegin>>);
    vi.mocked(searchItems).mockResolvedValue([picked]);
    let answer!: () => void;
    vi.mocked(createSession).mockImplementation(() => new Promise(resolve => { answer = () => resolve({ id: 90 } as Awaited<ReturnType<typeof createSession>>); }));
    render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={onOpened} />);
    fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: picked.title } });
    fireEvent.click(await screen.findByText(picked.title));
    await waitFor(() => expect(createSession).toHaveBeenCalledWith(picked.id));
    return () => act(async () => { answer(); });
  }

  it('cr22_c11a_a_local_item_opens_when_the_session_exists', async () => {
    const onOpened = vi.fn();
    vi.mocked(templateRuleKeys).mockResolvedValue([]);
    const answer = await pick(item(9, 'Round table', 'Chair'), onOpened);
    await settle();
    expect(onOpened).not.toHaveBeenCalled();
    await answer();
    await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(90));
    expect(refreshItem).not.toHaveBeenCalled();
    expect(adoptItem).not.toHaveBeenCalled();
  });

  // DS13: was "the window opens while its own shop read (`refreshItem(9)`) is under way"; now the window reads
  // nothing of the shop (the sequence does, on the Mac) and opens once the sequence has answered.
  it('cr22_c11b_a_linked_item_without_rule_keys_opens_while_the_shop_is_read', async () => {
    const onOpened = vi.fn();
    vi.mocked(templateRuleKeys).mockResolvedValue([]);
    vi.mocked(refreshItem).mockImplementation(() => new Promise(() => undefined));
    const answer = await pick(item(9, 'Round table', 'Chair', 'linked'), onOpened);
    await answer();
    await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(90));
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(90, 'new_session');
    expect(refreshItem).not.toHaveBeenCalled();
  });

  // DS13: was "the window waits for its shop read, then shows its properties step"; now it waits for the sequence (the
  // Mac reads the shop first) and opens the session, with no form read and no properties step of its own.
  it('cr22_c11c_a_linked_item_with_rule_keys_shows_its_properties_after_the_shop_read', async () => {
    const onOpened = vi.fn();
    const linked = item(9, 'Round table', 'Table', 'linked');
    vi.mocked(templateRuleKeys).mockResolvedValue(['custom.extensions']);
    vi.mocked(getForm).mockResolvedValue(form(9, [field('custom.extensions', 'Extensions')]));
    const answer = await pick(linked, onOpened);
    // The sequence answers when the test lets it (the Mac's shop read comes first).
    let sequenced!: () => void;
    vi.mocked(sessionSequenceBegin).mockImplementation(() => new Promise(resolve => {
      sequenced = () => resolve({ page: 'session', measuring: { rev: 1, run: null, closed: null } } as Awaited<ReturnType<typeof sessionSequenceBegin>>);
    }));
    await answer();
    await settle();
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(90, 'new_session');
    expect(onOpened).not.toHaveBeenCalled();
    await act(async () => { sequenced(); });
    await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(90));
    expect(screen.queryByText('Properties for the shots')).not.toBeInTheDocument();
    expect(getForm).not.toHaveBeenCalled();
    expect(refreshItem).not.toHaveBeenCalled();
  });
});
