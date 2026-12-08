import '@testing-library/jest-dom/vitest';
import { cleanup, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Photo, SessionView } from '@/services/photos';

vi.mock('@/services/photos', () => ({ getSessionView: vi.fn(), classifyPhoto: vi.fn(), reorderPhoto: vi.fn(), deletePhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(), importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn() }));
vi.mock('@/services/sessions', async original => ({
  ...(await original<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(), activeSession: vi.fn(), createSession: vi.fn(),
  activateSession: vi.fn(), deactivateSession: vi.fn(), previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
vi.mock('@/services/camera', () => ({ cameraStatus: vi.fn(), cameraRetry: vi.fn() }));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined),
  onCameraStatus: vi.fn(async () => () => undefined), onWorkspaceEvents: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined), onFileDrop: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined), onHistoryChanged: vi.fn(async () => () => undefined), onEditMenu: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/screens', () => ({ screenShown: vi.fn() }));

import App from '@/App';
import { preloadSession } from '@/features/workspace/preload';
import { getSessionView } from '@/services/photos';
import { activateSession, activeSession, listSessions } from '@/services/sessions';
import { cameraStatus } from '@/services/camera';

Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

function photo(id: number, classification: Photo['classification'], extra: Partial<Photo> = {}): Photo {
  return {
    id, session_id: 28, classification, position: null, captured_at: id * 10,
    original_preview_path: `/p/${id}/original`, adjusted_preview_path: `/p/${id}/adjusted`,
    thumbnail_path: `/p/${id}/thumb`, quick_preview_path: null, exposure_id: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, ...extra,
  };
}
function view(photos: Photo[]): SessionView {
  return {
    rev: 1,
    session: { id: 28, item_id: null, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0,
      dirty: false, last_activity_at: 0, created_at: 0, photo_count: photos.length,
      unreviewed_count: photos.filter(p => p.classification === 'unreviewed').length,
      main_count: photos.filter(p => p.classification === 'main').length,
      condition_count: photos.filter(p => p.classification === 'condition').length,
      publish: null, changes: null },
    item: null, photos,
  };
}

beforeEach(() => {
  vi.mocked(listSessions).mockResolvedValue({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 });
  vi.mocked(activeSession).mockResolvedValue(null);
  vi.mocked(cameraStatus).mockResolvedValue({ kind: 'connected', name: 'Sony', link: 'cable' });
  vi.mocked(activateSession).mockResolvedValue();
  window.location.hash = '#/';
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('CR28 open and pictures ahead', () => {
  it('C5(e) shows the session tiles while activation never settles', async () => {
    vi.mocked(activateSession).mockImplementation(() => new Promise(() => undefined));
    vi.mocked(getSessionView).mockResolvedValue(view([photo(1, 'main'), photo(2, 'unreviewed')]));
    window.location.hash = '#/session/28';
    render(<App />);
    await waitFor(() => expect(document.querySelectorAll('.photo-panel [data-photo-id]').length).toBe(2));
  });

  it('C7(a) loads tile pictures in display order, then active and next stage pictures', () => {
    const srcs: string[] = [];
    const prior = globalThis.Image;
    globalThis.Image = class { set src(value: string) { srcs.push(value); } } as typeof Image;
    try {
      preloadSession(view([
        photo(281, 'main'), photo(282, 'main'),
        photo(283, 'unreviewed', { thumbnail_path: null, adjusted_preview_path: null, quick_preview_path: '/p/283/quick' }),
        photo(284, 'condition'), photo(285, 'unreviewed'),
      ]));
      expect(srcs).toEqual([
        'asset:///p/281/thumb', 'asset:///p/282/thumb', 'asset:///p/283/quick', 'asset:///p/285/thumb', 'asset:///p/284/thumb',
        'asset:///p/285/adjusted',
      ]);
    } finally { globalThis.Image = prior; }
  });

  it('C7(b) loads each URL only once across leave and reopen', () => {
    const srcs: string[] = [];
    const prior = globalThis.Image;
    globalThis.Image = class { set src(value: string) { srcs.push(value); } } as typeof Image;
    try {
      const session = view([photo(286, 'main'), photo(287, 'unreviewed')]);
      preloadSession(session);
      const first = srcs.slice();
      preloadSession(session);
      expect(srcs).toEqual(first);
    } finally { globalThis.Image = prior; }
  });
});
