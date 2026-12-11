/**
 * CR30·U1 — lists, rows and camera status read through the window's one client
 * (`plans/CR30_window_reads_one_client.md` rows CR30·C1, CR30·C3; `master_plan_corrections.md` §5 QC2, QC3; book 11
 * rule 7 "two parts of the window showing the same thing read the same kept answer"). The parts are mounted as their
 * suites mount them, with their services mocked; the Mac's events arrive through the mocked Tauri `listen`, so
 * `session_rev` reaches the window's one listener and the bridge as in the app. Reads are counted on the mocked services.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { CameraStatus } from '@/services/camera';
import type { SessionList } from '@/services/sessions';

/** The Tauri event bridge: every `listen` handler by event name. */
const bridge = vi.hoisted(() => ({ handlers: new Map<string, Set<(event: { payload: unknown }) => void>>() }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    const set = bridge.handlers.get(name) ?? new Set();
    set.add(handler);
    bridge.handlers.set(name, set);
    return () => { set.delete(handler); };
  }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(), sessionRow: vi.fn(), sessionsPage: vi.fn(), arrangeNext: vi.fn(), activeSession: vi.fn(async () => null),
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/publish', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/publish')>()), notificationsList: vi.fn(async () => []) }));
vi.mock('@/services/history', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/history')>()),
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined),
}));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
vi.mock('@/services/labels', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/labels')>()), labelsStatus: vi.fn(async () => ({ access: 'none', labels: [] })) }));
vi.mock('@/services/conversations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/conversations')>()),
  conversationsSessionBadges: vi.fn(async () => []), conversationsCounts: vi.fn(async () => ({ here: 0, elsewhere: 0 })),
}));
vi.mock('@/services/camera', () => ({
  cameraStatus: vi.fn(), cameraRetry: vi.fn(), cameraCapture: vi.fn(), cameraReconnect: vi.fn(), cameraFilesNotReceivedDismiss: vi.fn(),
  cameraTakeBack: vi.fn(), cameraTakeBackAvailability: vi.fn(async () => null),
  cameraFtpAddress: vi.fn(async () => ({ address: '192.168.1.20', warning: null })),
  cameraSupportGet: vi.fn(async () => ({ make: 'sony', version: '2.02.00', sidecar_path: '/x/sidecar' })), cameraSupportInstall: vi.fn(),
  cameraFtpPasswordGenerate: vi.fn(), cameraFtpPasswordGet: vi.fn(), cameraTestConnection: vi.fn(),
  cameraFingerprintPending: vi.fn(async () => null), cameraFingerprintConfirm: vi.fn(), cameraFingerprintReject: vi.fn(),
  cameraHelperLog: vi.fn(async () => []),
}));
vi.mock('@/services/health', () => ({ getHealth: vi.fn(), getAppPaths: vi.fn(async () => ({ data_dir: '/data' })) }));
vi.mock('@/services/settings', () => ({ pickArchive: vi.fn(), getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { HealthPage } from '@/features/health/HealthPage';
import { CameraSection } from '@/features/settings/CameraSection';
import { CameraCard } from '@/features/shell/CameraCard';
import { CameraDot } from '@/features/shell/CameraDot';
import { Header } from '@/features/shell/Header';
import { SessionPickerDialog } from '@/features/workspace/PickerDialogs';
import { SessionsPanel } from '@/features/workspace/SessionsPanel';
import { qk, windowClient } from '@/lib/query';
import { cameraStatus, cameraTakeBackAvailability } from '@/services/camera';
import { getHealth } from '@/services/health';
import { listSessions, sessionRow } from '@/services/sessions';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const S = 5, T = 6, U = 7;
function row(id: number, sku: string, title: string, label: SessionRowResponse_Serialize['label'] = { kind: 'in_progress', value: 0 }): SessionRowResponse_Serialize {
  return {
    id, sku, item_type: '', title, main_count: 1, condition_count: 0, unreviewed_count: 0, status: 'in_progress',
    label, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false, arranged: false, publish: null, changes: null,
  };
}
const list = (rows: SessionRowResponse_Serialize[]): SessionList => ({ groups: [{ label: 'Today', rows }], counts: { open: rows.length, published: 0, all: rows.length }, unassigned_count: 0 });
const LIST = list([row(S, 'BEYO-5', 'Desk'), row(T, 'BEYO-6', 'Lamp'), row(U, 'BEYO-7', 'Mirror')]);
const CONNECTED: CameraStatus = { kind: 'connected', name: 'ILCE-7RM5', link: 'cable' };
const PORTS = { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 };
const never = <T,>() => new Promise<T>(() => undefined);

function emit(name: string, payload: unknown) {
  bridge.handlers.get(name)?.forEach(handler => handler({ payload }));
}
async function settle() {
  await act(() => new Promise(resolve => setTimeout(resolve, 30)));
}
const listCalls = () => vi.mocked(listSessions).mock.calls;
const panelRows = () => [...document.querySelectorAll('.sessions-panel-row strong')].map(node => node.textContent);
const pickerRows = (dialog: HTMLElement) => within(dialog).queryAllByRole('option').map(option => option.querySelector('strong')?.textContent);

beforeEach(() => {
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(cameraStatus).mockResolvedValue(CONNECTED);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe('CR30·C1 one sessions list, one row', () => {
  /** The sessions panel of S, then the Move… picker beside it. */
  async function panelThenPicker() {
    render(<SessionsPanel currentSessionId={S} onClose={() => undefined} />);
    await waitFor(() => expect(panelRows()).toEqual(['Lamp', 'Mirror']));
    render(<SessionPickerDialog open title="Move to session…" onOpenChange={() => undefined} onPick={() => undefined} excludeSessionId={S} />);
    return screen.getByRole('dialog');
  }

  it('cr30_c1a_the_picker_shows_the_panels_list_without_a_read', async () => {
    const dialog = await panelThenPicker();
    // The picker's first render already lists the panel's sessions.
    expect(pickerRows(dialog)).toEqual(['Lamp', 'Mirror']);
    await settle();
    expect(listCalls()).toEqual([[{ filter: 'all', query: null }]]);
  });

  it('cr30_c1b_a_change_reads_the_list_once_for_both', async () => {
    const dialog = await panelThenPicker();
    await settle();
    vi.mocked(listSessions).mockResolvedValue(list([row(S, 'BEYO-5', 'Desk'), row(T, 'BEYO-6', 'Lamp, oak'), row(U, 'BEYO-7', 'Mirror')]));
    await act(async () => { emit('session_rev', { session_id: T, rev: 4 }); });
    await waitFor(() => expect(panelRows()).toEqual(['Lamp, oak', 'Mirror']));
    expect(pickerRows(dialog)).toEqual(['Lamp, oak', 'Mirror']);
    await settle();
    expect(listCalls()).toHaveLength(2);
  });

  it('cr30_c1c_the_header_shows_the_row_the_sessions_page_answered', async () => {
    // The Sessions page answered row S (CR29: each answer writes its rows to their keys).
    windowClient().setQueryData(qk.sessionRow(S), row(S, 'BEYO-5', 'Desk', { kind: 'publishing', value: 40 }));
    vi.mocked(sessionRow).mockImplementation(() => never());
    render(<Header sessionId={S} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />);
    // The first render: the header's name and SKU, and the publish state's label (S is publishing, 40%).
    expect(document.querySelector('.header-name')).toHaveTextContent('Desk');
    expect(document.querySelector('.header-sku')).toHaveTextContent('BEYO-5');
    expect(screen.getByText('Publishing 40%')).toBeInTheDocument();
    await settle();
    expect(vi.mocked(sessionRow).mock.calls.length).toBeLessThanOrEqual(1);
  });
});

describe('CR30·C3 camera status, one read', () => {
  async function dotAndSettings() {
    render(<CameraDot />);
    render(<CameraSection ports={PORTS} onPortsChange={() => undefined} />);
    await screen.findByText('ILCE-7RM5 · Cable');
    await screen.findByText('Sony Camera Remote SDK 2.02.00 installed');
    await settle();
  }

  it('cr30_c3a_the_dot_and_settings_camera_read_the_status_once', async () => {
    await dotAndSettings();
    expect(cameraStatus).toHaveBeenCalledTimes(1);
  });

  it('cr30_c3b_a_pushed_status_shows_in_both_without_a_read', async () => {
    await dotAndSettings();
    await act(async () => {
      emit('camera_status_changed', { kind: 'needs_action', reason: 'fingerprint_unconfirmed', message: 'Confirm the camera fingerprint', holder: null, link: 'wireless' });
    });
    expect(await screen.findByRole('button', { name: 'Confirm the camera fingerprint' })).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Confirm camera fingerprint' })).toBeInTheDocument();
    await settle();
    expect(cameraStatus).toHaveBeenCalledTimes(1);
  });

  it('cr30_c3c_the_camera_card_and_health_read_take_back_once', async () => {
    vi.mocked(getHealth).mockResolvedValue({ items: [{ code: 'camera_held', ok: false, detail: 'Capture One holds the camera' }] } as never);
    render(<CameraCard status={{ kind: 'needs_action', reason: 'held_by_other_program', holder: 'Capture One', message: 'Capture One holds the camera', link: 'cable' }} onStatus={() => undefined} />);
    render(<HealthPage />);
    await screen.findByText('Capture One holds the camera', { selector: '.health-detail' });
    await waitFor(() => expect(screen.getAllByRole('button', { name: 'Take the camera back' }).every(button => !button.hasAttribute('disabled'))).toBe(true));
    expect(screen.getAllByRole('button', { name: 'Take the camera back' })).toHaveLength(2);
    expect(cameraTakeBackAvailability).toHaveBeenCalledTimes(1);
  });
});
