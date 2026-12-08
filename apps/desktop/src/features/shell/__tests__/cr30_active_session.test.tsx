/**
 * CR30·U1 — the active session read once for the window (`plans/CR30_window_reads_one_client.md` rows CR30·C2(a), (b);
 * `master_plan_corrections.md` §5 QC2, QC7). `App` with its services mocked (`cr23_mac_follows.test.tsx`'s harness: the
 * phone follow is mounted with it), and the visit bar of a visit beside it (the bar the App shows during a visit, in
 * the same window and client). Reads are counted on the mocked `activeSession`.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { RemoteView } from '@/services/remote';
import type { ConversationsState } from '@/features/conversations/useConversations';
import type { SessionList } from '@/services/sessions';
import type { Settings } from '@/services/settings';

const phone = vi.hoisted(() => ({ handlers: [] as ((event: { session_id: number | null }) => void)[] }));

vi.mock('@/services/conversations', () => ({
  conversationsCounts: vi.fn(async () => ({ here: 0, elsewhere: 0 })),
  conversationsList: vi.fn(),
  conversationsSettingsGet: vi.fn(async () => ({ sound: true })),
  conversationsSettingsSave: vi.fn(),
  conversationsSessionBadges: vi.fn(async () => []),
  conversationGet: vi.fn(),
  conversationThread: vi.fn(async (id: string) => {
    const view = await (await import('@/services/conversations')).conversationGet(id);
    return { product_id: 'p', sku: view.sku, product_title: view.product_title, session_id: view.session_id, questions: [view] };
  }),
  conversationMarkRead: vi.fn(async () => undefined),
  conversationAttachable: vi.fn(async () => ({ photos: [], reason: 'nothing_published' })),
  conversationReply: vi.fn(),
  conversationRetry: vi.fn(),
  conversationDiscard: vi.fn(),
  conversationMarkAnswered: vi.fn(),
}));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async () => () => undefined),
  onSessionsChanged: vi.fn(async () => () => undefined),
  onCameraStatus: vi.fn(async () => () => undefined),
  onWorkspaceEvents: vi.fn(async () => () => undefined),
  onPictureReady: vi.fn(async () => () => undefined),
  onBringBack: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined),
  onFileDrop: vi.fn(async () => () => undefined),
  onResearchChanged: vi.fn(async () => () => undefined),
  onConversationsChanged: vi.fn(async () => () => undefined),
  onCaptureNotTaken: vi.fn(async () => () => undefined),
  onPhoneOpenedSession: vi.fn(async (handler: (event: { session_id: number | null }) => void) => {
    phone.handlers.push(handler);
    return () => undefined;
  }),
}));
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(),
  refreshRemote: vi.fn(async () => undefined),
  bringBack: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(),
  sessionsPage: vi.fn(),
  arrangeNext: vi.fn(),
  activeSession: vi.fn(),
  activateSession: vi.fn(async () => undefined),
  deactivateSession: vi.fn(async () => undefined),
  sessionFilesMisplaced: vi.fn(async () => 0),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(() => new Promise(() => undefined)),
  historyUndo: vi.fn(),
  historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined),
  onEditMenu: vi.fn(async () => () => undefined),
  onHistoryChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/search', () => ({ onOpenAiReview: vi.fn(async () => () => undefined) }));
vi.mock('@/services/writer', () => ({ writerRequest: vi.fn(async () => undefined) }));
vi.mock('@/services/research', () => ({ researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishRetry: vi.fn(),
  publishPreview: vi.fn(),
  publishConfirm: vi.fn(async () => 1),
}));
vi.mock('@/services/health', () => ({ getHealth: vi.fn(() => new Promise(() => undefined)), getAppPaths: vi.fn(() => new Promise(() => undefined)) }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn(async () => null) }));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => 'shopify'), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/features/publish/usePublish', () => ({
  usePublish: () => ({ failedCount: 0, label: null, notifications: [], refresh: async () => undefined }),
}));
vi.mock('@/features/publish/PublishProgress', () => ({ PublishProgress: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null, StorageSection: () => null }));
vi.mock('@/features/settings/CameraSection', () => ({ CameraSection: () => null }));
vi.mock('@/features/settings/PricingSection', () => ({ PricingSection: () => null }));
vi.mock('@/features/settings/TemplatesSection', () => ({ TemplatesSection: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null, useTheme: () => ['light', () => undefined] }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('@/features/workspace/WorkspacePage', () => ({
  WorkspacePage: ({ sessionId }: { sessionId: number }) => <main data-testid="workspace">Workspace of session {sessionId}</main>,
}));
// The New session dialog's own content is not under test: it shows whether `App` holds it open.
vi.mock('@/features/sessions/NewSessionDialog', () => ({
  NewSessionDialog: ({ open }: { open: boolean }) => (open ? <div role="dialog" aria-label="New session" /> : null),
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));
vi.mock('@/components/ui/sonner', () => ({ Toaster: () => null }));

import App from '@/App';
import { ConversationsContext } from '@/features/conversations/useConversations';
import { VisitBar } from '@/features/conversations/VisitBar';
import { qk, windowClient } from '@/lib/query';
import { getRemote } from '@/services/remote';
import { setLeaveGuard } from '@/lib/routes';
import { activateSession, activeSession, listSessions, sessionsPage, type Session } from '@/services/sessions';
import { answerFromList } from '@/features/sessions/__tests__/pageFromList';
import { getSettings } from '@/services/settings';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

function sessionRow(id: number, sku: string, title: string): SessionRowResponse_Serialize {
  return {
    id, sku, item_type: '', title, main_count: 2, condition_count: 1, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: Date.now(), created_at: Date.now(), cover_preview_path: null, cover_pending: false,
    arranged: false, publish: null, changes: null,
  };
}
const S = 5, T = 7;
const LIST: SessionList = {
  groups: [{ label: 'Today', rows: [sessionRow(T, 'BEYO-7', 'Mirror'), sessionRow(S, 'BEYO-5', 'Desk')] }],
  counts: { open: 2, published: 0, all: 2 },
  unassigned_count: 0,
};
const LOCAL: RemoteView = { item_id: 70, state: 'local', keep_files: false, pictures: [], bring_back_bytes: 0, check_failed: false, bring_back: null };
const SETTINGS = { default_shape: '1:1', theme: 'light', integration: null } as unknown as Settings;

/** A visit of T from the Sessions page (the bar the App shows while visiting). */
const VISITING = { visit: { origin: { kind: 'sessions' }, capture: undefined, visited: T }, visitBack: () => undefined, shootHere: () => undefined } as unknown as ConversationsState;

beforeEach(() => {
  vi.mocked(getRemote).mockResolvedValue(LOCAL);
  answerFromList(sessionsPage, listSessions);
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(activeSession).mockResolvedValue({ id: S } as Session);
  vi.mocked(activateSession).mockImplementation(async () => undefined);
  vi.mocked(getSettings).mockResolvedValue(SETTINGS);
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  setLeaveGuard(null);
  window.location.hash = '';
});

async function settle() {
  await act(() => new Promise(resolve => setTimeout(resolve, 30)));
}

/** The App on a session (the phone follow mounted), and the visit bar of a visit beside it. */
async function appWithVisitBar() {
  window.location.hash = `#/session/${S}`;
  render(<App />);
  render(<ConversationsContext.Provider value={VISITING}><VisitBar /></ConversationsContext.Provider>);
  await waitFor(() => expect(screen.getByRole('status', { name: 'Visit' })).toHaveTextContent('new photos still go to BEYO-5.'));
  await settle();
}

describe('CR30·C2 the active session', () => {
  it('cr30_c2a_the_app_the_visit_bar_and_the_phone_follow_read_it_once', async () => {
    await appWithVisitBar();
    expect(phone.handlers.length).toBeGreaterThan(0);
    expect(activeSession).toHaveBeenCalledTimes(1);
  });

  it('cr30_c2b_the_windows_own_switch_is_the_kept_answer', async () => {
    await appWithVisitBar();
    await act(async () => {
      window.location.hash = `#/session/${T}`;
      window.dispatchEvent(new HashChangeEvent('hashchange'));
    });
    await waitFor(() => expect(activateSession).toHaveBeenCalledWith(T));
    await waitFor(() => expect(windowClient().getQueryData(qk.activeSession())).toEqual({ id: T }));
    expect(screen.getByRole('status', { name: 'Visit' })).toHaveTextContent('new photos still go to BEYO-7.');
    await settle();
    expect(activeSession).toHaveBeenCalledTimes(1);
  });
});
