/**
 * CR30·U3 row C11(a) — the search window reads through its own client (QC1: one client per webview; this test's
 * `windowClient()` stands for the search window's) and a save's answer updates its saved pages (QC7). Mocks and fixtures
 * copied from `a12_search_window.test.tsx`.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Definition, Form, FormField } from '@/services/attributes';
import type { Photo, SessionView } from '@/services/photos';
import type { LensEvent, PageEvent } from '@/services/search';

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
  onSearchEvents: vi.fn(),
}));
vi.mock('@/services/photos', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/photos')>()), getSessionView: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/attributes')>()), getForm: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset://${path}` }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn(), message: vi.fn() }) }));
vi.mock('@/components/ui/sonner', () => ({ Toaster: () => null }));

import { SearchWindow } from '@/features/search/SearchWindow';
import { getForm } from '@/services/attributes';
import { getSessionView } from '@/services/photos';
import * as search from '@/services/search';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const SESSION = 3;
const ITEM_ID = 7;

function photo(id: number, classification: Photo['classification'], position: number, path: string | null = `/previews/${id}.jpg`): Photo {
  return {
    id,
    session_id: SESSION,
    classification,
    position,
    captured_at: id,
    original_preview_path: null,
    adjusted_preview_path: path,
    thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: null,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
  };
}

function def(key: string, label: string, core_type = 'text', writable = true): Definition {
  return { integration: 'shopify', key, label, core_type, choices: [], validations: '{}', group: 'details', description: null, writable };
}
function field(definition: Definition): FormField {
  return { definition, value: null, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
}

const FIELDS = [field(def('custom.wood', 'Wood')), field(def('custom.designer', 'Designer')), field(def('custom.manufacturer', 'Manufacturer')), field(def('custom.photos', 'Damage photos', 'media_list'))];

const VIEW: SessionView = {
  rev: 0,
  session: { id: SESSION, item_id: ITEM_ID, published_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, arranged_at: null, photo_count: 3, unreviewed_count: 0, main_count: 2, condition_count: 1, publish: null, changes: null },
  item: { id: ITEM_ID, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Sideboard', title: 'Teak sideboard', origin: 'local', external_id: null, created_at: 0, updated_at: 0 },
  photos: [photo(11, 'main', 1), photo(12, 'main', 2), photo(13, 'condition', 1)],
};

type Handlers = { page: (event: PageEvent) => void; lens: (event: LensEvent) => void; photo: (photoId: number) => void };
let handlers: Handlers;

beforeEach(() => {
  vi.mocked(search.researchMatches).mockResolvedValue([]);
  vi.mocked(search.visualSearch).mockResolvedValue([]);
  vi.mocked(search.savedPages).mockResolvedValue([]);
  vi.mocked(search.lensResults).mockResolvedValue(false);
  vi.mocked(search.readSelection).mockResolvedValue({ selection: null, refused: null });
  vi.mocked(getSessionView).mockResolvedValue(VIEW);
  vi.mocked(getForm).mockResolvedValue({ item_id: ITEM_ID, item_type: 'Sideboard', groups: [{ group: 'details', fields: FIELDS, filled: 0, total: 4 }] } as unknown as Form);
  vi.mocked(search.onSearchEvents).mockImplementation(async (_session, next) => {
    handlers = next;
    return () => undefined;
  });
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.useRealTimers();
});

async function renderWindow(photoId = 11) {
  render(<SearchWindow sessionId={SESSION} initialPhotoId={photoId} />);
  await waitFor(() => expect(screen.getByText('VF-0042', { exact: false })).toBeInTheDocument());
  await waitFor(() => expect(handlers).toBeDefined());
}

it('cr30_c11a_the_search_window_reads_saved_pages_at_mount_and_after_a_save', async () => {
  const first = { id: 1, url: 'https://e1.example/a', title: 'A', saved_at: 1 };
  const saved = { id: 2, url: 'https://e2.example/b', title: 'Kai K sideboard', saved_at: 2 };
  vi.mocked(search.savedPages).mockResolvedValueOnce([first]).mockResolvedValue([first, saved]);
  vi.mocked(search.savePage).mockResolvedValue(saved);
  await renderWindow();
  const tabs = await screen.findByLabelText('Saved pages');
  expect(within(tabs).getByText('e1.example')).toBeInTheDocument();
  expect(search.savedPages).toHaveBeenCalledTimes(1);
  expect(search.savedPages).toHaveBeenCalledWith(ITEM_ID);
  act(() => handlers.page({ session_id: SESSION, tab: 1, url: 'https://e2.example/b', title: 'Kai K sideboard', loading: false }));
  fireEvent.click(screen.getByRole('button', { name: /Save page/ }));
  await waitFor(() => expect(search.savedPages).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(within(screen.getByLabelText('Saved pages')).getByText('e2.example')).toBeInTheDocument());
  expect(within(screen.getByLabelText('Saved pages')).getByText('e1.example')).toBeInTheDocument();
  expect(search.savePage).toHaveBeenCalledTimes(1);
});
