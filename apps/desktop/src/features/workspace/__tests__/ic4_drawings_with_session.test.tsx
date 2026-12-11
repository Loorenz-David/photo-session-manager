import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { Photo } from '@/services/photos';

/**
 * IC4·C10 (master plan illustrator §5 DS1–DS3; book 08D §17 item 2): the drawings are asked when the session opens,
 * a session seen before shows its last drawings at once, each answer's drawings are loaded ahead once, and a session
 * never seen shows no other session's cards.
 */
const changed = vi.hoisted(() => ({ handlers: [] as ((sessionId: number) => void)[] }));

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(), illustrationPointsSet: vi.fn(async () => undefined), illustrationPointsReset: vi.fn(async () => undefined),
  illustrationSendBack: vi.fn(async () => undefined), illustrationKeepAsGuide: vi.fn(), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => {
    changed.handlers.push(handler);
    return () => undefined;
  }),
}));
vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(),
  classifyPhoto: vi.fn(), reorderPhoto: vi.fn(), deletePhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(), importPhotos: vi.fn(),
  assignUnassigned: vi.fn(), pickImportFiles: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(async () => ({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 })), activeSession: vi.fn(async () => null),
  createSession: vi.fn(), activateSession: vi.fn(async () => undefined), deactivateSession: vi.fn(async () => undefined),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
vi.mock('@/services/camera', () => ({ cameraStatus: vi.fn(async () => ({ state: 'disconnected' })), cameraRetry: vi.fn() }));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async () => () => undefined),
  onSessionsChanged: vi.fn(async () => () => undefined),
  onCameraStatus: vi.fn(async () => () => undefined),
  onWorkspaceEvents: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined),
  onFileDrop: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined), onHistoryChanged: vi.fn(async () => () => undefined), onEditMenu: vi.fn(async () => () => undefined),
}));

import App from '@/App';
import { illustrationsList } from '@/services/illustrations';
import { getSessionView } from '@/services/photos';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
/** Every `new Image().src` the app set, and how many card images were on screen at that moment. */
let created: { src: string; cardsShown: number }[] = [];
beforeEach(() => {
  created = [];
  changed.handlers = [];
  vi.stubGlobal('Image', class {
    set src(value: string) { created.push({ src: value, cardsShown: document.querySelectorAll('.dimension-card-image').length }); }
  });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.unstubAllGlobals(); window.location.hash = ''; });

function card(partial: Partial<IllustrationCard>): IllustrationCard {
  return {
    illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null, webp_path: '/data/illustrations/ab/p1.webp',
    other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: 11, style_note: null, ...partial,
  };
}
const front = card({});
const side = card({ illustration_id: 22, view_id: 2, name: 'Side', shot: 2, webp_path: '/data/illustrations/cd/p2.webp', source_photo_id: 12 });
const strip = (cards: IllustrationCard[]): IllustrationsView => ({ needs_approval: true, item_type: 'Sideboards', cards });
const never = <T,>() => new Promise<T>(() => undefined);
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}

function photo(id: number, sessionId: number): Photo {
  return {
    id, session_id: sessionId, classification: 'main', position: id, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
function panel(sessionId: number) {
  return (
    <PhotoPanel photos={[photo(11, sessionId), photo(12, sessionId)]} templateView={null} sessionId={sessionId} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />
  );
}
const shownCards = () => screen.queryAllByRole('article').map(node => node.getAttribute('aria-label'));
const cardImage = (name: string) => within(screen.getByRole('article', { name })).getByRole('img', { name: `${name} drawing` });

it('ic4_c10a_opening_a_session_asks_its_drawings', async () => {
  vi.mocked(getSessionView).mockReturnValue(never());
  list.mockReturnValue(never());
  window.location.hash = '#/session/7';
  render(<App />);
  await waitFor(() => expect(list).toHaveBeenCalledWith(7));
  // The photos never came, and still the drawings were asked — once.
  await act(async () => { await new Promise(done => setTimeout(done, 50)); });
  expect(getSessionView).toHaveBeenCalledWith(7);
  expect(list).toHaveBeenCalledTimes(1);
});

it('ic4_c10b_a_session_seen_before_shows_its_drawings_at_once', async () => {
  list.mockResolvedValueOnce(strip([front, side]));
  const shown = render(panel(7));
  await screen.findByRole('article', { name: 'Side' });
  list.mockReturnValueOnce(never());
  shown.rerender(panel(8));
  await waitFor(() => expect(list).toHaveBeenLastCalledWith(8));
  const later = deferred<IllustrationsView>();
  list.mockReturnValueOnce(later.promise);
  shown.rerender(panel(7));
  // At once: no answer has come for this opening yet.
  expect(shownCards()).toEqual(['Front', 'Side']);
  expect(cardImage('Front')).toHaveAttribute('src', 'asset:///data/illustrations/ab/p1.webp');
  expect(cardImage('Side')).toHaveAttribute('src', 'asset:///data/illustrations/cd/p2.webp');
  await act(async () => { later.resolve(strip([front])); await later.promise; });
  await waitFor(() => expect(shownCards()).toEqual(['Front']));
});

it('ic4_c10c_each_drawing_is_loaded_ahead_once', async () => {
  const answer = strip([front, side, card({ illustration_id: null, view_id: 3, name: 'Top', webp_path: null, state: 'waiting' })]);
  list.mockResolvedValue(answer);
  render(panel(7));
  await screen.findByRole('article', { name: 'Side' });
  expect(created.map(image => image.src)).toEqual(['asset:///data/illustrations/ab/p1.webp', 'asset:///data/illustrations/cd/p2.webp']);
  expect(created.map(image => image.cardsShown)).toEqual([0, 0]);
  // A second answer with the same drawings loads none again.
  await waitFor(() => expect(changed.handlers.length).toBeGreaterThan(0));
  await act(async () => { changed.handlers.forEach(handler => handler(7)); });
  await waitFor(() => expect(list).toHaveBeenCalledTimes(2));
  await act(async () => { await Promise.resolve(); });
  expect(created).toHaveLength(2);
});

it('ic4_c10d_a_session_never_seen_shows_no_other_sessions_cards', async () => {
  list.mockResolvedValueOnce(strip([front, side]));
  const shown = render(panel(7));
  await screen.findByRole('article', { name: 'Front' });
  list.mockReturnValueOnce(never());
  shown.rerender(panel(8));
  expect(shownCards()).toEqual([]);
  await waitFor(() => expect(list).toHaveBeenLastCalledWith(8));
  expect(shownCards()).toEqual([]);
});
