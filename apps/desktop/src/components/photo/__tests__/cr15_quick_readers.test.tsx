// CR15·U1 rows CR15·C2 (corrections master plan §5 QP4 v9; book 10J LV-D24 (3)): the Mac's hover peek and the search
// window's pinned photo show what a photo shows: adjusted → quick → embedded JPEG.
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo, SessionView } from '@/services/photos';

vi.mock('@/services/search', () => ({
  openSearchWindow: vi.fn(async () => undefined),
  placeBrowser: vi.fn(async () => undefined),
  goTo: vi.fn(async () => undefined),
  browserStep: vi.fn(async () => undefined),
  startLens: vi.fn(async () => undefined),
  giveUpLens: vi.fn(async () => undefined),
  lensResults: vi.fn(async () => false),
  readSelection: vi.fn(async () => ({ selection: null, refused: null })),
  researchMatches: vi.fn(async () => []),
  visualSearch: vi.fn(async () => []),
  savedPages: vi.fn(async () => []),
  savePage: vi.fn(),
  removePage: vi.fn(async () => undefined),
  putText: vi.fn(async () => ({ stored: {}, previous: null })),
  putBack: vi.fn(async () => undefined),
  putValue: vi.fn(),
  zoomPage: vi.fn(async () => 1),
  closeTab: vi.fn(async () => undefined),
  openAiReview: vi.fn(async () => undefined),
  askAi: vi.fn(async () => ({ suggested: [], not_written: [], answer: null, found: [], cost_micro_usd: 0 })),
  onSearchEvents: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/photos', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/photos')>()), getSessionView: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/attributes')>()), getForm: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset:${path}` }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn(), message: vi.fn() }) }));
vi.mock('@/components/ui/sonner', () => ({ Toaster: () => null }));

import { PhotoPeek } from '@/components/photo/PhotoPeek';
import { SearchWindow } from '@/features/search/SearchWindow';
import { getForm } from '@/services/attributes';
import type { Form } from '@/services/attributes';
import { getSessionView } from '@/services/photos';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const SESSION = 3;

function photo(id: number, paths: Partial<Pick<Photo, 'adjusted_preview_path' | 'quick_preview_path' | 'original_preview_path'>>): Photo {
  return {
    id,
    session_id: SESSION,
    classification: 'main',
    position: 1,
    captured_at: id,
    original_preview_path: '/o.jpg',
    adjusted_preview_path: null,
    thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: null,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: '/q/51.jpg',
    exposure_id: null,
    ...paths,
  };
}

function view(p: Photo): SessionView {
  return {
    rev: 0,
    session: { id: SESSION, item_id: 7, published_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, arranged_at: null, photo_count: 1, unreviewed_count: 0, main_count: 1, condition_count: 0, publish: null, changes: null },
    item: { id: 7, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Sideboard', title: 'Teak sideboard', origin: 'local', external_id: null, created_at: 0, updated_at: 0 },
    photos: [p],
  };
}

beforeEach(() => {
  vi.mocked(getForm).mockResolvedValue({ item_id: 7, item_type: 'Sideboard', groups: [] } as unknown as Form);
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.useRealTimers();
});

it('cr15_c2a_the_hover_peek_shows_the_quick_picture_before_the_embedded_jpeg', async () => {
  vi.useFakeTimers();
  render(
    <PhotoPeek photo={photo(51, { adjusted_preview_path: null, quick_preview_path: '/q/51.jpg', original_preview_path: '/o.jpg' })} label="1">
      <button type="button">Photo 1</button>
    </PhotoPeek>,
  );
  fireEvent.pointerEnter(screen.getByRole('button', { name: 'Photo 1' }));
  await act(async () => {
    await vi.advanceTimersByTimeAsync(400);
  });
  const img = document.querySelector('[data-photo-peek] img');
  expect(img).not.toBeNull();
  expect(img).toHaveAttribute('src', 'asset:/q/51.jpg');
});

it('cr15_c2b_the_pinned_photo_shows_the_quick_picture_then_the_adjusted_preview', async () => {
  vi.mocked(getSessionView).mockResolvedValue(view(photo(51, { adjusted_preview_path: null })));
  render(<SearchWindow sessionId={SESSION} initialPhotoId={51} />);
  await waitFor(() => expect(screen.getByTestId('pinned-photo')).toBeInTheDocument());
  expect(within(screen.getByTestId('pinned-photo')).getByRole('img')).toHaveAttribute('src', 'asset:/q/51.jpg');
  cleanup();

  vi.mocked(getSessionView).mockResolvedValue(view(photo(51, { adjusted_preview_path: '/a.jpg' })));
  render(<SearchWindow sessionId={SESSION} initialPhotoId={51} />);
  await waitFor(() => expect(screen.getByTestId('pinned-photo')).toBeInTheDocument());
  expect(within(screen.getByTestId('pinned-photo')).getByRole('img')).toHaveAttribute('src', 'asset:/a.jpg');
});
