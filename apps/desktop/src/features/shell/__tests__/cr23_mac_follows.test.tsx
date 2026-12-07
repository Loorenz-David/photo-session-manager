import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { ConversationListRow, ConversationView as View } from '@/services/conversations';
import type { RemoteView } from '@/services/remote';
import type { SessionList } from '@/services/sessions';
import type { Settings } from '@/services/settings';

/**
 * CR23·U2 (`master_plan_corrections.md` §5 MF1–MF4; book 10J LV-D26 (6)): the Mac window follows a session the phone
 * opened or left (`phone_opened_session`), through `App` with the services mocked (`h4_capture_target.test.tsx`'s
 * harness). Every session is local; the test fires the phone's event and controls `activateSession`,
 * `deactivateSession` and `activeSession`.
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

import App from '@/App';
import { toast } from 'sonner';
import { setLeaveGuard } from '@/lib/routes';
import { conversationGet, conversationsList } from '@/services/conversations';
import { getRemote } from '@/services/remote';
import { activateSession, activeSession, deactivateSession, listSessions, sessionsPage, type Session } from '@/services/sessions';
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
const LIST: SessionList = {
  groups: [{ label: 'Today', rows: [sessionRow(9, 'BEYO-9', 'Lamp'), sessionRow(7, 'BEYO-7', 'Mirror'), sessionRow(6, 'BEYO-6', 'Shelf'), sessionRow(5, 'BEYO-5', 'Desk')] }],
  counts: { open: 4, published: 0, all: 4 },
  unassigned_count: 0,
};
function conversationRow(id: string, sessionId: number): ConversationListRow {
  return {
    product_id: `p-${sessionId}`, questions: 1,
    id, sku: `BEYO-${sessionId}`, product_title: `Product ${sessionId}`, topic: `Topic ${sessionId}`, status: 'open', blocking: false, waiting: false,
    last_line: 'Is the glass original?', last_activity_at: 1_795_176_000_000, has_news: true, session_id: sessionId,
  };
}
function conversation(id: string, sessionId: number): View {
  return {
    id, sku: `BEYO-${sessionId}`, product_title: `Product ${sessionId}`, topic: `Topic ${sessionId}`, blocking: false, status: 'open', resolved_by: null,
    session_id: sessionId, messages: [], pending: [], can_send: true, off_reason: null,
  };
}
const LOCAL: RemoteView = { item_id: 70, state: 'local', keep_files: false, pictures: [], bring_back_bytes: 0, check_failed: false, bring_back: null };
const SETTINGS = { default_shape: '1:1', theme: 'light', integration: null } as unknown as Settings;

beforeEach(() => {
  phone.handlers.length = 0;
  vi.mocked(getRemote).mockResolvedValue(LOCAL);
  answerFromList(sessionsPage, listSessions);
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(activeSession).mockResolvedValue(null);
  vi.mocked(activateSession).mockImplementation(async () => undefined);
  vi.mocked(conversationsList).mockResolvedValue({ state: 'ready', problem: null, rows: [conversationRow('c6', 6)], news_elsewhere: 0 });
  vi.mocked(conversationGet).mockImplementation(async id => conversation(id, 6));
  vi.mocked(getSettings).mockResolvedValue(SETTINGS);
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  setLeaveGuard(null);
  window.location.hash = '';
});

/** Lets pending hash events, effects and reads run, so a call that would follow is made before the assertion. */
async function settle() {
  await act(() => new Promise(resolve => setTimeout(resolve, 30)));
}
async function go(hash: string) {
  await act(async () => {
    window.location.hash = hash;
    window.dispatchEvent(new HashChangeEvent('hashchange'));
  });
}
/** The phone opened (`number`) or left (`null`) the active session. */
async function phoneOpened(sessionId: number | null) {
  await waitFor(() => expect(phone.handlers.length).toBeGreaterThan(0));
  await act(async () => phone.handlers.forEach(handler => handler({ session_id: sessionId })));
}
function openedToasts(): number {
  return vi.mocked(toast).mock.calls.filter(call => call[0] === 'Opened on the phone').length;
}
async function inSession(sessionId: number) {
  window.location.hash = `#/session/${sessionId}`;
  render(<App />);
  await waitFor(() => expect(activateSession).toHaveBeenCalledWith(sessionId));
  await settle();
  vi.mocked(activateSession).mockClear();
  vi.mocked(deactivateSession).mockClear();
}
async function onSessionsPage() {
  render(<App />);
  await screen.findByText('Desk');
  await settle();
}

// ---- CR23·C8: following (MF2, MF3) ----

it('CR23·C8(a) a session the phone opened: the window moves there without switching, "Opened on the phone"', async () => {
  await onSessionsPage();
  await phoneOpened(7);
  await waitFor(() => expect(window.location.hash).toBe('#/session/7'));
  await screen.findByText('Workspace of session 7');
  await settle();
  expect(activateSession).not.toHaveBeenCalled();
  expect(openedToasts()).toBe(1);
});

it('CR23·C8(b) the phone left: back to the Sessions page without deactivating, no toast', async () => {
  await inSession(7);
  await phoneOpened(null);
  await waitFor(() => expect(window.location.hash).toBe('#/'));
  await settle();
  expect(deactivateSession).not.toHaveBeenCalled();
  expect(openedToasts()).toBe(0);
});

it('CR23·C8(c) the session already shown: nothing', async () => {
  await inSession(7);
  await phoneOpened(7);
  await settle();
  expect(window.location.hash).toBe('#/session/7');
  expect(openedToasts()).toBe(0);
  expect(activateSession).not.toHaveBeenCalled();
  expect(deactivateSession).not.toHaveBeenCalled();
});

it('CR23·C8(d) an own switch in flight: wait, then follow what the Mac says is active', async () => {
  let answer5: () => void = () => undefined;
  vi.mocked(activateSession).mockImplementation(id => (id === 5 ? new Promise<void>(resolve => { answer5 = resolve; }) : Promise.resolve()));
  await onSessionsPage();
  await go('#/session/5');
  await waitFor(() => expect(activateSession).toHaveBeenCalledWith(5));
  vi.mocked(activeSession).mockClear();
  vi.mocked(activeSession).mockResolvedValue({ id: 7 } as Session);
  await phoneOpened(7);
  await settle();
  expect(window.location.hash).toBe('#/session/5');
  expect(activeSession).not.toHaveBeenCalled();
  await act(async () => answer5());
  await waitFor(() => expect(window.location.hash).toBe('#/session/7'));
  await settle();
  expect(activeSession).toHaveBeenCalledTimes(1);
  expect(activateSession).not.toHaveBeenCalledWith(7);
});

it("CR23·C8(e) the Mac's own navigation still switches once, no toast", async () => {
  await onSessionsPage();
  await go('#/session/9');
  await waitFor(() => expect(activateSession).toHaveBeenCalledWith(9));
  await settle();
  expect(vi.mocked(activateSession).mock.calls).toEqual([[9]]);
  expect(openedToasts()).toBe(0);
});

// ---- CR23·C9: what the window had open (MF4, MF2) ----

it('CR23·C9(a) the New session dialog closes', async () => {
  await onSessionsPage();
  fireEvent.click(screen.getByRole('button', { name: 'New session' }));
  await screen.findByRole('dialog', { name: 'New session' });
  await phoneOpened(7);
  await waitFor(() => expect(window.location.hash).toBe('#/session/7'));
  expect(screen.queryByRole('dialog', { name: 'New session' })).toBeNull();
});

it('CR23·C9(b) a page that asks first: the window waits for its proceed, then follows without switching', async () => {
  await onSessionsPage();
  let held: (() => void) | null = null;
  setLeaveGuard((_target, proceed) => {
    held = proceed;
    return false;
  });
  await phoneOpened(7);
  await settle();
  expect(window.location.hash).toBe('');
  expect(held).not.toBeNull();
  setLeaveGuard(null);
  await act(async () => held?.());
  await waitFor(() => expect(window.location.hash).toBe('#/session/7'));
  await settle();
  expect(activateSession).not.toHaveBeenCalledWith(7);
});

it('CR23·C9(c) a visit ends: the window follows to the opened session without switching', async () => {
  await inSession(5);
  fireEvent.click(await screen.findByRole('button', { name: 'Conversations' }));
  const panel = await screen.findByRole('dialog', { name: 'Conversations' });
  fireEvent.click(await within(panel).findByText('Topic 6'));
  await within(panel).findByTestId('conversation-view');
  fireEvent.click(await within(panel).findByRole('button', { name: 'Open session' }));
  await screen.findByText('Workspace of session 6');
  expect(screen.getByRole('status', { name: 'Visit' })).toHaveTextContent('Back to');
  await phoneOpened(7);
  await waitFor(() => expect(window.location.hash).toBe('#/session/7'));
  await screen.findByText('Workspace of session 7');
  await settle();
  expect(screen.queryByRole('status', { name: 'Visit' })).toBeNull();
  expect(activateSession).not.toHaveBeenCalledWith(7);
});
