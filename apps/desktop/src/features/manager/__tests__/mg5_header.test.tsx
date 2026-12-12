import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkSettings, WorkState } from '@/services/work';

// MG5·U2 (plan MG5_time_indicator; book 09D card 7; master_plan_settings.md §5 KT): the time indicator in the header.
// Rows MG5·C6–C8, at `<Header />` in its two variants (the Sessions page and a session); the commands are mocked at
// `services/work.ts`, the Mac's messages at Tauri's `listen` (the harness of `mg2_picker.test.tsx`).

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => undefined) }));
vi.mock('@tauri-apps/api/webview', () => ({ getCurrentWebview: () => ({ onDragDropEvent: vi.fn(async () => () => undefined) }) }));
vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(), workPhotographerSet: vi.fn(), workState: vi.fn(), workContinue: vi.fn(async () => undefined),
  workWakeRetry: vi.fn(async () => undefined),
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
import { resetWindowClient, stopWindowBridge } from '@/lib/query';
import { workContinue, workSettingsGet, workState } from '@/services/work';

const SETTINGS: WorkSettings = {
  enabled: true, server: 'https://manager.test', wake_server: 'https://wake.test',
  photographers: [{ worker_id: 'wrk-a', username: 'photographer-a' }], current: 'wrk-a',
  pause_reason: { id: 'rsn-photos', name: 'Product photos' }, idle_minutes: 10, key_stored: true,
  status: { connection: 'connected', detail: null, off: null, wake_refused: false }, held: [],
};
const BLANK: WorkState = { state: 'idle', sku: null, kind: null, note: null, phase: null, needs_operator: false, photographer: null };
const TRACKING: WorkState = { ...BLANK, state: 'tracking', sku: 'PSMT-01', kind: 'task' };

let held: WorkState;
beforeEach(() => {
  held = TRACKING;
  vi.mocked(workSettingsGet).mockImplementation(async () => SETTINGS);
  vi.mocked(workState).mockImplementation(async () => held);
});
afterEach(() => { cleanup(); stopWindowBridge(); resetWindowClient(); vi.clearAllMocks(); });

/** The header of the Sessions page (`session` undefined) or of a session. */
function header(session?: number) {
  return render(<Header sessionId={session} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />);
}
const follows = (first: Element, second: Element) => Boolean(first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING);

it('mg5_c6a_in_both_headers', async () => {
  for (const session of [undefined, 5]) {
    const shown = header(session);
    const indicator = await screen.findByText('Tracking · PSMT-01');
    const picker = await screen.findByRole('button', { name: 'photographer-a' });
    // The picker, then the indicator, then the camera dot.
    expect(follows(picker, indicator)).toBe(true);
    expect(follows(indicator, screen.getByTestId('camera-dot'))).toBe(true);
    shown.unmount();
    cleanup();
    resetWindowClient();
  }
});

it('mg5_c7a_announced_politely', async () => {
  held = { ...BLANK, state: 'stopped_in_manager' };
  header(5);
  const status = await screen.findByRole('status');
  expect(status).toHaveAttribute('aria-live', 'polite');
  expect(status).toHaveTextContent('Tracking was stopped in Manager');
  expect(screen.getByRole('button', { name: 'Continue' })).toBeInTheDocument();
});

it('mg5_c7b_keyboard', async () => {
  held = { ...BLANK, state: 'stopped_in_manager' };
  header(5);
  const button = await screen.findByRole('button', { name: 'Continue' });
  // Reachable with Tab: a native button, in the tab order, not disabled.
  expect(button.tagName).toBe('BUTTON');
  expect(button).toBeEnabled();
  expect(button.tabIndex).toBe(0);
  button.focus();
  expect(button).toHaveFocus();
  // Enter on a focused native button: the browser answers the key with a click (jsdom does not, so the test does).
  expect(fireEvent.keyDown(button, { key: 'Enter' })).toBe(true);
  fireEvent.click(button);
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
});

it('mg5_c8a_kit_only', async () => {
  header(5);
  const text = await screen.findByText('Tracking · PSMT-01');
  const pill = screen.getByRole('status');
  expect(pill).toHaveClass('sk-status-pill');
  expect(pill).toContainElement(text);
  // No inline colour, or any inline style, on the indicator or inside it.
  const indicator = pill.closest('.mg-indicator') as HTMLElement;
  expect(indicator).not.toBeNull();
  expect([indicator, ...indicator.querySelectorAll('*')].filter(element => element.hasAttribute('style'))).toEqual([]);
});
