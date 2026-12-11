/**
 * CR29·U1 — a session's views and drawings kept in the window's client, and an action's shown result written into it
 * (`plans/CR29_screens_kept_in_the_window.md` rows CR29·C3–C5; `master_plan_corrections.md` §5 KS1, KS2, QC3–QC5, IA8
 * v17, DS1–DS2 v17). `WorkspacePage` with its services mocked at `@/services/*`; `session_rev` and
 * `illustrations_changed` emitted through the faked subscriptions; "leave" = navigating to another session.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { Photo, SessionView } from '@/services/photos';

const delivered = vi.hoisted(() => ({
  /** The window's one `session_rev` listener (`lib/instant/changes.ts`, made once per file). */
  revisions: [] as ((event: { session_id: number; rev: number }) => void)[],
  drawings: [] as ((sessionId: number) => void)[],
}));

vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(), classifyPhoto: vi.fn(), reorderPhoto: vi.fn(), deletePhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(),
  importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(), illustrationPointsSet: vi.fn(async () => undefined), illustrationPointsReset: vi.fn(async () => undefined),
  illustrationSendBack: vi.fn(async () => undefined), illustrationKeepAsGuide: vi.fn(), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationReferenceRender: vi.fn(async () => '/r.webp'),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => {
    delivered.drawings.push(handler);
    return () => { delivered.drawings.splice(delivered.drawings.indexOf(handler), 1); };
  }),
}));
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(async () => null), refreshRemote: vi.fn(), bringBack: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(async () => ({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 })),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async (handler: (event: { session_id: number; rev: number }) => void) => { delivered.revisions.push(handler); return () => undefined; }),
  onWorkspaceEvents: vi.fn(async () => () => undefined),
  onPictureReady: vi.fn(async () => () => undefined),
  onBringBack: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined),
  onFileDrop: vi.fn(async () => () => undefined),
  onSessionsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined), onHistoryChanged: vi.fn(async () => () => undefined), onEditMenu: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/previews', () => ({ setPreviewFocus: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), adoptItem: vi.fn() }));
vi.mock('@/services/screens', () => ({ screenShown: vi.fn() }));
vi.mock('@/features/form/FormDialog', () => ({ FormDialog: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn(), dismiss: vi.fn() }) }));

import { toast } from 'sonner';
import { forgetViews } from '@/lib/instant/changes';
import { qk, useShown, windowClient } from '@/lib/query';
import { WorkspacePage } from '@/features/workspace/WorkspacePage';
import { illustrationsList } from '@/services/illustrations';
import { classifyPhoto, getSessionView } from '@/services/photos';
import { screenShown } from '@/services/screens';
import { getTemplateView } from '@/services/templates';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

function photo(id: number, sessionId: number, classification: Photo['classification'] = 'unreviewed', position: number | null = null): Photo {
  return {
    id, session_id: sessionId, classification, position, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
function sessionView(sessionId: number, photos: Photo[], rev: number): SessionView {
  return {
    rev,
    session: { id: sessionId, item_id: null, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0,
      photo_count: photos.length, unreviewed_count: photos.filter(p => p.classification === 'unreviewed').length,
      main_count: photos.filter(p => p.classification === 'main').length, condition_count: photos.filter(p => p.classification === 'condition').length, publish: null, changes: null },
    item: null, photos,
  } as unknown as SessionView;
}
const photosOf = (sessionId: number) => [photo(sessionId * 100 + 1, sessionId), photo(sessionId * 100 + 2, sessionId)];
const strip = (names: string[]): IllustrationsView => ({
  needs_approval: true, item_type: 'Sideboards',
  cards: names.map((name, index) => ({
    illustration_id: 20 + index, view_id: index + 1, name, shot: index + 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null,
    webp_path: `/data/illustrations/${name}.webp`, other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null,
  } as IllustrationCard)),
});
const never = <T,>() => new Promise<T>(() => undefined);
function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((done, fail) => { resolve = done; reject = fail; });
  return { promise, resolve, reject };
}

/** The shown session read by a part beside the workspace (QC5). */
let probed: { view: SessionView } | undefined;
function Probe({ sessionId }: { sessionId: number }) {
  probed = useShown<{ view: SessionView }>(`session:${sessionId}`);
  return null;
}
function Open({ sessionId }: { sessionId: number }) {
  return (
    <>
      <WorkspacePage sessionId={sessionId} assignOpen={false} onAssignOpenChange={() => undefined} navigate={() => undefined} />
      <Probe sessionId={sessionId} />
    </>
  );
}
const tiles = () => [...document.querySelectorAll('.photo-panel [data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));
const cards = () => screen.queryAllByRole('article').map(node => node.getAttribute('aria-label'));
const callsFor = (mock: { mock: { calls: unknown[][] } }, sessionId: number) => mock.mock.calls.filter(call => call[0] === sessionId).length;

beforeEach(() => {
  probed = undefined;
  vi.stubGlobal('Image', class { set src(_value: string) {} });
  vi.mocked(getSessionView).mockImplementation(async id => sessionView(id, photosOf(id), 5));
  vi.mocked(getTemplateView).mockImplementation(async () => null as never);
  vi.mocked(illustrationsList).mockImplementation(async () => strip([]));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.unstubAllGlobals(); });

/** Opens `sessionId` in the one workspace (a rerender is the navigation) and waits for its tiles. */
async function visit(view: ReturnType<typeof render>, sessionId: number) {
  view.rerender(<Open sessionId={sessionId} />);
  await waitFor(() => expect(tiles()).toEqual(photosOf(sessionId).map(p => p.id)));
}

describe('CR29·C3 a session\'s views kept in the client', () => {
  it('cr29_c3a_a_session_beyond_eight_shows_at_once', async () => {
    const view = render(<Open sessionId={1} />);
    await waitFor(() => expect(tiles()).toEqual(photosOf(1).map(p => p.id)));
    for (let id = 2; id <= 20; id += 1) await visit(view, id);
    vi.mocked(getSessionView).mockClear();
    vi.mocked(screenShown).mockClear();
    vi.mocked(getSessionView).mockReturnValue(never());
    vi.mocked(getTemplateView).mockReturnValue(never());
    view.rerender(<Open sessionId={1} />);
    expect(tiles()).toEqual(photosOf(1).map(p => p.id));
    await act(async () => { await new Promise(done => setTimeout(done, 20)); });
    expect(callsFor(vi.mocked(getSessionView), 1)).toBe(0);
    expect(vi.mocked(screenShown).mock.calls.filter(call => call[0] === 'session' && call[1] === 1)).toEqual([['session', 1, expect.any(Number), 'kept']]);
  });

  it('cr29_c3b_a_higher_revision_meanwhile_reads_once', async () => {
    const S = 30;
    const view = render(<Open sessionId={S} />);
    await waitFor(() => expect(tiles()).toEqual(photosOf(S).map(p => p.id)));
    await visit(view, 31);
    await waitFor(() => expect(delivered.revisions.length).toBeGreaterThan(0));
    act(() => { delivered.revisions.forEach(handler => handler({ session_id: S, rev: 7 })); });
    vi.mocked(getSessionView).mockClear();
    const later = deferred<SessionView>();
    vi.mocked(getSessionView).mockReturnValue(later.promise);
    view.rerender(<Open sessionId={S} />);
    expect(tiles()).toEqual(photosOf(S).map(p => p.id));
    await act(async () => { later.resolve(sessionView(S, [...photosOf(S), photo(S * 100 + 3, S)], 7)); await later.promise; });
    await waitFor(() => expect(tiles()).toEqual([...photosOf(S).map(p => p.id), S * 100 + 3]));
    expect(callsFor(vi.mocked(getSessionView), S)).toBe(1);
  });

  it('cr29_c3c_a_reload_forgets', async () => {
    const S = 40;
    const view = render(<Open sessionId={S} />);
    await waitFor(() => expect(tiles()).toEqual(photosOf(S).map(p => p.id)));
    view.unmount();
    forgetViews();
    vi.mocked(getSessionView).mockReturnValue(never());
    render(<Open sessionId={S} />);
    expect(document.querySelector('main.workspace[aria-busy="true"]')).not.toBeNull();
    expect(tiles()).toEqual([]);
  });
});

describe('CR29·C4 the drawings kept in the client', () => {
  it('cr29_c4a_drawings_beyond_eight_show_at_once', async () => {
    vi.mocked(illustrationsList).mockImplementation(async id => strip(id === 2 ? ['Front'] : []));
    const view = render(<Open sessionId={2} />);
    await screen.findByRole('article', { name: 'Front' });
    for (let id = 3; id <= 13; id += 1) await visit(view, id);
    expect(cards()).toEqual([]);
    vi.mocked(illustrationsList).mockReturnValue(never());
    view.rerender(<Open sessionId={2} />);
    expect(cards()).toEqual(['Front']);
  });

  it('cr29_c4b_one_read_per_open', async () => {
    const S = 50;
    vi.mocked(illustrationsList).mockReturnValue(never());
    render(<Open sessionId={S} />);
    await waitFor(() => expect(tiles()).toEqual(photosOf(S).map(p => p.id)));
    await act(async () => { await new Promise(done => setTimeout(done, 20)); });
    expect(callsFor(vi.mocked(illustrationsList), S)).toBe(1);
  });

  it('cr29_c4c_the_newest_read_wins', async () => {
    const S = 60;
    const first = deferred<IllustrationsView>();
    const second = deferred<IllustrationsView>();
    vi.mocked(illustrationsList).mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
    render(<Open sessionId={S} />);
    await waitFor(() => expect(tiles()).toEqual(photosOf(S).map(p => p.id)));
    await waitFor(() => expect(delivered.drawings.length).toBeGreaterThan(0));
    act(() => { delivered.drawings.forEach(handler => handler(S)); });
    expect(callsFor(vi.mocked(illustrationsList), S)).toBe(2);
    await act(async () => { second.resolve(strip(['Front', 'Side'])); await second.promise; });
    await waitFor(() => expect(cards()).toEqual(['Front', 'Side']));
    await act(async () => { first.resolve(strip(['Front'])); await first.promise; });
    expect(cards()).toEqual(['Front', 'Side']);
  });
});

describe('CR29·C5 an action\'s shown result in the client', () => {
  const S = 70;
  const P1 = 7001;
  const P2 = 7002;
  const P3 = 7003;
  const classOf = (id: number) => probed?.view.photos.find(p => p.id === id)?.classification;
  const press = (key: string) => act(() => { fireEvent.keyDown(window, { key }); });
  const choose = (id: number) => { fireEvent.click(document.querySelector(`.photo-panel [data-photo-id="${id}"]`)!); };

  /** A small fake Mac: classification per photo and a revision that grows by one per stored step. */
  const mac = { photos: new Map<number, Photo['classification']>(), rev: 10 };
  const macView = () => sessionView(S, [P1, P2, P3].map(id => photo(id, S, mac.photos.get(id)!)), mac.rev);
  beforeEach(() => {
    mac.photos = new Map([[P1, 'unreviewed'], [P2, 'unreviewed'], [P3, 'unreviewed']]);
    mac.rev = 10;
    vi.mocked(getSessionView).mockImplementation(async () => macView());
  });
  async function open() {
    render(<Open sessionId={S} />);
    await waitFor(() => expect(tiles()).toEqual([P1, P2, P3]));
  }

  it('cr29_c5a_the_action_shows_in_the_client_before_its_answer', async () => {
    await open();
    vi.mocked(classifyPhoto).mockReturnValue(never());
    choose(P1);
    press('c');
    await waitFor(() => expect(classOf(P1)).toBe('condition'));
    expect(screen.getByRole('region', { name: 'Condition' }).querySelector(`[data-photo-id="${P1}"]`)).not.toBeNull();
    expect(classifyPhoto).toHaveBeenCalledOnce();
  });

  it('cr29_c5b_a_refusal_rolls_back_only_it', async () => {
    await open();
    const answers: ReturnType<typeof deferred<{ rev: number }>>[] = [];
    vi.mocked(classifyPhoto).mockImplementation((id, to) => {
      const answer = deferred<{ rev: number }>();
      answers.push(answer);
      return answer.promise.then(() => {
        mac.photos.set(id, to as Photo['classification']);
        mac.rev += 1;
        return { sessions: [], active_photo_id: null, rev: mac.rev };
      }) as never;
    });
    choose(P1); press('c');
    choose(P2); press('c');
    choose(P3); press('a');
    await waitFor(() => expect([classOf(P1), classOf(P2), classOf(P3)]).toEqual(['condition', 'condition', 'main']));
    await act(async () => { answers[0].resolve({ rev: 11 }); });
    await waitFor(() => expect(answers).toHaveLength(2));
    await act(async () => { answers[1].reject(new Error('refused')); });
    await waitFor(() => expect(answers).toHaveLength(3));
    await waitFor(() => expect([classOf(P1), classOf(P2), classOf(P3)]).toEqual(['condition', 'unreviewed', 'main']));
    expect(toast.error).toHaveBeenCalledTimes(1);
  });

  it('cr29_c5c_with_nothing_pending_shown_is_stored', async () => {
    await open();
    expect(probed?.view).toBeDefined();
    expect(probed?.view).toBe(windowClient().getQueryData(qk.sessionView(S)));
  });
});
