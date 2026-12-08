/**
 * CR30·U1 — the page view and the publish conflicts read through the window's client
 * (`plans/CR30_window_reads_one_client.md` rows CR30·C4(a)–(c); `master_plan_corrections.md` §5 QC2, QC3). The App with
 * the real workspace on the compose harness (as `cr27_page_view.test.tsx` renders the page view); `session_rev` reaches
 * the window's one listener through the harness's `announce`; reads are counted on the mocked services.
 */
// The compose harness registers the service mocks; it must be evaluated before this file's own service imports.
import { announce, openWorkspace, photo, view } from '@/features/compose/__tests__/harness';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { PreviewConflict } from '@/services/publish';

vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishPagePhotos: vi.fn(),
}));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  resolveConflict: vi.fn(async () => undefined),
}));

import { ConflictList } from '@/features/publish/ConflictList';
import { resolveConflict } from '@/services/attributes';
import { getSessionView } from '@/services/photos';
import { publishPagePhotos } from '@/services/publish';

const S = 5;
const M1 = 11, M2 = 12;
const sessionS = () => view([photo(M1, 'main', { position: 1 }), photo(M2, 'main', { position: 2 })], S);
const pageView = () => document.querySelector<HTMLElement>('[data-testid="page-view"]');
const cellIds = () => [...(pageView()?.querySelectorAll<HTMLElement>('[data-photo-id]') ?? [])].map(cell => Number(cell.getAttribute('data-photo-id')));
const press = (key: string) => act(() => { fireEvent.keyDown(window, { key }); });
const settle = () => act(() => new Promise(resolve => setTimeout(resolve, 20)));
/** The harness's item of session S (`ITEM.id`). */
const ITEM_OF_S = 50;

beforeEach(() => {
  // The photos panel remembers its view (normal / page) across runs: each test starts on the normal view.
  window.localStorage.clear();
  window.localStorage.setItem('compose.hintShown', '1');
  vi.mocked(publishPagePhotos).mockImplementation(async () => [M2, M1]);
});

describe('CR30·C4 the page view and the conflicts, kept', () => {
  it('cr30_c4a_the_page_view_shown_again_reads_nothing', async () => {
    await openWorkspace([sessionS()], S);
    await press('g');
    await waitFor(() => expect(cellIds()).toEqual([M2, M1]));
    await press('g');
    expect(pageView()).toBeNull();
    await press('g');
    // The kept page at the first render of the third: no wait for a read.
    expect(cellIds()).toEqual([M2, M1]);
    await settle();
    expect(publishPagePhotos).toHaveBeenCalledTimes(1);
    expect(publishPagePhotos).toHaveBeenCalledWith(S);
  });

  it('cr30_c4b_a_revision_of_the_session_reads_the_page_again', async () => {
    await openWorkspace([sessionS()], S);
    await press('g');
    await waitFor(() => expect(cellIds()).toEqual([M2, M1]));
    await settle();
    expect(publishPagePhotos).toHaveBeenCalledTimes(1);
    vi.mocked(publishPagePhotos).mockImplementation(async () => [M1, M2]);
    // The harness's `announce` is the Mac's change: its event and `session_rev {S, next}`.
    await act(async () => { announce({ kind: 'session_changed', session_id: S }); });
    await waitFor(() => expect(cellIds()).toEqual([M1, M2]));
    await settle();
    expect(publishPagePhotos).toHaveBeenCalledTimes(2);
  });

  it('cr30_c4c_the_conflicts_take_the_session_from_its_kept_view', async () => {
    await openWorkspace([sessionS()], S);
    await settle();
    const reads = vi.mocked(getSessionView).mock.calls.length;
    const conflict = { key: 'material', label: 'Material', prior_value: '"Oak"', prior_valid: true, prior_provenance: 'integration', suggestion: '"Pine"', confidence: 'high' } as unknown as PreviewConflict;
    const resolved = vi.fn();
    render(<ConflictList sessionId={S} conflicts={[conflict]} onResolved={resolved} />);
    expect(screen.getByText('Material')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Keep previous' }));
    await waitFor(() => expect(resolved).toHaveBeenCalledTimes(1));
    expect(resolveConflict).toHaveBeenCalledWith(ITEM_OF_S, 'material', 'keep_previous', undefined);
    expect(vi.mocked(getSessionView).mock.calls.length).toBe(reads);
  });
});
