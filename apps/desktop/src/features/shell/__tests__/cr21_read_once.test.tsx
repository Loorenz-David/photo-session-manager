/**
 * CR21·U3 — told once, read once; Arranged — next (`plans/CR21_instant_standard.md` rows CR21·C14–C16;
 * `master_plan_corrections.md` §5 IA8; book 11 "Instant actions, one standard" decisions 3, 4). The views are mounted
 * with their services mocked; the Mac's events arrive through the mocked Tauri `listen` (the bridge), so `session_rev`
 * reaches the window's one listener (`lib/instant/changes.ts`) and `onSessionsChanged` as in the app. Reads are counted
 * on the mocked service functions (the views' calls to the Mac's commands).
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, renderHook, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { Photo, SessionView } from '@/services/photos';
import type { SessionList } from '@/services/sessions';
import type { TemplateView } from '@/services/templates';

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
vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(), classifyPhoto: vi.fn(), deletePhoto: vi.fn(), reorderPhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(), sessionRow: vi.fn(), sessionsPage: vi.fn(), arrangeNext: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/publish', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/publish')>()), notificationsList: vi.fn(async () => []) }));
vi.mock('@/services/history', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/history')>()),
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined),
}));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(async () => 'SKU-9'), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/publish/PublishProgress', () => ({ PublishProgress: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { toast } from 'sonner';
import { usePublish } from '@/features/publish/usePublish';
import { NewSessionDialog } from '@/features/sessions/NewSessionDialog';
import { useReviewQueue } from '@/features/sessions/reviewQueue';
import { SessionsPage } from '@/features/sessions/SessionsPage';
import { Header } from '@/features/shell/Header';
import { SessionsPanel } from '@/features/workspace/SessionsPanel';
import { useWorkspaceState, type WorkspaceState } from '@/features/workspace/useWorkspaceState';
import { classifyPhoto, getSessionView } from '@/services/photos';
import { notificationsList } from '@/services/publish';
import { arrangeNext, listSessions, sessionRow, sessionsPage } from '@/services/sessions';
import { getTemplateView } from '@/services/templates';
import { answerFromList } from '@/features/sessions/__tests__/pageFromList';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

const SESSION = 5;
/** The fake Mac's revision: every read answers its views at it. */
let macRev = 10;

function photo(id: number, classification: Photo['classification'], position: number): Photo {
  return {
    id, session_id: SESSION, classification, position, captured_at: id * 10, original_preview_path: null, adjusted_preview_path: null, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
const sessionView = (rev: number): SessionView => ({
  rev,
  session: { id: SESSION, item_id: 7, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: 2, unreviewed_count: 0, main_count: 2, condition_count: 0, publish: null, changes: null },
  item: null,
  photos: [photo(1, 'main', 1), photo(2, 'main', 2)],
} as unknown as SessionView);
const templateView = (rev: number): TemplateView => ({ rev, templated: false, template_id: null, containers: [], photos: [], differs: 0, can_shift_back: false, next_shot: null, rule_name: null, item_type: '', incoming: [] });
function row(id: number): SessionRowResponse_Serialize {
  return {
    id, sku: `SKU-${id}`, item_type: 'Chair', title: 'Chair', main_count: 2, condition_count: 0, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false,
    arranged: false, publish: null, changes: null,
  };
}
const LIST: SessionList = { groups: [{ label: 'Today', rows: [row(SESSION), row(6)] }], counts: { open: 2, published: 0, all: 2 }, unassigned_count: 0 };

type Deferred<T> = { promise: Promise<T>; resolve: (value: T) => void; reject: (error: unknown) => void };
function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

/** An event from the Mac through the bridge. */
const emit = (name: string, payload: unknown) => bridge.handlers.get(name)?.forEach(handler => handler({ payload }));
/** IA8: `session_rev {session_id, rev}`. */
const signal = (sessionId: number, rev: number) => act(async () => { emit('session_rev', { session_id: sessionId, rev }); });
/** Lets every read a signal started run (and any that would follow it). */
const settle = () => act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
const sessionRowReads = () => vi.mocked(sessionRow).mock.calls.filter(([id]) => id === SESSION).length;

beforeEach(() => {
  macRev = 10;
  window.location.hash = `#/session/${SESSION}`;
  vi.mocked(getSessionView).mockReset();
  vi.mocked(getTemplateView).mockReset();
  vi.mocked(getSessionView).mockImplementation(async () => sessionView(macRev));
  vi.mocked(getTemplateView).mockImplementation(async () => templateView(macRev));
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(sessionRow).mockImplementation(async id => LIST.groups[0].rows.find(candidate => candidate.id === id) ?? null);
  answerFromList(sessionsPage, listSessions);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
});

/** The open session's workspace reads, shown at `rev 10`. */
async function openWorkspace() {
  const hook = renderHook(() => useWorkspaceState(SESSION));
  await waitFor(() => expect(hook.result.current.view?.rev).toBe(10));
  await waitFor(() => expect(hook.result.current.template?.rev).toBe(10));
  await settle();
  vi.mocked(getSessionView).mockClear();
  vi.mocked(getTemplateView).mockClear();
  return hook;
}

let workspace: WorkspaceState;
/** The window around an open session: its workspace, the header and the sessions panel. */
function Window() {
  workspace = useWorkspaceState(SESSION);
  return (
    <>
      <Header sessionId={SESSION} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />
      <SessionsPanel currentSessionId={SESSION} onClose={() => undefined} />
    </>
  );
}
async function openWindow() {
  render(<Window />);
  await waitFor(() => expect(workspace.view?.rev).toBe(10));
  await screen.findByRole('button', { name: 'Arranged — next' });
  await waitFor(() => expect(listSessions).toHaveBeenCalled());
  await settle();
  vi.clearAllMocks();
}

describe('CR21·C14 the workspace reads once per change', () => {
  it('cr21_c14a_a_burst_during_a_read_costs_one_more_read', async () => {
    await openWorkspace();
    const view = deferred<SessionView>();
    const template = deferred<TemplateView>();
    vi.mocked(getSessionView).mockImplementationOnce(() => view.promise);
    vi.mocked(getTemplateView).mockImplementationOnce(() => template.promise);
    macRev = 13;
    await signal(SESSION, 11);
    await signal(SESSION, 12);
    await signal(SESSION, 13);
    expect(getSessionView).toHaveBeenCalledTimes(1);
    expect(getTemplateView).toHaveBeenCalledTimes(1);
    await act(async () => {
      view.resolve(sessionView(11));
      template.resolve(templateView(11));
    });
    await settle();
    expect(getSessionView).toHaveBeenCalledTimes(2);
    expect(getTemplateView).toHaveBeenCalledTimes(2);
  });

  it('cr21_c14b_a_signal_the_view_holds_reads_nothing', async () => {
    await openWorkspace();
    await signal(SESSION, 9);
    await settle();
    expect(getSessionView).not.toHaveBeenCalled();
    expect(getTemplateView).not.toHaveBeenCalled();
  });

  it('cr21_c14c_another_sessions_signal_reads_nothing_here', async () => {
    await openWindow();
    await signal(6, 11);
    await settle();
    expect(getSessionView).not.toHaveBeenCalled();
    expect(getTemplateView).not.toHaveBeenCalled();
    expect(sessionRowReads()).toBe(0);
  });
});

describe('CR21·C15 one Mac classify, end to end in the window', () => {
  /** A classify the Mac answers `rev 20`, announcing it (and the old events) while it runs, as the hub does. */
  async function classifyOnTheMac() {
    const answer = deferred<{ sessions: never[]; active_photo_id: null; rev: number }>();
    vi.mocked(classifyPhoto).mockImplementation(() => answer.promise as never);
    await act(async () => { void workspace.classify(2, 'condition'); });
    expect(classifyPhoto).toHaveBeenCalledOnce();
    macRev = 20;
    await act(async () => {
      emit('photo_changed', { photo_id: 2, session_id: SESSION });
      emit('session_changed', { session_id: SESSION });
      emit('session_rev', { session_id: SESSION, rev: 20 });
      emit('history_changed', { session_id: SESSION, undo: 'Classify', redo: null });
    });
    await act(async () => { answer.resolve({ sessions: [], active_photo_id: null, rev: 20 }); });
    await settle();
  }

  it('cr21_c15a_the_workspace_reads_each_view_once', async () => {
    await openWindow();
    await classifyOnTheMac();
    expect(getSessionView).toHaveBeenCalledTimes(1);
    expect(getTemplateView).toHaveBeenCalledTimes(1);
    // The action left at rev 20: what shows is the stored view read once (this fake Mac's views do not move photos).
    expect(workspace.view?.photos.find(candidate => candidate.id === 2)?.classification).toBe('main');
  });

  it('cr21_c15b_the_header_and_the_sessions_panel_read_once', async () => {
    await openWindow();
    await classifyOnTheMac();
    expect(sessionRowReads()).toBe(1);
    expect(listSessions).toHaveBeenCalledTimes(1);
  });

  it('cr21_c15c_the_review_queue_and_the_publish_state_read_once', async () => {
    renderHook(() => useReviewQueue(SESSION));
    await waitFor(() => expect(listSessions).toHaveBeenCalled());
    await settle();
    vi.mocked(listSessions).mockClear();
    await signal(SESSION, 20);
    await settle();
    expect(listSessions).toHaveBeenCalledTimes(1);
    cleanup();
    // The publish state subscribes only inside the app's webview.
    (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    renderHook(() => usePublish(SESSION));
    await waitFor(() => expect(notificationsList).toHaveBeenCalled());
    await settle();
    vi.mocked(notificationsList).mockClear();
    await signal(SESSION, 21);
    await settle();
    expect(notificationsList).toHaveBeenCalledTimes(1);
  });

  it('cr21_c15d_five_sessions_changing_during_a_read_cost_one_more_read', async () => {
    render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(sessionsPage).toHaveBeenCalled());
    await settle();
    vi.mocked(sessionsPage).mockClear();
    const page = deferred<Awaited<ReturnType<typeof sessionsPage>>>();
    const fromList = vi.mocked(sessionsPage).getMockImplementation()!;
    vi.mocked(sessionsPage).mockImplementationOnce(() => page.promise);
    for (const [index, session] of [11, 12, 13, 14, 15].entries()) await signal(session, 31 + index);
    expect(sessionsPage).toHaveBeenCalledTimes(1);
    await act(async () => { page.resolve(await fromList({ filter: 'all', query: null, created_from: null, only_ids: null, page: 1 })); });
    await settle();
    expect(sessionsPage).toHaveBeenCalledTimes(2);
  });
});

describe('CR21·C16 Arranged — next at the tap', () => {
  /** The header with the New session dialog, wired as the app wires them. */
  function Shell() {
    const [open, setOpen] = useState(false);
    return (
      <>
        <Header sessionId={SESSION} theme="light" onThemeChange={() => undefined} onNewSession={() => setOpen(true)} />
        <NewSessionDialog open={open} onOpenChange={setOpen} onOpened={() => undefined} />
      </>
    );
  }
  const search = () => screen.getByLabelText('Search items by title, SKU or barcode');

  async function tap() {
    render(<Shell />);
    fireEvent.click(await screen.findByRole('button', { name: 'Arranged — next' }));
  }

  it('cr21_c16a_the_sessions_page_and_the_dialog_open_at_the_tap', async () => {
    vi.mocked(arrangeNext).mockImplementation(() => new Promise(() => undefined));
    await tap();
    expect(window.location.hash).toBe('#/');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    await waitFor(() => expect(search()).toHaveFocus());
    expect(arrangeNext).toHaveBeenCalledOnce();
    expect(arrangeNext).toHaveBeenCalledWith(SESSION, expect.stringMatching(/^[a-z0-9]{8}-1$/));
  });

  it('cr21_c16b_the_answer_says_research_was_queued', async () => {
    vi.mocked(arrangeNext).mockResolvedValue({ research_queued: true, rev: 30 });
    await tap();
    await waitFor(() => expect(toast.success).toHaveBeenCalledWith('Arranged · AI research queued'));
  });

  it('cr21_c16c_a_failure_says_so_without_taking_the_person_back', async () => {
    vi.mocked(arrangeNext).mockRejectedValue(new Error('database is locked'));
    await tap();
    await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Could not mark the session arranged: database is locked'));
    expect(window.location.hash).toBe('#/');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });
});
