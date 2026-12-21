/**
 * NE15·C4, C5 (`plans/NE15_source_screens.md`; book `10M` MC-ND14 §2, §4, MC-ND9 §2): the photo menu's "Develop
 * natively" and "Re-develop" (also on a selection), and the tile of a photo that needs Capture One to render. The develop
 * service is mocked; the menu reads each photo's source through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { DndContext } from '@dnd-kit/core';
import { SortableContext } from '@dnd-kit/sortable';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { DevelopView } from '@/services/develop';
import type { Photo } from '@/services/photos';

vi.mock('@/services/develop', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/develop')>(), developGet: vi.fn(), developNatively: vi.fn().mockResolvedValue([]), redevelop: vi.fn().mockResolvedValue([]),
}));
vi.mock('@/services/sessions', async importOriginal => ({ ...await importOriginal<typeof import('@/services/sessions')>(), previewUrl: (path: string) => `asset:${path}` }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { developGet, developNatively, redevelop } from '@/services/develop';
import { PhotoMenuButton, PhotoSelectionContext } from '../PhotoMenu';
import { PhotoTile, RenderErrorsContext } from '../PhotoTile';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
// Radix menus open on a primary-button pointer press (jsdom has no PointerEvent).
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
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

function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`,
    thumbnail_path: `/previews/${id}/thumb-1.jpg`,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}

const view = (id: number, source: 'capture_one' | 'native', pinned: boolean): DevelopView => ({
  photo_id: id, source, native_preview: null, capture_one_preview: null, render12: null, stale: false, by_hand: false,
  pin_state: pinned ? 'pinned' : 'following', controls: { global: {}, subject: {}, background: {} },
});

function views(list: DevelopView[]) {
  vi.mocked(developGet).mockImplementation(async id => list.find(v => v.photo_id === id)!);
}

afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openMenu(active: Photo, selection: Photo[] = []) {
  render(<PhotoSelectionContext.Provider value={selection}><PhotoMenuButton photo={active} onAction={() => undefined} /></PhotoSelectionContext.Provider>);
  fireEvent.pointerDown(screen.getByRole('button', { name: 'Photo actions' }), { button: 0, ctrlKey: false });
  await screen.findByRole('menu');
}

describe('NE15·C4 Develop natively and Re-develop in the photo menu', () => {
  it('ne15_c4a_an_unpublished_capture_one_photo_offers_develop_natively_only', async () => {
    views([view(3, 'capture_one', false)]);
    await openMenu(photo(3));
    const item = await screen.findByRole('menuitem', { name: 'Develop natively' });
    expect(screen.queryByRole('menuitem', { name: /Re-develop/ })).toBeNull();
    expect(item).not.toHaveTextContent('Published photos will show as changed');
    fireEvent.click(item);
    expect(developNatively).toHaveBeenCalledTimes(1);
    expect(developNatively).toHaveBeenCalledWith([3]);
    expect(redevelop).not.toHaveBeenCalled();
  });

  it('ne15_c4b_a_mixed_selection_sends_each_photo_to_its_own_action', async () => {
    views([view(4, 'capture_one', true), view(5, 'native', false)]);
    const published = photo(4);
    const native = photo(5);
    await openMenu(native, [published, native]);
    const develop = await screen.findByRole('menuitem', { name: /^Develop natively/ });
    expect(within(develop).getByText('Published photos will show as changed')).toBeInTheDocument();
    expect(screen.getByRole('menuitem', { name: 'Re-develop' })).toBeInTheDocument();
    fireEvent.click(develop);
    expect(developNatively).toHaveBeenCalledTimes(1);
    expect(developNatively).toHaveBeenCalledWith([4]);
    cleanup();

    await openMenu(native, [published, native]);
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Re-develop' }));
    expect(redevelop).toHaveBeenCalledTimes(1);
    expect(redevelop).toHaveBeenCalledWith(null, [5]);
    expect(developNatively).toHaveBeenCalledTimes(1);
  });
});

describe('NE15·C5 a tile that needs Capture One', () => {
  it('ne15_c5a_the_tile_says_capture_one_is_needed_and_develops_natively', async () => {
    const needs = photo(8);
    render(<DndContext><SortableContext items={['photo:8']}>
      <RenderErrorsContext.Provider value={new Map([[8, 'capture_one_needed']])}>
        <PhotoTile photo={needs} number={1} active={false} selected={false} variant="grid" onOpen={() => undefined} onToggleSelected={() => undefined} />
      </RenderErrorsContext.Provider>
    </SortableContext></DndContext>);
    expect(screen.getByText('Capture One is needed to render this photo')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Develop natively' }));
    await waitFor(() => expect(developNatively).toHaveBeenCalledTimes(1));
    expect(developNatively).toHaveBeenCalledWith([8]);
  });

  it('ne15_c5a_a_tile_without_the_error_shows_neither', () => {
    render(<DndContext><SortableContext items={['photo:9']}>
      <RenderErrorsContext.Provider value={new Map([[8, 'capture_one_needed']])}>
        <PhotoTile photo={photo(9)} number={1} active={false} selected={false} variant="grid" onOpen={() => undefined} onToggleSelected={() => undefined} />
      </RenderErrorsContext.Provider>
    </SortableContext></DndContext>);
    expect(screen.queryByText('Capture One is needed to render this photo')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Develop natively' })).toBeNull();
  });
});
