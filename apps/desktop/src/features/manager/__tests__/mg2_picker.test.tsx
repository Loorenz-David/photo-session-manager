import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkSettings } from '@/services/work';

// MG2·U3 (plan MG2_settings_page; book 09D card 1; master_plan_manager.md §4.9, §6 D7): the header's "Who's shooting?"
// picker. Rows MG2·C8–C10, at `<Header />` in its two variants (the Sessions page and a session); the commands are
// mocked at `services/work.ts`, the Mac's messages at Tauri's `listen`.

const events = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = events.handlers.get(name) ?? new Set();
    set.add(handler);
    events.handlers.set(name, set);
    return () => set.delete(handler);
  }),
}));
vi.mock('@tauri-apps/api/webview', () => ({ getCurrentWebview: () => ({ onDragDropEvent: vi.fn(async () => () => undefined) }) }));
vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(), workSettingsSave: vi.fn(), workKeySet: vi.fn(), workKeyClear: vi.fn(), workTest: vi.fn(),
  workWorkers: vi.fn(), workPauseReasons: vi.fn(), workPhotographerSet: vi.fn(),
}));
vi.mock('@/services/sessions', () => ({ sessionRow: vi.fn(async () => null), arrangeNext: vi.fn() }));
vi.mock('@/services/research', () => ({ researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/features/publish/usePublish', () => ({ usePublish: () => ({ failedCount: 0, label: null, notifications: [], refresh: async () => undefined }) }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('@/features/sessions/DeleteSession', () => ({ SessionActionsMenu: () => null }));
vi.mock('@/features/labels/useSessionLabels', () => ({ useSessionLabels: () => ({ labels: new Map(), access: false }) }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => <span data-testid="camera-dot" /> }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), loading: vi.fn() } }));

import { Header } from '@/features/shell/Header';
import { qk, windowClient } from '@/lib/query';
import { workPhotographerSet, workSettingsGet } from '@/services/work';

const A = { worker_id: 'wrk-a', username: 'photographer-a' };
const B = { worker_id: 'wrk-b', username: 'photographer-b' };
const SETTINGS: WorkSettings = {
  enabled: false, server: 'https://manager.test', wake_server: 'https://wake.test', photographers: [A, B], current: null,
  pause_reason: null, idle_minutes: 10, key_stored: true,
  status: { connection: 'configured', detail: null, off: null, wake_refused: false }, held: [],
};

/** The settings the Mac holds in this test. */
let held: WorkSettings;
beforeEach(() => {
  held = SETTINGS;
  vi.mocked(workSettingsGet).mockImplementation(async () => held);
  vi.mocked(workPhotographerSet).mockImplementation(async workerId => (held = { ...held, current: workerId }));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); events.handlers.clear(); });

/** The header of the Sessions page (`session` undefined) or of a session. */
function header(session?: number) {
  return render(<Header sessionId={session} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />);
}
/** A click as the pointer makes it: Radix menus open on the press, not on the click (jsdom has no PointerEvent, so
 *  the press is a mouse event of that type, which carries the button). */
function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
async function menuOf(button: HTMLElement) {
  press(button);
  return screen.findByRole('menu');
}
function workChanged() {
  act(() => { events.handlers.get('work_changed')?.forEach(handler => handler({ payload: null })); });
}

it('mg2_c8a_nobody_chosen', async () => {
  for (const session of [undefined, 5]) {
    const shown = header(session);
    const button = await screen.findByRole('button', { name: "Who's shooting?" });
    // Before the camera dot, in both headers.
    expect(button.compareDocumentPosition(screen.getByTestId('camera-dot')) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const menu = await menuOf(button);
    expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['photographer-a', 'photographer-b', 'Nobody']);
    shown.unmount();
    cleanup();
  }
  expect(workPhotographerSet).not.toHaveBeenCalled();
});

it('mg2_c8b_picking', async () => {
  // The pick's own answer never comes: the button changes because the Mac said `work_changed`.
  vi.mocked(workPhotographerSet).mockImplementation(workerId => { held = { ...held, current: workerId }; return new Promise(() => undefined); });
  header();
  const menu = await menuOf(await screen.findByRole('button', { name: "Who's shooting?" }));
  fireEvent.click(within(menu).getByRole('menuitem', { name: 'photographer-b' }));
  expect(vi.mocked(workPhotographerSet).mock.calls).toEqual([['wrk-b']]);
  expect(screen.queryByRole('button', { name: 'photographer-b' })).toBeNull();
  workChanged();
  expect(await screen.findByRole('button', { name: 'photographer-b' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: "Who's shooting?" })).toBeNull();
  expect(workPhotographerSet).toHaveBeenCalledTimes(1);
});

it('mg2_c9a_remembered', async () => {
  held = { ...SETTINGS, current: 'wrk-a' };
  header();
  expect(await screen.findByRole('button', { name: 'photographer-a' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: "Who's shooting?" })).toBeNull();
  expect(workPhotographerSet).not.toHaveBeenCalled();
});

it('mg2_c9b_nobody', async () => {
  held = { ...SETTINGS, current: 'wrk-a' };
  header();
  const menu = await menuOf(await screen.findByRole('button', { name: 'photographer-a' }));
  fireEvent.click(within(menu).getByRole('menuitem', { name: 'Nobody' }));
  expect(vi.mocked(workPhotographerSet).mock.calls).toEqual([[null]]);
  expect(await screen.findByRole('button', { name: "Who's shooting?" })).toBeInTheDocument();
});

it('mg2_c10a_absent_without_photographers', async () => {
  held = { ...SETTINGS, photographers: [] };
  for (const session of [undefined, 5]) {
    const shown = header(session);
    // The settings have answered and are kept (the camera dot's neighbour would be there by now).
    await waitFor(() => expect(windowClient().getQueryData(qk.workSettings())).toEqual(held));
    await act(async () => { await Promise.resolve(); });
    expect(screen.getByTestId('camera-dot')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: "Who's shooting?" })).toBeNull();
    expect(screen.queryByRole('button', { name: /photographer/ })).toBeNull();
    shown.unmount();
    cleanup();
    vi.mocked(workSettingsGet).mockClear();
    const { forgetViews } = await import('@/lib/instant/changes');
    forgetViews();
  }
});
