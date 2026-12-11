import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { PreviewDto } from '@/services/publish';

const events = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = events.handlers.get(name) ?? new Set();
    set.add(handler);
    events.handlers.set(name, set);
    return () => set.delete(handler);
  }),
}));
vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishPreview: vi.fn(), publishConfirm: vi.fn(), publishActivity: vi.fn(), publishCancel: vi.fn(),
}));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => path }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

import { PublishPopover } from '../PublishPopover';
import { publishPreview } from '@/services/publish';

function preview(sessionId: number): PreviewDto {
  return { summary: `Session ${sessionId}`, items: [{
    session_id: sessionId, name: 'Chair', sku: `C-${sessionId}`, main: [], condition: [], main_thumbnails: [], condition_thumbnails: [],
    details_filled: 0, details_total: 0, unreviewed: 0, announced_removals: [], create_item: false,
    n_withheld: 0, conflicts: [], researching: false, details_only: false, drawings_sent: 0,
    drawings_approved_now: 0, drawings_flagged_now: 0, drawings_not_ready: 0,
  }] };
}
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr42_c7f_illustrations_change_refreshes_only_the_kept_matching_preview', async () => {
  vi.mocked(publishPreview).mockImplementation(async ids => preview(ids[0]));
  render(<><PublishPopover sessionIds={[9]} onClose={() => undefined} /><PublishPopover sessionIds={[4]} onClose={() => undefined} /></>);
  await screen.findByText('Session 9');
  await screen.findByText('Session 4');
  expect(publishPreview).toHaveBeenCalledTimes(2);
  await act(async () => { events.handlers.get('illustrations_changed')?.forEach(handler => handler({ payload: { session_id: 9 } })); });
  await waitFor(() => expect(publishPreview).toHaveBeenCalledTimes(3));
  expect(vi.mocked(publishPreview).mock.calls.filter(([ids]) => ids[0] === 9)).toHaveLength(2);
  expect(vi.mocked(publishPreview).mock.calls.filter(([ids]) => ids[0] === 4)).toHaveLength(1);
});
