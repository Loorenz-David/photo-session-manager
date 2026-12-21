// SC9·C5(a) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10L` §What the photographer gets 3): a photo marked
// Check clean-up carries a small mark on its tile with its reasons as the title; an applied photo and a photo without
// a status carry none. The studio service is mocked; the tile reads through `lib/query`.
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { DndContext } from '@dnd-kit/core';
import { SortableContext } from '@dnd-kit/sortable';
import { afterEach, expect, it, vi } from 'vitest';
import type { CleanupView } from '@/services/studio';
import type { Photo } from '@/services/photos';

vi.mock('@/services/studio', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/studio')>()), cleanupGet: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset://${path}` }));

import { cleanupGet } from '@/services/studio';
import { PhotoTile, photoDragId } from '../PhotoTile';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const cleanupOf = (photoId: number, status: string | null, reasons: string[] = []): CleanupView => ({
  photo_id: photoId, enabled: true, even_override: null, evening: false, status, reasons, found: [], summary: { rollers: 0, rebuilt: 0, unresolved: 0 },
});

function photo(id: number): Photo {
  return {
    id, session_id: 5, classification: 'main', position: id, captured_at: id, original_preview_path: null, adjusted_preview_path: `/p/${id}.jpg`,
    thumbnail_path: `/p/${id}-thumb.jpg`, composition: { photo_id: id, kind: 'normal', shape: 'original', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: 'preview', origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  } as Photo;
}

function renderTiles(ids: number[]) {
  render(<DndContext><SortableContext items={ids.map(photoDragId)}>
    {ids.map(id => <PhotoTile key={id} photo={photo(id)} number={id} active={false} selected={false} variant="grid" onOpen={() => undefined} onToggleSelected={() => undefined} />)}
  </SortableContext></DndContext>);
}

const tile = (id: number) => document.querySelector<HTMLElement>(`[data-photo-id="${id}"]`)!;

it('sc9_c5a_a_check_photo_carries_the_mark_with_both_reasons_and_the_others_none', async () => {
  vi.mocked(cleanupGet).mockImplementation(async id => id === 1
    ? cleanupOf(1, 'check', ['similar_colour', 'set_region_unknown'])
    : id === 2 ? cleanupOf(2, 'applied') : cleanupOf(3, null));
  renderTiles([1, 2, 3]);
  const mark = await screen.findByText('Check clean-up');
  expect(tile(1)).toContainElement(mark);
  expect(mark).toHaveAttribute('title', 'Roller near a part of similar colour · Set outline unknown');
  await waitFor(() => expect(cleanupGet).toHaveBeenCalledTimes(3));
  expect(tile(2).querySelector('.tile-cleanup-check')).toBeNull();
  expect(tile(3).querySelector('.tile-cleanup-check')).toBeNull();
  expect(screen.getAllByText('Check clean-up')).toHaveLength(1);
});
