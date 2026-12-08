/**
 * CR29·U2 — the Sessions page kept in the window's client (`plans/CR29_screens_kept_in_the_window.md` rows CR29·C6–C9;
 * `master_plan_corrections.md` §5 KS2–KS4, QC3, QC6). `SessionsPage` (and `WorkspacePage` for an open after a hover)
 * with `@/services/*` mocked; `listen` of `@tauri-apps/api/event` faked so a test can emit `session_rev`,
 * `research_changed`, `picture_ready`, `labels_changed`, `conversations_changed`; "leave" = unmounting the page.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { SessionLabel } from '@/services/labels';
import type { Photo, SessionView } from '@/services/photos';
import type { SessionResearch } from '@/services/research';
import type { SessionPage } from '@/services/sessions';

const bus = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = bus.handlers.get(name) ?? new Set();
    set.add(handler);
    bus.handlers.set(name, set);
    return () => { set.delete(handler); };
  }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  sessionsPage: vi.fn(), listSessions: vi.fn(async () => ({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 })),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn() }));
vi.mock('@/services/conversations', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/conversations')>()), conversationsSessionBadges: vi.fn() }));
vi.mock('@/services/labels', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/labels')>()), labelsStatus: vi.fn(), labelsSummary: vi.fn(async () => ({ missing_price_tag: 0 })) }));
vi.mock('@/services/screens', () => ({ screenShown: vi.fn() }));
vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(), classifyPhoto: vi.fn(), reorderPhoto: vi.fn(), deletePhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(),
  importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(), illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/remote', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/remote')>()), getRemote: vi.fn(async () => null) }));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined), onHistoryChanged: vi.fn(async () => () => undefined), onEditMenu: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/previews', () => ({ setPreviewFocus: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), adoptItem: vi.fn() }));
vi.mock('@/features/form/FormDialog', () => ({ FormDialog: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn(), dismiss: vi.fn(), loading: vi.fn() }) }));

import { SessionsPage } from '@/features/sessions/SessionsPage';
import { WorkspacePage } from '@/features/workspace/WorkspacePage';
import { qk, windowClient } from '@/lib/query';
import { conversationsSessionBadges } from '@/services/conversations';
import { illustrationsList } from '@/services/illustrations';
import { labelsStatus } from '@/services/labels';
import { getSessionView } from '@/services/photos';
import { researchOverview } from '@/services/research';
import { screenShown } from '@/services/screens';
import { sessionsPage } from '@/services/sessions';
import { getTemplateView } from '@/services/templates';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const A = 11;
const B = 12;
const C = 13;
function row(id: number, title: string, cover: string | null = null): SessionRowResponse_Serialize {
  return {
    id, sku: `SKU-${id}`, item_type: '', title, main_count: 2, condition_count: 1, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: 1_000, created_at: 1_000, cover_preview_path: cover,
    cover_pending: false, arranged: false, publish: null, changes: null,
  };
}
function answer(rows: SessionRowResponse_Serialize[], page = 1, pages = 1): SessionPage {
  return { groups: [{ label: 'Today', total: rows.length, rows }], counts: { open: rows.length, published: 0, all: rows.length }, unassigned_count: 0, page, pages, total: rows.length };
}
const AB = answer([row(A, 'Alpha'), row(B, 'Beta')]);
const never = <T,>() => new Promise<T>(() => undefined);
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}
function emit(name: string, payload: unknown) {
  act(() => { bus.handlers.get(name)?.forEach(handler => handler({ payload })); });
}
const shownRows = () => [...document.querySelectorAll('[data-testid^="session-row-"]')].map(node => Number(node.getAttribute('data-testid')!.slice('session-row-'.length)));
const rowOf = (id: number) => screen.getByTestId(`session-row-${id}`);
const busy = () => document.querySelector('[role="table"][aria-busy="true"]') !== null;
const settle = () => act(async () => { await new Promise(done => setTimeout(done, 20)); });
const shownCalls = () => vi.mocked(screenShown).mock.calls.filter(call => call[0] === 'sessions');
const pageArgs = (page = 1, filter = 'open') => ({ filter, query: null, created_from: null, only_ids: null, page });

beforeEach(() => {
  // The window's one `session_rev` listener (`lib/instant/changes.ts`) is made once per file: the bus is never cleared.
  vi.stubGlobal('Image', class { set src(_value: string) {} });
  vi.mocked(researchOverview).mockResolvedValue([]);
  vi.mocked(conversationsSessionBadges).mockResolvedValue([]);
  vi.mocked(labelsStatus).mockResolvedValue({ access: { state: 'allowed', reason: null }, labels: [] } as never);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.unstubAllGlobals(); });

/** A first visit answered with A and B, then the page left. */
async function firstVisit(page: SessionPage = AB) {
  vi.mocked(sessionsPage).mockResolvedValue(page);
  const view = render(<SessionsPage navigate={() => undefined} />);
  await waitFor(() => expect(shownRows()).toEqual(page.groups.flatMap(group => group.rows.map(r => r.id))));
  await settle();
  view.unmount();
  vi.mocked(sessionsPage).mockReset();
  vi.mocked(screenShown).mockClear();
}

describe('CR29·C6 shown at once, then read', () => {
  it('cr29_c6a_a_first_visit_loads', async () => {
    const later = deferred<SessionPage>();
    vi.mocked(sessionsPage).mockReturnValue(later.promise);
    render(<SessionsPage navigate={() => undefined} />);
    expect(busy()).toBe(true);
    expect(shownRows()).toEqual([]);
    await act(async () => { later.resolve(AB); await later.promise; });
    await waitFor(() => expect(shownRows()).toEqual([A, B]));
    await settle();
    expect(shownCalls()).toEqual([['sessions', null, expect.any(Number), 'read']]);
  });

  it('cr29_c6b_going_back_shows_the_kept_answer_and_reads_once', async () => {
    await firstVisit();
    vi.mocked(sessionsPage).mockReturnValue(never());
    render(<SessionsPage navigate={() => undefined} />);
    expect(shownRows()).toEqual([A, B]);
    expect(busy()).toBe(false);
    await settle();
    expect(shownCalls()).toEqual([['sessions', null, expect.any(Number), 'kept']]);
    expect(vi.mocked(sessionsPage).mock.calls).toEqual([[pageArgs()]]);
  });

  it('cr29_c6c_only_what_changed_moves', async () => {
    await firstVisit();
    const later = deferred<SessionPage>();
    vi.mocked(sessionsPage).mockReturnValue(later.promise);
    render(<SessionsPage navigate={() => undefined} />);
    const nodeA = rowOf(A);
    await act(async () => { later.resolve(answer([row(A, 'Alpha'), row(B, 'Beta two'), row(C, 'Gamma')])); await later.promise; });
    await waitFor(() => expect(shownRows()).toEqual([A, B, C]));
    expect(within(rowOf(B)).getByText('Beta two')).toBeInTheDocument();
    expect(rowOf(A)).toBe(nodeA);
    cleanup();
    // An answer equal to the kept one: no loading state at any time.
    const same = deferred<SessionPage>();
    vi.mocked(sessionsPage).mockReturnValue(same.promise);
    render(<SessionsPage navigate={() => undefined} />);
    expect(busy()).toBe(false);
    await act(async () => { same.resolve(answer([row(A, 'Alpha'), row(B, 'Beta two'), row(C, 'Gamma')])); await same.promise; });
    await settle();
    expect(busy()).toBe(false);
    expect(shownRows()).toEqual([A, B, C]);
  });

  it('cr29_c6d_each_question_and_page_keeps_its_own_answer', async () => {
    vi.mocked(sessionsPage).mockImplementation(async args => {
      if (args.filter === 'published') return answer([row(31, 'Published one')]);
      return args.page === 2 ? answer([row(21, 'Second page')], 2, 2) : answer([row(A, 'Alpha'), row(B, 'Beta')], 1, 2);
    });
    render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(shownRows()).toEqual([A, B]));
    fireEvent.click(screen.getByRole('button', { name: 'Page 2' }));
    await waitFor(() => expect(shownRows()).toEqual([21]));
    fireEvent.click(screen.getByTestId('filter-published'));
    await waitFor(() => expect(shownRows()).toEqual([31]));
    vi.mocked(sessionsPage).mockReset();
    vi.mocked(sessionsPage).mockReturnValue(never());
    fireEvent.click(screen.getByTestId('filter-open'));
    expect(shownRows()).toEqual([A, B]);
    fireEvent.click(screen.getByRole('button', { name: 'Page 2' }));
    expect(shownRows()).toEqual([21]);
    fireEvent.click(screen.getByTestId('filter-published'));
    expect(shownRows()).toEqual([31]);
  });
});

describe('CR29·C7 the page\'s side answers', () => {
  it('cr29_c7a_pills_badges_labels_and_covers_show_at_once', async () => {
    vi.mocked(researchOverview).mockResolvedValue([{ session_id: A, state: 'to_review', position: null, to_review: 2, reason: null } as SessionResearch]);
    vi.mocked(conversationsSessionBadges).mockResolvedValue([{ session_id: B, open: 1, waiting: false }] as never);
    const marked: SessionLabel = { session_id: A, product_id: 'P-A', marker: { status: 'not_printed', reset: null, has_price: true } } as unknown as SessionLabel;
    vi.mocked(labelsStatus).mockResolvedValue({ access: { state: 'allowed', reason: null }, labels: [marked] } as never);
    vi.mocked(sessionsPage).mockResolvedValue(AB);
    const view = render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(within(rowOf(A)).queryByTestId('label-pill')).not.toBeNull());
    await waitFor(() => expect(within(rowOf(B)).queryByText('1 open')).not.toBeNull());
    await waitFor(() => expect(within(rowOf(A)).queryByText('AI · 2 to review')).not.toBeNull());
    emit('picture_ready', { kind: 'cover', session_id: B, path: '/c/b.jpg' });
    await waitFor(() => expect(rowOf(B).querySelector('.row-thumb img')).toHaveAttribute('src', 'asset:///c/b.jpg'));
    view.unmount();
    vi.mocked(sessionsPage).mockReturnValue(never());
    vi.mocked(researchOverview).mockReturnValue(never());
    vi.mocked(conversationsSessionBadges).mockReturnValue(never());
    vi.mocked(labelsStatus).mockReturnValue(never());
    render(<SessionsPage navigate={() => undefined} />);
    expect(within(rowOf(A)).getByText('AI · 2 to review')).toBeInTheDocument();
    expect(within(rowOf(B)).getByText('1 open')).toBeInTheDocument();
    expect(within(rowOf(A)).getByTestId('label-pill')).toHaveTextContent('Missing price tag');
    expect(rowOf(B).querySelector('.row-thumb img')).toHaveAttribute('src', 'asset:///c/b.jpg');
  });

  it('cr29_c7b_one_row_everywhere', async () => {
    await firstVisit();
    expect(windowClient().getQueryData(qk.sessionRow(A))).toEqual(row(A, 'Alpha'));
  });
});

describe('CR29·C8 current while away', () => {
  it('cr29_c8a_a_change_while_away_is_shown_on_return', async () => {
    await firstVisit();
    vi.mocked(researchOverview).mockClear();
    vi.mocked(sessionsPage).mockResolvedValue(answer([row(A, 'Alpha two'), row(B, 'Beta')]));
    emit('session_rev', { session_id: A, rev: 9 });
    await settle();
    expect(vi.mocked(sessionsPage).mock.calls).toEqual([[pageArgs()]]);
    expect(vi.mocked(researchOverview).mock.calls).toEqual([[null]]);
    vi.mocked(sessionsPage).mockReturnValue(never());
    render(<SessionsPage navigate={() => undefined} />);
    expect(within(rowOf(A)).getByText('Alpha two')).toBeInTheDocument();
  });

  it('cr29_c8b_a_burst_away_reads_twice', async () => {
    await firstVisit();
    const first = deferred<SessionPage>();
    vi.mocked(sessionsPage).mockReturnValueOnce(first.promise).mockResolvedValue(AB);
    for (let rev = 20; rev < 25; rev += 1) emit('session_rev', { session_id: A, rev });
    await act(async () => { first.resolve(AB); await first.promise; });
    await settle();
    expect(sessionsPage).toHaveBeenCalledTimes(2);
  });

  it('cr29_c8c_listened_to_once', async () => {
    await firstVisit();
    for (let visit = 0; visit < 3; visit += 1) {
      vi.mocked(sessionsPage).mockResolvedValue(AB);
      const view = render(<SessionsPage navigate={() => undefined} />);
      await settle();
      view.unmount();
    }
    vi.mocked(sessionsPage).mockClear();
    emit('session_rev', { session_id: A, rev: 12 });
    await settle();
    expect(sessionsPage).toHaveBeenCalledTimes(1);
  });

  it('cr29_c8d_badges_and_labels_away', async () => {
    await firstVisit();
    vi.mocked(conversationsSessionBadges).mockClear();
    vi.mocked(labelsStatus).mockClear();
    emit('conversations_changed', { toasts: [], more: 0 });
    emit('labels_changed', { product_ids: ['P-A'], access: false });
    await settle();
    expect(vi.mocked(conversationsSessionBadges).mock.calls).toHaveLength(1);
    expect(vi.mocked(labelsStatus).mock.calls).toEqual([[{ session_ids: [A, B], refresh: false }]]);
  });

  it('cr29_c8e_a_cover_away', async () => {
    await firstVisit();
    emit('picture_ready', { kind: 'cover', session_id: A, path: '/c/a.jpg' });
    vi.mocked(sessionsPage).mockReturnValue(never());
    render(<SessionsPage navigate={() => undefined} />);
    expect(rowOf(A).querySelector('.row-thumb img')).toHaveAttribute('src', 'asset:///c/a.jpg');
  });
});

describe('CR29·C9 read ahead', () => {
  function photo(id: number, sessionId: number): Photo {
    return {
      id, session_id: sessionId, classification: 'unreviewed', position: null, captured_at: id * 10,
      original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
      composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
      orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
    };
  }
  function sessionView(sessionId: number, rev: number): SessionView {
    return {
      rev,
      session: { id: sessionId, item_id: null, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0,
        photo_count: 2, unreviewed_count: 2, main_count: 0, condition_count: 0, publish: null, changes: null },
      item: null, photos: [photo(sessionId * 100 + 1, sessionId), photo(sessionId * 100 + 2, sessionId)],
    } as unknown as SessionView;
  }
  const tiles = () => [...document.querySelectorAll('.photo-panel [data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));
  const callsFor = (mock: { mock: { calls: unknown[][] } }, id: number) => mock.mock.calls.filter(call => call[0] === id).length;

  beforeEach(() => {
    vi.mocked(getSessionView).mockImplementation(async id => sessionView(id, 10));
    vi.mocked(getTemplateView).mockImplementation(async () => null as never);
    vi.mocked(illustrationsList).mockImplementation(async () => ({ needs_approval: false, item_type: null, cards: [] }) as never);
  });
  async function shown() {
    vi.mocked(sessionsPage).mockResolvedValue(AB);
    const view = render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(shownRows()).toEqual([A, B]));
    return view;
  }

  it('cr29_c9a_covers_are_loaded_ahead_once', async () => {
    const loaded: string[] = [];
    vi.stubGlobal('Image', class { set src(value: string) { loaded.push(value); } });
    await firstVisit(answer([row(A, 'Alpha', '/c/c9a-a.jpg')]));
    loaded.length = 0;
    vi.mocked(sessionsPage).mockResolvedValue(answer([row(A, 'Alpha', '/c/c9a-a.jpg'), row(B, 'Beta', '/c/c9a-b.jpg')]));
    render(<SessionsPage navigate={() => undefined} />);
    await waitFor(() => expect(shownRows()).toEqual([A, B]));
    await settle();
    expect(loaded).toEqual(['asset:///c/c9a-b.jpg']);
  });

  it('cr29_c9b_a_hovered_row_is_read_ahead', async () => {
    const view = await shown();
    fireEvent.mouseEnter(rowOf(B));
    await settle();
    expect([callsFor(vi.mocked(getSessionView), B), callsFor(vi.mocked(getTemplateView), B), callsFor(vi.mocked(illustrationsList), B)]).toEqual([1, 1, 1]);
    view.unmount();
    vi.mocked(getSessionView).mockReset().mockReturnValue(never());
    vi.mocked(getTemplateView).mockReturnValue(never());
    vi.mocked(illustrationsList).mockReturnValue(never());
    render(<WorkspacePage sessionId={B} assignOpen={false} onAssignOpenChange={() => undefined} navigate={() => undefined} />);
    expect(tiles()).toEqual([B * 100 + 1, B * 100 + 2]);
    await settle();
    expect(callsFor(vi.mocked(getSessionView), B)).toBe(0);
  });

  it('cr29_c9c_nothing_twice', async () => {
    await shown();
    fireEvent.mouseEnter(rowOf(B));
    await settle();
    vi.mocked(getSessionView).mockClear();
    vi.mocked(getTemplateView).mockClear();
    vi.mocked(illustrationsList).mockClear();
    fireEvent.mouseLeave(rowOf(B));
    fireEvent.mouseEnter(rowOf(B));
    await settle();
    expect([callsFor(vi.mocked(getSessionView), B), callsFor(vi.mocked(getTemplateView), B), callsFor(vi.mocked(illustrationsList), B)]).toEqual([0, 0, 0]);
  });

  it('cr29_c9d_a_newer_revision_reads_again', async () => {
    await shown();
    fireEvent.mouseEnter(rowOf(B));
    await settle();
    vi.mocked(getSessionView).mockClear();
    vi.mocked(getTemplateView).mockClear();
    emit('session_rev', { session_id: B, rev: 20 });
    fireEvent.mouseLeave(rowOf(B));
    fireEvent.mouseEnter(rowOf(B));
    await settle();
    expect([callsFor(vi.mocked(getSessionView), B), callsFor(vi.mocked(getTemplateView), B)]).toEqual([1, 1]);
  });
});
