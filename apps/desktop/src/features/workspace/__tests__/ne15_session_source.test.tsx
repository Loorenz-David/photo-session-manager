/**
 * NE15·C3 (`plans/NE15_source_screens.md`; book `10M` MC-ND14 §2, `10K` ND11): a session's ⋯ menu in the sessions
 * panel switches its development source, after a dialog that says how many photos change and how many published
 * photos keep their rendering. The sessions, photos and develop services are mocked; the panel reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { DndContext } from '@dnd-kit/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DevelopView } from '@/services/develop';

vi.mock('@/services/sessions', async importOriginal => ({ ...await importOriginal<typeof import('@/services/sessions')>(), listSessions: vi.fn() }));
vi.mock('@/services/photos', async importOriginal => ({ ...await importOriginal<typeof import('@/services/photos')>(), getSessionView: vi.fn() }));
vi.mock('@/services/develop', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/develop')>(), developGet: vi.fn(), sessionSourceSet: vi.fn(),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { developGet, sessionSourceSet } from '@/services/develop';
import { getSessionView } from '@/services/photos';
import { listSessions } from '@/services/sessions';
import { SessionsPanel } from '../SessionsPanel';

const SESSION = 12;

const row = {
  id: SESSION, sku: 'SM12-211226', item_type: 'Chair', title: 'Chair', main_count: 5, condition_count: 0, unreviewed_count: 0,
  status: 'draft', label: null, progress: null, last_activity_at: 0, created_at: 0, arranged: false, cover_preview_path: null,
  cover_pending: false, publish: null, changes: null,
};

const view = (id: number, source: 'capture_one' | 'native', pinned: boolean): DevelopView => ({
  photo_id: id, source, native_preview: null, capture_one_preview: null, render12: null, stale: false, by_hand: false,
  pin_state: pinned ? 'pinned' : 'following', controls: { global: {}, subject: {}, background: {} },
});

/** The session's photos 1…n and their develop views. */
function session(views: DevelopView[]) {
  vi.mocked(getSessionView).mockResolvedValue({ session: { id: SESSION }, item: null, photos: views.map(v => ({ id: v.photo_id })), rev: 1 } as never);
  vi.mocked(developGet).mockImplementation(async id => views.find(v => v.photo_id === id)!);
}

/** A Capture One session with 5 photos, 2 of them published (held by a confirmed publish: pinned). */
const CAPTURE_ONE_SESSION = [view(1, 'capture_one', true), view(2, 'capture_one', true), view(3, 'capture_one', false), view(4, 'capture_one', false), view(5, 'capture_one', false)];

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

beforeEach(() => {
  vi.mocked(listSessions).mockResolvedValue({ groups: [{ key: 'today', label: 'Today', rows: [row] }] } as never);
  vi.mocked(sessionSourceSet).mockResolvedValue(3);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function openMenu() {
  render(<DndContext><SessionsPanel currentSessionId={1} onClose={() => undefined} /></DndContext>);
  fireEvent.pointerDown(await screen.findByRole('button', { name: 'Session actions for Chair' }), { button: 0, ctrlKey: false });
}

describe('NE15·C3 the session source switch', () => {
  it('ne15_c3a_a_capture_one_session_offers_develop_natively_and_confirms_once', async () => {
    session(CAPTURE_ONE_SESSION);
    await openMenu();
    const item = await screen.findByRole('menuitem', { name: 'Develop this session natively' });
    await waitFor(() => expect(item).not.toHaveAttribute('aria-disabled'));
    fireEvent.click(item);
    expect(await screen.findByText('3 photos will be developed natively. 2 published photos keep their rendering.')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Confirm' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(sessionSourceSet).toHaveBeenCalledTimes(1);
    expect(sessionSourceSet).toHaveBeenCalledWith(SESSION, 'native');
  });

  it('ne15_c3a_cancel_sends_nothing', async () => {
    session(CAPTURE_ONE_SESSION);
    await openMenu();
    const item = await screen.findByRole('menuitem', { name: 'Develop this session natively' });
    await waitFor(() => expect(item).not.toHaveAttribute('aria-disabled'));
    fireEvent.click(item);
    await screen.findByText('3 photos will be developed natively. 2 published photos keep their rendering.');
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(sessionSourceSet).not.toHaveBeenCalled();
  });

  it('ne15_c3b_a_native_session_offers_capture_one', async () => {
    session([view(1, 'native', false), view(2, 'native', false), view(3, 'capture_one', true)]);
    await openMenu();
    const item = await screen.findByRole('menuitem', { name: 'Develop this session with Capture One' });
    await waitFor(() => expect(item).not.toHaveAttribute('aria-disabled'));
    expect(screen.queryByRole('menuitem', { name: 'Develop this session natively' })).toBeNull();
  });
});
