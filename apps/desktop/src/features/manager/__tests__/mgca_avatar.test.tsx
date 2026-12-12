import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { StrictMode } from 'react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkSettings, WorkState } from '@/services/work';

// MGCa·U2 (plan MGCa_header_avatar_and_cards; book 09D §6.4, E37; master_plan_manager.md §12 AV, DOT, D16–D24): the
// header's one Manager element, a round avatar, with its dot and its panel. Rows MGCa·C3–C9: C3–C4 at `<Header />`
// (the Sessions page, a session, Unassigned), C5–C9 at the rendered `<ManagerAvatar />` and its opened panel. The
// commands are mocked at `services/work.ts`, the Mac's messages at Tauri's `listen`. No network, no Manager.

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
  workSettingsGet: vi.fn(), workPhotographerSet: vi.fn(), workState: vi.fn(), workContinue: vi.fn(async () => undefined),
  workWakeRetry: vi.fn(async () => undefined),
}));
vi.mock('@/services/sessions', () => ({ sessionRow: vi.fn(async () => null), arrangeNext: vi.fn() }));
vi.mock('@/services/research', () => ({ researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/features/publish/usePublish', () => ({ usePublish: () => ({ failedCount: 0, label: null, notifications: [], refresh: async () => undefined }) }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => <span data-testid="disk-warning" /> }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => <span data-testid="history" /> }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => <span data-testid="conversations" /> }));
vi.mock('@/features/sessions/DeleteSession', () => ({ SessionActionsMenu: () => <span data-testid="session-menu" /> }));
vi.mock('@/features/labels/useSessionLabels', () => ({ useSessionLabels: () => ({ labels: new Map(), access: false }) }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => <span data-testid="camera-dot" /> }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => <span data-testid="theme" /> }));
vi.mock('@/features/settings/SettingsNav', () => ({ openSettingsSection: vi.fn() }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), loading: vi.fn() } }));

import { toast } from 'sonner';
import { Header } from '@/features/shell/Header';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { qk, resetWindowClient, stopWindowBridge, windowClient } from '@/lib/query';
import { workContinue, workPhotographerSet, workSettingsGet, workState, workWakeRetry } from '@/services/work';
import { ManagerAvatar } from '../ManagerAvatar';

const A = { worker_id: 'wrk-a', username: 'photographer-a' };
const B = { worker_id: 'wrk-b', username: 'photographer-b' };
const SETTINGS: WorkSettings = {
  enabled: true, server: 'https://manager.test', wake_server: 'https://wake.test', photographers: [A, B], current: 'wrk-a',
  pause_reason: { id: 'rsn-photos', name: 'Product photos' }, idle_minutes: 10, key_stored: true,
  status: { connection: 'connected', detail: null, off: null, wake_refused: false }, held: [],
};
const BLANK: WorkState = { state: 'idle', sku: null, kind: null, note: null, phase: null, needs_operator: false, photographer: null };
const TRACKING: Partial<WorkState> = { state: 'tracking', sku: 'PSMT-01', kind: 'task' };
const WAKING_TEXT = 'Starting Manager… time tracking starts when it is ready';
const ATTENTION = ' · Time tracking needs attention';

/** What the Mac holds in this test: the Manager settings and the tracker's state. */
let kept: WorkSettings;
let tracker: WorkState;
beforeEach(() => {
  kept = SETTINGS;
  tracker = BLANK;
  vi.mocked(workSettingsGet).mockImplementation(async () => kept);
  vi.mocked(workState).mockImplementation(async () => tracker);
  vi.mocked(workPhotographerSet).mockImplementation(async workerId => (kept = { ...kept, current: workerId }));
});
afterEach(() => {
  cleanup();
  stopWindowBridge();
  resetWindowClient();
  vi.clearAllMocks();
  events.handlers.clear();
  vi.useRealTimers();
});

/** A click as the pointer makes it: Radix menus open on the press, not on the click (jsdom has no PointerEvent, so
 *  the press is a mouse event of that type, which carries the button). */
function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
/** The avatar's trigger, whether or not its panel is open (an open menu hides the rest of the page from roles). */
const trigger = () => screen.queryByRole('button', { name: /^Who's shooting/, hidden: true });
const triggerName = () => trigger()?.getAttribute('aria-label') ?? null;
const dots = () => trigger()?.querySelectorAll('.sk-avatar .sk-avatar-dot').length ?? null;
/** Both answers of the Mac are kept and drawn. */
async function drawn() {
  await waitFor(() => {
    expect(windowClient().getQueryData(qk.workSettings())).toEqual(kept);
    expect(windowClient().getQueryData(qk.workState())).toEqual(tracker);
  });
  await act(async () => { await Promise.resolve(); });
}
/** The Mac says `work_changed` (it moved on to what `kept` and `tracker` now hold). */
async function workChanged() {
  act(() => { events.handlers.get('work_changed')?.forEach(handler => handler({ payload: null })); });
  await drawn();
}
/** A fresh window with the header of the Sessions page (`session` undefined), of a session, or of Unassigned (1). */
async function header(session?: number) {
  cleanup();
  resetWindowClient();
  const shown = render(<Header sessionId={session} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} onAssignProduct={() => undefined} />);
  await drawn();
  return shown;
}
/** A fresh window with only the avatar, for this state and these settings. */
async function avatar(state: Partial<WorkState> = {}, settings: Partial<WorkSettings> = {}) {
  cleanup();
  resetWindowClient();
  tracker = { ...BLANK, ...state };
  kept = { ...SETTINGS, ...settings };
  const shown = render(<ManagerAvatar />);
  await drawn();
  return shown;
}
async function open(): Promise<HTMLElement> {
  press(trigger() as HTMLElement);
  return screen.findByRole('menu');
}
/** The avatar for this state with its panel open. */
async function panel(state: Partial<WorkState> = {}, settings: Partial<WorkSettings> = {}): Promise<HTMLElement> {
  await avatar(state, settings);
  return open();
}
/** The panel's entries below its state block, top to bottom. */
function entries(menu: HTMLElement): string[] {
  return [...menu.children].filter(child => !child.classList.contains('sk-menu-header')).map(child => {
    const role = child.getAttribute('role');
    if (role === 'separator') return 'separator';
    if (role === 'menuitemcheckbox') return `${child.textContent} (${child.getAttribute('aria-checked') === 'true' ? 'checked' : 'not checked'})`;
    if (role === 'menuitem') return `item ${child.textContent}`;
    return `label ${child.textContent}`;
  });
}
const items = (menu: HTMLElement) => [...menu.querySelectorAll('[role="menuitem"], [role="menuitemcheckbox"]')] as HTMLElement[];
const item = (menu: HTMLElement, name: string) => items(menu).find(entry => entry.textContent === name) as HTMLElement;
const block = (menu: HTMLElement) => menu.querySelector('.sk-menu-header');
const pill = (menu: HTMLElement) => within(menu).queryByRole('status');
const words = (menu: HTMLElement) => pill(menu)?.querySelector('.sk-status-text')?.textContent ?? null;
const tone = (menu: HTMLElement) => pill(menu)?.getAttribute('data-tone') ?? null;
const detail = (menu: HTMLElement) => menu.querySelector('.sk-status-detail')?.textContent ?? null;
/** The header's action area, element by element: what each one is. */
function actions(container: HTMLElement): string[] {
  const area = container.querySelector('.header-actions') as HTMLElement;
  return [...area.children].map(child =>
    child.getAttribute('data-testid') ?? child.getAttribute('data-header-slot') ?? child.getAttribute('aria-label') ?? (child.textContent?.trim() || child.className));
}

// ── C3: the place ────────────────────────────────────────────────────────────────────────────────────────────────────

it('mgca_c3a_last_on_the_sessions_page', async () => {
  const shown = await header();
  const area = shown.container.querySelector('.header-actions') as HTMLElement;
  expect(trigger()).not.toBeNull();
  expect(area.lastElementChild).toBe(trigger());
  expect(trigger()?.previousElementSibling).toBe(screen.getByRole('button', { name: 'New session' }));
});

it('mgca_c3b_last_in_a_session_after_the_menu', async () => {
  const shown = await header(5);
  const area = shown.container.querySelector('.header-actions') as HTMLElement;
  expect(trigger()).not.toBeNull();
  expect(area.lastElementChild).toBe(trigger());
  expect(trigger()?.previousElementSibling).toBe(shown.container.querySelector('[data-header-slot="menu"]'));
});

it('mgca_c3c_last_in_unassigned_after_assign_product', async () => {
  const shown = await header(1);
  const area = shown.container.querySelector('.header-actions') as HTMLElement;
  expect(trigger()).not.toBeNull();
  expect(area.lastElementChild).toBe(trigger());
  expect(trigger()?.previousElementSibling).toBe(screen.getByRole('button', { name: 'Assign product' }));
  expect(shown.container.querySelector('[data-header-slot="menu"]')).toBeNull();
});

it('mgca_c3d_nothing_else_of_manager_in_the_header', async () => {
  tracker = { ...BLANK, ...TRACKING };
  const expected: [number | undefined, string[]][] = [
    [undefined, ['disk-warning', 'camera-dot', 'conversations', 'Notifications', 'Settings', 'theme', 'New session']],
    [5, ['disk-warning', 'camera-dot', 'header-divider', 'history', 'conversations', 'Notifications', 'Settings', 'details', 'arrange', 'output', 'menu']],
    [1, ['disk-warning', 'camera-dot', 'header-divider', 'history', 'conversations', 'Notifications', 'Settings', 'Assign product']],
  ];
  for (const [session, before] of expected) {
    const shown = await header(session);
    const bar = shown.container.querySelector('.app-header') as HTMLElement;
    expect(bar.textContent).not.toContain("Who's shooting?");
    expect(bar.textContent).not.toContain('Tracking · PSMT-01');
    expect(bar.querySelector('.mg-indicator')).toBeNull();
    expect(bar.querySelector('[role="status"]')).toBeNull();
    expect(actions(shown.container), String(session)).toEqual([...before, "Who's shooting: photographer-a"]);
    // Kit parts only: the trigger is the kit's button, the avatar the kit's, nothing styled inline.
    const button = trigger() as HTMLElement;
    expect([button, ...button.querySelectorAll('*')].filter(element => element.hasAttribute('style'))).toEqual([]);
    expect([button, ...button.querySelectorAll('*')].flatMap(element => [...element.classList]).filter(name => !name.startsWith('sk-'))).toEqual([]);
  }
});

// ── C4: shown once a key is stored; whose initial ────────────────────────────────────────────────────────────────────

it('mgca_c4a_absent_without_a_key', async () => {
  kept = { ...SETTINGS, key_stored: false };
  for (const session of [undefined, 5]) {
    const shown = await header(session);
    expect(screen.getByTestId('camera-dot')).toBeInTheDocument();
    expect(trigger()).toBeNull();
    expect(shown.container.querySelector('.sk-avatar')).toBeNull();
  }
});

it('mgca_c4b_nobody_chosen', async () => {
  kept = { ...SETTINGS, current: null };
  for (const session of [undefined, 5]) {
    await header(session);
    const mark = trigger()?.querySelector('.sk-avatar') as HTMLElement;
    expect(mark.querySelectorAll('svg')).toHaveLength(1);
    expect(mark.textContent).toBe('');
    expect(screen.getByRole('button', { name: "Who's shooting?" })).toBe(trigger());
  }
});

it('mgca_c4c_the_initial_of_who_is_shooting', async () => {
  for (const session of [undefined, 5]) {
    await header(session);
    expect(trigger()?.querySelector('.sk-avatar')?.textContent).toBe('P');
    expect(screen.getByRole('button', { name: "Who's shooting: photographer-a" })).toBe(trigger());
  }
});

it('mgca_c4d_follows_the_kept_settings', async () => {
  await header();
  expect(triggerName()).toBe("Who's shooting: photographer-a");
  kept = { ...SETTINGS, current: 'wrk-b' };
  await workChanged();
  expect(triggerName()).toBe("Who's shooting: photographer-b");
  expect(screen.getByRole('button', { name: "Who's shooting: photographer-b" })).toBe(trigger());
  expect(workPhotographerSet).not.toHaveBeenCalled();
});

// ── C5: who is shooting ──────────────────────────────────────────────────────────────────────────────────────────────

it('mgca_c5a_the_panel_entries', async () => {
  const menu = await panel({ state: 'idle' });
  expect(entries(menu)).toEqual([
    "label Who's shooting?", 'photographer-a (checked)', 'photographer-b (not checked)', 'Nobody (not checked)', 'separator', 'item Manager settings',
  ]);
});

it('mgca_c5b_one_photographer_has_no_nobody', async () => {
  const menu = await panel({ state: 'idle' }, { photographers: [A] });
  expect(entries(menu)).toEqual(["label Who's shooting?", 'photographer-a (checked)', 'separator', 'item Manager settings']);
  expect(within(menu).queryByText('Nobody')).toBeNull();
});

it('mgca_c5c_picking', async () => {
  const menu = await panel({ state: 'idle' });
  fireEvent.click(item(menu, 'photographer-b'));
  expect(vi.mocked(workPhotographerSet).mock.calls).toEqual([['wrk-b']]);
  await waitFor(() => expect(triggerName()).toBe("Who's shooting: photographer-b"));
  // The answer is kept as the settings: nothing asked them again.
  expect(windowClient().getQueryData(qk.workSettings())).toEqual({ ...SETTINGS, current: 'wrk-b' });
  expect(workSettingsGet).toHaveBeenCalledTimes(1);
  expect(workPhotographerSet).toHaveBeenCalledTimes(1);
});

it('mgca_c5d_nobody', async () => {
  const menu = await panel({ state: 'idle' });
  fireEvent.click(item(menu, 'Nobody'));
  expect(vi.mocked(workPhotographerSet).mock.calls).toEqual([[null]]);
  await waitFor(() => expect(triggerName()).toBe("Who's shooting?"));
  const mark = trigger()?.querySelector('.sk-avatar') as HTMLElement;
  expect(mark.querySelectorAll('svg')).toHaveLength(1);
  expect(mark.textContent).toBe('');
});

it('mgca_c5e_no_photographer_listed', async () => {
  await avatar({ state: 'idle' }, { photographers: [], current: null });
  const mark = trigger()?.querySelector('.sk-avatar') as HTMLElement;
  expect(mark.querySelectorAll('svg')).toHaveLength(1);
  expect(mark.textContent).toBe('');
  const menu = await open();
  expect(entries(menu)).toEqual(['item Manager settings']);
  expect(menu.textContent).not.toContain("Who's shooting?");
  expect(menu.textContent).not.toContain('Nobody');
});

// ── C6: the state in words ───────────────────────────────────────────────────────────────────────────────────────────

it('mgca_c6a_tracking', async () => {
  const rows: [Partial<WorkState>, string, string][] = [
    [TRACKING, 'Tracking · PSMT-01', 'ok'],
    [{ ...TRACKING, kind: 'published' }, 'Tracking · PSMT-01 · published', 'ok'],
    [{ ...TRACKING, note: 'no_task' }, 'Tracking · PSMT-01 · no Photography task', 'warn'],
    [{ ...TRACKING, note: 'cannot_tell' }, "Tracking · PSMT-01 · Manager can't tell which item", 'warn'],
  ];
  for (const [state, text, toned] of rows) {
    const menu = await panel(state);
    expect(pill(menu)).toHaveClass('sk-status-pill');
    expect(block(menu)).toContainElement(pill(menu));
    expect(words(menu)).toBe(text);
    expect(tone(menu)).toBe(toned);
  }
});

it('mgca_c6b_idle_has_no_state_block', async () => {
  const menu = await panel({ state: 'idle' });
  expect(pill(menu)).toBeNull();
  expect(block(menu)).toBeNull();
  expect([...menu.children].map(child => child.getAttribute('role') ?? child.className)).toEqual(['sk-menu-caption', 'menuitemcheckbox', 'menuitemcheckbox', 'menuitemcheckbox', 'separator', 'menuitem']);
});

it('mgca_c6c_off', async () => {
  const rows: [Partial<WorkState>, string, string][] = [
    [{ state: 'off', note: null }, 'Time tracking off', 'neutral'],
    [{ state: 'off', note: 'disabled' }, 'Time tracking off', 'neutral'],
    [{ state: 'off', note: 'not_configured' }, 'Time tracking off', 'neutral'],
    [{ state: 'off', note: 'key_refused' }, 'Time tracking unavailable', 'error'],
    [{ state: 'wake_refused' }, 'Time tracking unavailable', 'error'],
  ];
  for (const [state, text, toned] of rows) {
    const menu = await panel(state);
    expect(words(menu), JSON.stringify(state)).toBe(text);
    expect(tone(menu), JSON.stringify(state)).toBe(toned);
  }
});

it('mgca_c6d_the_other_plain_states', async () => {
  const rows: [string, string, string][] = [
    ['offline', 'Time tracking offline', 'warn'],
    ['not_ready', 'Manager is not ready yet', 'warn'],
    ['unavailable', 'Manager unavailable', 'error'],
    ['wake_too_long', 'Manager is taking too long to start', 'error'],
  ];
  for (const [state, text, toned] of rows) {
    const menu = await panel({ state });
    expect(words(menu), state).toBe(text);
    expect(tone(menu), state).toBe(toned);
    expect(detail(menu), state).toBeNull();
  }
});

it('mgca_c6e_waking_and_failing', async () => {
  let menu = await panel({ state: 'waking', phase: 'server' });
  expect([words(menu), tone(menu), detail(menu)]).toEqual([WAKING_TEXT, 'busy', 'Starting the server']);
  menu = await panel({ state: 'waking', phase: null });
  expect([words(menu), tone(menu), detail(menu)]).toEqual([WAKING_TEXT, 'busy', 'Starting…']);
  menu = await panel({ state: 'wake_failed', needs_operator: true });
  expect([words(menu), tone(menu), detail(menu)]).toEqual(["Manager couldn't start", 'error', 'contact the Manager admin']);
});

it('mgca_c6f_announced_politely', async () => {
  const menu = await panel({ state: 'stopped_in_manager' });
  const status = within(menu).getByRole('status');
  expect(status).toHaveAttribute('aria-live', 'polite');
  expect(status.textContent).toBe('Tracking was stopped in Manager');
});

// ── C7: the state's action is the first item ─────────────────────────────────────────────────────────────────────────

it('mgca_c7a_the_action_item', async () => {
  let menu = await panel({ state: 'stopped_in_manager' });
  expect(items(menu)[0].textContent).toBe('Continue');
  fireEvent.click(items(menu)[0]);
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
  expect(workWakeRetry).not.toHaveBeenCalled();

  vi.mocked(workContinue).mockClear();
  menu = await panel({ state: 'superseded' });
  expect(items(menu)[0].textContent).toBe('Track here');
  fireEvent.click(items(menu)[0]);
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
  expect(workWakeRetry).not.toHaveBeenCalled();

  vi.mocked(workContinue).mockClear();
  menu = await panel({ state: 'wake_failed' });
  expect(items(menu)[0].textContent).toBe('Try again');
  fireEvent.click(items(menu)[0]);
  expect(vi.mocked(workWakeRetry).mock.calls).toEqual([[]]);
  expect(workContinue).not.toHaveBeenCalled();
});

it('mgca_c7b_no_action_item', async () => {
  const states: Partial<WorkState>[] = [TRACKING, { state: 'off', note: 'disabled' }, { state: 'off', note: 'key_refused' }, { state: 'offline' }];
  for (const state of states) {
    vi.mocked(openSettingsSection).mockClear();
    const menu = await panel(state);
    expect(items(menu).map(entry => entry.textContent), JSON.stringify(state)).toEqual(['photographer-a', 'photographer-b', 'Nobody', 'Manager settings']);
    fireEvent.click(item(menu, 'Manager settings'));
    expect(vi.mocked(openSettingsSection).mock.calls).toEqual([['manager']]);
  }
  expect(workContinue).not.toHaveBeenCalled();
  expect(workWakeRetry).not.toHaveBeenCalled();
  expect(workPhotographerSet).not.toHaveBeenCalled();
});

it('mgca_c7c_by_keyboard', async () => {
  await avatar({ state: 'stopped_in_manager' });
  const button = trigger() as HTMLElement;
  button.focus();
  expect(button).toHaveFocus();
  fireEvent.keyDown(button, { key: 'Enter' });
  const menu = await screen.findByRole('menu');
  // Opened by the keyboard, the panel puts the focus on its first item, which is Continue: no arrow key is needed
  // (an ArrowDown here would leave it for the first photographer).
  await waitFor(() => expect(item(menu, 'Continue')).toHaveFocus());
  expect(items(menu)[0]).toBe(item(menu, 'Continue'));
  fireEvent.keyDown(item(menu, 'Continue'), { key: 'Enter' });
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
});

it('mgca_c7d_a_refused_action', async () => {
  vi.mocked(workContinue).mockRejectedValueOnce(new Error('boom'));
  let menu = await panel({ state: 'stopped_in_manager' });
  fireEvent.click(item(menu, 'Continue'));
  await waitFor(() => expect(vi.mocked(toast.error).mock.calls).toEqual([['Could not continue tracking: boom']]));

  vi.mocked(toast.error).mockClear();
  vi.mocked(workWakeRetry).mockRejectedValueOnce(new Error('boom'));
  menu = await panel({ state: 'wake_failed' });
  fireEvent.click(item(menu, 'Try again'));
  await waitFor(() => expect(vi.mocked(toast.error).mock.calls).toEqual([['Could not start Manager: boom']]));

  vi.mocked(toast.error).mockClear();
  vi.mocked(workPhotographerSet).mockRejectedValueOnce(new Error('boom'));
  menu = await panel({ state: 'idle' });
  fireEvent.click(item(menu, 'photographer-b'));
  await waitFor(() => expect(vi.mocked(toast.error).mock.calls).toEqual([["Could not change who's shooting: boom"]]));
  expect(triggerName()).toBe("Who's shooting: photographer-a");
});

// ── C8: the 4 s of "Tracking resumed"; no time computed ──────────────────────────────────────────────────────────────

/** Under fake timers: lets the answers in flight arrive and the window draw them; no time passes. */
async function settle() {
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
}
async function pass(ms: number) {
  await act(async () => { await vi.advanceTimersByTimeAsync(ms); });
}
/** Under fake timers: a fresh avatar for this state with its panel open. */
async function timedPanel(state: Partial<WorkState>, strict = false): Promise<HTMLElement> {
  cleanup();
  resetWindowClient();
  tracker = { ...BLANK, ...state };
  render(strict ? <StrictMode><ManagerAvatar /></StrictMode> : <ManagerAvatar />);
  await settle();
  press(trigger() as HTMLElement);
  await settle();
  return screen.getByRole('menu');
}
async function timedChange(state: Partial<WorkState>) {
  tracker = { ...BLANK, ...state };
  act(() => { events.handlers.get('work_changed')?.forEach(handler => handler({ payload: null })); });
  await settle();
}

it('mgca_c8a_resumed_for_four_seconds', async () => {
  vi.useFakeTimers();
  const menu = await timedPanel({ state: 'idle' });
  expect(pill(menu)).toBeNull();
  await timedChange({ state: 'resumed' });
  expect([words(menu), tone(menu)]).toEqual(['Tracking resumed', 'ok']);
  await pass(1000);
  await timedChange(TRACKING);
  expect([words(menu), tone(menu)]).toEqual(['Tracking resumed', 'ok']);
  // A second `resumed` inside the 4 s does not move their end.
  await pass(1000);
  await timedChange({ state: 'resumed' });
  await timedChange(TRACKING);
  expect(words(menu)).toBe('Tracking resumed');
  await pass(1999);
  expect(words(menu)).toBe('Tracking resumed');
  await pass(1);
  expect([words(menu), tone(menu)]).toEqual(['Tracking · PSMT-01', 'ok']);
  await pass(10_000);
  expect(words(menu)).toBe('Tracking · PSMT-01');
});

it('mgca_c8b_no_time_computed', async () => {
  vi.useFakeTimers();
  const intervals = vi.spyOn(globalThis, 'setInterval');
  const states: Partial<WorkState>[] = [
    TRACKING, { ...TRACKING, kind: 'published' }, { ...TRACKING, note: 'no_task' }, { ...TRACKING, note: 'cannot_tell' },
    { state: 'idle' },
    { state: 'off', note: null }, { state: 'off', note: 'disabled' }, { state: 'off', note: 'not_configured' }, { state: 'off', note: 'key_refused' }, { state: 'wake_refused' },
    { state: 'offline' }, { state: 'not_ready' }, { state: 'unavailable' }, { state: 'wake_too_long' },
    { state: 'waking', phase: 'server' }, { state: 'waking', phase: null }, { state: 'wake_failed', needs_operator: true },
    { state: 'stopped_in_manager' },
  ];
  for (const state of states) {
    const menu = await timedPanel(state);
    const before = menu.textContent ?? '';
    expect(before).toContain('Manager settings');
    expect(before, JSON.stringify(state)).not.toMatch(/\d\s*(?:min|:|h)/);
    // No timer waits: nothing here counts.
    expect(vi.getTimerCount(), JSON.stringify(state)).toBe(0);
    await pass(10 * 60 * 1000);
    expect(menu.textContent).toBe(before);
    expect(vi.getTimerCount()).toBe(0);
  }
  // The one timer there is: the 4 s of "Tracking resumed".
  const menu = await timedPanel({ state: 'resumed' });
  expect(words(menu)).toBe('Tracking resumed');
  expect(vi.getTimerCount()).toBe(1);
  await pass(10 * 60 * 1000);
  expect(vi.getTimerCount()).toBe(0);
  expect(menu.textContent).not.toMatch(/\d\s*(?:min|:|h)/);
  expect(intervals).not.toHaveBeenCalled();
});

it('mgca_c8c_strict_mode', async () => {
  vi.useFakeTimers();
  const menu = await timedPanel({ state: 'resumed' }, true);
  expect(words(menu)).toBe('Tracking resumed');
  await timedChange(TRACKING);
  expect(words(menu)).toBe('Tracking resumed');
  await pass(4000);
  expect(words(menu)).toBe('Tracking · PSMT-01');
});

// ── C9: the dot ──────────────────────────────────────────────────────────────────────────────────────────────────────

it('mgca_c9a_the_dot_when_something_is_wrong', async () => {
  const states: Partial<WorkState>[] = [
    { state: 'off', note: 'key_refused' }, { state: 'off', note: 'worker_refused' }, { state: 'off', note: 'reason_refused' }, { state: 'off', note: 'invalid_request' },
    { state: 'wake_refused' }, { state: 'offline' }, { state: 'wake_failed' }, { state: 'wake_too_long' }, { state: 'unavailable' },
  ];
  for (const state of states) {
    await avatar(state, { photographers: [A], held: [] });
    expect(dots(), JSON.stringify(state)).toBe(1);
    expect(triggerName(), JSON.stringify(state)).toBe(`Who's shooting: photographer-a${ATTENTION}`);
    expect(screen.getByRole('button', { name: `Who's shooting: photographer-a${ATTENTION}` })).toBe(trigger());
  }
});

it('mgca_c9b_no_dot', async () => {
  const states: Partial<WorkState>[] = [
    { state: 'off', note: null }, { state: 'off', note: 'disabled' }, { state: 'off', note: 'not_configured' }, { state: 'idle' },
    { state: 'waking', phase: 'server' }, { state: 'superseded' }, TRACKING, { state: 'resumed' }, { state: 'stopped_in_manager' },
    { state: 'not_ready' }, { ...TRACKING, note: 'no_task' },
  ];
  for (const state of states) {
    await avatar(state, { photographers: [A], held: [] });
    expect(dots(), JSON.stringify(state)).toBe(0);
    expect(triggerName(), JSON.stringify(state)).toBe("Who's shooting: photographer-a");
  }
});

it('mgca_c9c_held_completions', async () => {
  const row = { sku: 'PSMT-02', reason: 'item_unclear' };
  const menu = await panel(TRACKING, { photographers: [A], held: [row] });
  /** The state block's lines under each other: the pill's words, then what follows. */
  const lines = () => [words(menu), ...[...(block(menu)?.querySelectorAll('.mg-panel-held') ?? [])].map(line => line.textContent)];
  expect(dots()).toBe(1);
  expect(lines()).toEqual(['Tracking · PSMT-01', '1 completion waiting']);
  expect((pill(menu) as HTMLElement).compareDocumentPosition(within(menu).getByText('1 completion waiting')) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();

  kept = { ...kept, held: [row, { sku: 'PSMT-03', reason: 'key_refused' }] };
  await workChanged();
  expect(dots()).toBe(1);
  expect(lines()).toEqual(['Tracking · PSMT-01', '2 completions waiting']);

  kept = { ...kept, held: [] };
  await workChanged();
  expect(dots()).toBe(0);
  expect(lines()).toEqual(['Tracking · PSMT-01']);
  expect(menu.textContent).not.toContain('waiting');
  expect(triggerName()).toBe("Who's shooting: photographer-a");
});

it('mgca_c9d_the_dot_follows_the_state', async () => {
  await avatar({ state: 'offline' }, { photographers: [A] });
  expect(dots()).toBe(1);
  tracker = { ...BLANK, ...TRACKING };
  await workChanged();
  expect(dots()).toBe(0);
  expect(triggerName()).toBe("Who's shooting: photographer-a");
  expect(workState).toHaveBeenCalledTimes(2);
});
