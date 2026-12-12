import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { RemoteView } from '@/services/remote';
import type { SessionList } from '@/services/sessions';
import type { Settings } from '@/services/settings';

/**
 * MG3·U4 (`plans/MG3_activity_tracker.md` C21; `master_plan_manager.md` §5 WR.1, book 09D MC-MG8 §3): the window
 * reports its own capture target to the time tracker (`workTargetReport`), before the activatable gate, and never
 * for a follow of the phone. Through `App` with the services mocked (CR23's harness, `cr23_mac_follows.test.tsx`).
 */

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

vi.mock('@/services/work', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/work')>()),
  workTargetReport: vi.fn(async () => undefined),
  workInput: vi.fn(async () => undefined),
}));
import App from '@/App';
import { setLeaveGuard } from '@/lib/routes';
import { getRemote } from '@/services/remote';
import { activateSession, activeSession, listSessions, sessionsPage } from '@/services/sessions';
import { workTargetReport } from '@/services/work';
import { answerFromList } from '@/features/sessions/__tests__/pageFromList';
import { getSettings } from '@/services/settings';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

const LIST: SessionList = { groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 };
function remoteView(state: RemoteView['state']): RemoteView {
  return { item_id: 70, state, keep_files: false, pictures: [], bring_back_bytes: 0, check_failed: false, bring_back: null };
}
const SETTINGS = { default_shape: '1:1', theme: 'light', integration: null } as unknown as Settings;

beforeEach(() => {
  phone.handlers.length = 0;
  vi.mocked(getRemote).mockImplementation(async id => remoteView(id === 8 ? 'archived' : 'local'));
  answerFromList(sessionsPage, listSessions);
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(activeSession).mockResolvedValue(null);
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
async function go(hash: string) {
  await act(async () => {
    window.location.hash = hash;
    window.dispatchEvent(new HashChangeEvent('hashchange'));
  });
  await settle();
}
function reported(): (number | null)[] {
  return vi.mocked(workTargetReport).mock.calls.map(call => call[0]);
}

it('mg3_c21a_the_window_reports_its_own_target', async () => {
  window.location.hash = '#/session/7';
  render(<App />);
  await waitFor(() => expect(activateSession).toHaveBeenCalledWith(7));
  await settle();
  await go('#/');
  await go('#/session/1');
  await go('#/session/8');
  await waitFor(() => expect(reported()).toEqual([7, null, null, 8]));
  await settle();
  expect(reported()).toEqual([7, null, null, 8]);
  // The archived item is reported although it never becomes the capture folder.
  expect(activateSession).not.toHaveBeenCalledWith(8);
});

it('mg3_c21b_a_follow_is_not_reported', async () => {
  render(<App />);
  await settle();
  vi.mocked(workTargetReport).mockClear();
  await waitFor(() => expect(phone.handlers.length).toBeGreaterThan(0));
  await act(async () => phone.handlers.forEach(handler => handler({ session_id: 9 })));
  await waitFor(() => expect(window.location.hash).toBe('#/session/9'));
  await settle();
  expect(reported()).not.toContain(9);
});
