/**
 * MT2·C2, MT2·C4 — the popup host, its header and the ⋯ tape menu (`plans/MT2_mac_measuring.md` U1; book 10I §The design
 * "Mac", MC-MT5, MC-MT6, MC-MT11). Services mocked; the run's messages are driven through the mocked
 * `onMeasuringChanged`, as the window bridge receives them. `App` (C2(c)) with its heavy parts mocked, as
 * `cr30_active_session.test.tsx` mounts it.
 */
import '@testing-library/jest-dom/vitest';
import { StrictMode } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/dimensionGuide', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/dimensionGuide')>()), dimensionGuideGet: vi.fn(() => new Promise(() => undefined)) }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));
// App's own parts (C2(c)): only its mount is under test.
vi.mock('@/services/conversations', () => ({
  conversationsCounts: vi.fn(async () => ({ here: 0, elsewhere: 0 })), conversationsList: vi.fn(async () => []), conversationsSettingsGet: vi.fn(async () => ({ sound: true })),
  conversationsSettingsSave: vi.fn(), conversationsSessionBadges: vi.fn(async () => []), conversationGet: vi.fn(), conversationThread: vi.fn(),
  conversationMarkRead: vi.fn(), conversationAttachable: vi.fn(), conversationReply: vi.fn(), conversationRetry: vi.fn(), conversationDiscard: vi.fn(), conversationMarkAnswered: vi.fn(),
}));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined), onCameraStatus: vi.fn(async () => () => undefined),
  onWorkspaceEvents: vi.fn(async () => () => undefined), onPictureReady: vi.fn(async () => () => undefined), onBringBack: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined), onFileDrop: vi.fn(async () => () => undefined), onResearchChanged: vi.fn(async () => () => undefined),
  onConversationsChanged: vi.fn(async () => () => undefined), onCaptureNotTaken: vi.fn(async () => () => undefined), onPhoneOpenedSession: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/remote', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/remote')>()), getRemote: vi.fn(), refreshRemote: vi.fn(async () => undefined), bringBack: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(() => new Promise(() => undefined)), sessionsPage: vi.fn(() => new Promise(() => undefined)), arrangeNext: vi.fn(),
  activeSession: vi.fn(async () => null), activateSession: vi.fn(async () => undefined), deactivateSession: vi.fn(async () => undefined), sessionFilesMisplaced: vi.fn(async () => 0),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(() => new Promise(() => undefined)), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined),
  onEditMenu: vi.fn(async () => () => undefined), onHistoryChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/search', () => ({ onOpenAiReview: vi.fn(async () => () => undefined) }));
vi.mock('@/services/writer', () => ({ writerRequest: vi.fn(async () => undefined) }));
vi.mock('@/services/research', () => ({ researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/work', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/work')>()), workTargetReport: vi.fn(async () => undefined), workInput: vi.fn(async () => undefined) }));
vi.mock('@/services/health', () => ({ getHealth: vi.fn(() => new Promise(() => undefined)), getAppPaths: vi.fn(() => new Promise(() => undefined)) }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(() => new Promise(() => undefined)), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/features/shell/Header', () => ({ Header: () => null }));
vi.mock('@/features/sessions/SessionsPage', () => ({ SessionsPage: () => null }));
vi.mock('@/features/sessions/NewSessionDialog', () => ({ NewSessionDialog: () => null }));
vi.mock('@/features/publish/usePublish', () => ({ usePublish: () => ({ failedCount: 0, label: null, notifications: [], refresh: async () => undefined }) }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null, useTheme: () => ['light', () => undefined] }));
vi.mock('@/components/ui/sonner', () => ({ Toaster: () => null }));

import { toast } from 'sonner';
import App from '@/App';
import { measuringBack, measuringClose, measuringWindowLoaded, tapeReconnect } from '@/services/measuring';
import { qk, windowClient } from '@/lib/query';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, stepOf, tapeOf } from './fixtures';
import { emitMeasuring, measuringEvents, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

beforeEach(() => { window.location.hash = ''; });
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

/** The host mounted and the window's bridge listening (its first read stays pending). */
async function host() {
  render(<MeasuringHost />);
  await waitFor(() => expect(measuringEvents.measuring.length).toBeGreaterThan(0));
}
const send = (snapshot: ReturnType<typeof snapshotOf>) => act(() => emitMeasuring(snapshot));

const DIMENSIONS = { page: 'dimensions' as const, phase: 'ready' as const, position: { key: 'width', entry: null }, steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 };

describe('MT2·C2 the popup host and its header', () => {
  it('mt2_c2a_the_popup_follows_the_macs_view_of_the_run', async () => {
    await host();
    await send(snapshotOf({ rev: 10, run: { views: { mac: true, phones: [] }, header: { item_type: 'Dining table', id_line: '4412' } } }));
    expect(screen.getByRole('dialog', { name: 'Dining table' })).toBeInTheDocument();
    await send(snapshotOf({ rev: 11, run: { views: { mac: false, phones: [3] } } }));
    expect(screen.queryByRole('dialog')).toBeNull();
    await send(snapshotOf({ rev: 12, run: null }));
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('mt2_c2b_the_header_names_the_item_and_goes_back_and_closes', async () => {
    vi.mocked(measuringBack).mockResolvedValue(snapshotOf({ rev: 21 }));
    vi.mocked(measuringClose).mockResolvedValue(snapshotOf({ rev: 22, run: { views: { mac: false, phones: [] } } }));
    await host();
    await send(snapshotOf({ rev: 20, run: { run_id: 3, ...DIMENSIONS } }));
    const dialog = screen.getByRole('dialog', { name: 'Dining table' });
    expect(within(dialog).getByText('4412')).toBeInTheDocument();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Back to properties' }));
    expect(measuringBack).toHaveBeenCalledWith(3);
    // Back's answer is Properties: no back arrow there.
    await waitFor(() => expect(within(screen.getByRole('dialog', { name: 'Dining table' })).queryByRole('button', { name: 'Back to properties' })).toBeNull());
    fireEvent.click(within(screen.getByRole('dialog', { name: 'Dining table' })).getByRole('button', { name: 'Close' }));
    expect(measuringClose).toHaveBeenCalledWith(3);
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });

  it('mt2_c2c_the_app_tells_the_backend_once_per_window_load', async () => {
    render(<StrictMode><App /></StrictMode>);
    await act(() => new Promise(resolve => setTimeout(resolve, 20)));
    cleanup();
    render(<StrictMode><App /></StrictMode>);
    await act(() => new Promise(resolve => setTimeout(resolve, 20)));
    expect(measuringWindowLoaded).toHaveBeenCalledTimes(1);
  });

  it('mt2_c2d_done_closes_the_popup_without_a_toast', async () => {
    await host();
    await send(snapshotOf({ rev: 30, run: { run_id: 4, ...DIMENSIONS } }));
    expect(screen.getByRole('dialog', { name: 'Dining table' })).toBeInTheDocument();
    await send(snapshotOf({ rev: 31, run: null, closed: { run_id: 4, why: 'done' } }));
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(toast).not.toHaveBeenCalled();
    expect(toast.error).not.toHaveBeenCalled();
    expect(toast.success).not.toHaveBeenCalled();
  });
});

describe('MT2·C4 the ⋯ tape menu', () => {
  let rev = 40;
  async function menu(tape: ReturnType<typeof tapeOf>, phones: number[]) {
    windowClient().setQueryData(qk.tape(), tape);
    await host();
    await send(snapshotOf({ rev: ++rev, run: { ...DIMENSIONS, views: { mac: true, phones } } }));
    fireEvent.click(screen.getByRole('button', { name: 'More options' }));
    return screen.findByRole('dialog', { name: 'More options' });
  }

  it('mt2_c4a_the_menu_shows_the_tape_its_status_and_battery', async () => {
    let shown = await menu(tapeOf({ status: 'connected', name: 'T1M', battery: 82, text: 'Connected' }), [3]);
    expect(within(shown).getByText('Tape')).toHaveClass('mt-caps');
    expect(within(shown).getByText('T1M')).toBeInTheDocument();
    expect(within(shown).getByText('Connected · also open on the phone')).toBeInTheDocument();
    expect(within(shown).getByText('82%')).toBeInTheDocument();
    expect(within(shown).getByRole('button', { name: 'Reconnect tape' })).toBeInTheDocument();
    cleanup();

    shown = await menu(tapeOf({ status: 'connected', name: 'T1M', battery: null, text: 'Connected' }), []);
    expect(within(shown).getByText('Connected')).toBeInTheDocument();
    expect(within(shown).queryByText(/also open on the phone/)).toBeNull();
    expect(within(shown).queryByText(/%$/)).toBeNull();
  });

  it('mt2_c4b_reconnect_and_the_needs_action_mark', async () => {
    let shown = await menu(tapeOf({ status: 'connected', text: 'Connected' }), []);
    expect(screen.getByRole('button', { name: 'More options' })).not.toHaveAttribute('data-needs-action');
    fireEvent.click(within(shown).getByRole('button', { name: 'Reconnect tape' }));
    expect(tapeReconnect).toHaveBeenCalledTimes(1);
    cleanup();

    shown = await menu(tapeOf({ status: 'needs_action', reason: 'keyboard_mode', battery: null, text: 'Switch the tape to APP in its Bluetooth menu' }), []);
    expect(screen.getByRole('button', { name: 'More options' })).toHaveAttribute('data-needs-action', 'true');
    expect(within(shown).getByText('Switch the tape to APP in its Bluetooth menu')).toBeInTheDocument();
  });
});
