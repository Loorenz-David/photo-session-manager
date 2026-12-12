import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkState } from '@/services/work';

// MG5·U1 (plan MG5_time_indicator; book 09D §6.4, §6.7, card 7; master_plan_manager.md §4.9, §6 D3–D5): the header's
// time indicator. Rows MG5·C1–C5, at the rendered `<TimeIndicator />`; the commands are mocked at `services/work.ts`,
// the Mac's messages at Tauri's `listen`. No network.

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
vi.mock('@/services/work', () => ({ workSettingsGet: vi.fn(), workState: vi.fn(), workContinue: vi.fn(async () => undefined), workWakeRetry: vi.fn(async () => undefined) }));
vi.mock('@/features/settings/SettingsNav', () => ({ openSettingsSection: vi.fn() }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), loading: vi.fn() } }));

import { TimeIndicator } from '../TimeIndicator';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { resetWindowClient, stopWindowBridge } from '@/lib/query';
import { workContinue, workState, workWakeRetry } from '@/services/work';

const BLANK: WorkState = { state: 'idle', sku: null, kind: null, note: null, phase: null, needs_operator: false, photographer: null };
const TRACKING: WorkState = { ...BLANK, state: 'tracking', sku: 'PSMT-01', kind: 'task' };
const WAKING_TEXT = 'Starting Manager… time tracking starts when it is ready';

/** What the Mac answers `work_state` with in this test. */
let held: WorkState;
beforeEach(() => {
  vi.useFakeTimers();
  held = BLANK;
  vi.mocked(workState).mockImplementation(async () => held);
});
afterEach(() => {
  cleanup();
  stopWindowBridge();
  resetWindowClient();
  vi.clearAllMocks();
  events.handlers.clear();
  vi.useRealTimers();
});

/** Lets the answers in flight arrive and the window draw them; no time passes. */
async function settle() {
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
}
async function pass(ms: number) {
  await act(async () => { await vi.advanceTimersByTimeAsync(ms); });
}
/** The indicator on screen for `state`; the earlier one is taken away first. */
async function show(state: Partial<WorkState>) {
  cleanup();
  resetWindowClient();
  held = { ...BLANK, ...state };
  const shown = render(<TimeIndicator />);
  await settle();
  expect(workState).toHaveBeenCalled();
  return shown;
}
/** The Mac says `work_changed`, having moved on to `state`. */
async function workChanged(state: Partial<WorkState>) {
  held = { ...BLANK, ...state };
  act(() => { events.handlers.get('work_changed')?.forEach(handler => handler({ payload: null })); });
  await settle();
}
const pill = () => screen.getByRole('status');
const text = () => pill().querySelector('.sk-status-text')?.textContent;
const tone = () => pill().getAttribute('data-tone');
const detail = () => document.querySelector('.sk-status-detail')?.textContent ?? null;
const buttons = () => screen.queryAllByRole('button').map(button => button.textContent);

it('mg5_c1a_tracking_task_work', async () => {
  await show(TRACKING);
  expect(text()).toBe('Tracking · PSMT-01');
  expect(tone()).toBe('ok');
  expect(buttons()).toEqual([]);
});

it('mg5_c1b_published_item_work', async () => {
  await show({ ...TRACKING, kind: 'published' });
  expect(text()).toBe('Tracking · PSMT-01 · published');
  expect(tone()).toBe('ok');
  expect(buttons()).toEqual([]);
});

it('mg5_c1c_the_notes', async () => {
  await show({ state: 'tracking', sku: 'PSMT-04', kind: 'published', note: 'no_task' });
  expect(text()).toBe('Tracking · PSMT-04 · no Photography task');
  expect(tone()).toBe('warn');
  await show({ state: 'tracking', sku: 'PSMT-02', kind: 'published', note: 'cannot_tell' });
  expect(text()).toBe("Tracking · PSMT-02 · Manager can't tell which item");
  expect(tone()).toBe('warn');
  expect(buttons()).toEqual([]);
});

it('mg5_c1d_idle_shows_nothing', async () => {
  const shown = await show({ state: 'idle' });
  expect(await vi.mocked(workState).mock.results[0].value).toEqual(held);
  expect(shown.container).toBeEmptyDOMElement();
});

it('mg5_c2a_resumed_for_four_seconds', async () => {
  await show({ state: 'resumed' });
  expect(text()).toBe('Tracking resumed');
  // The Mac's state has already moved on; the words stay for their 4 s.
  await workChanged(TRACKING);
  expect(text()).toBe('Tracking resumed');
  await pass(3999);
  expect(text()).toBe('Tracking resumed');
  await pass(1);
  expect(text()).toBe('Tracking · PSMT-01');
});

it('mg5_c2b_stopped_in_manager', async () => {
  await show({ state: 'stopped_in_manager' });
  expect(text()).toBe('Tracking was stopped in Manager');
  expect(buttons()).toEqual(['Continue']);
  expect(workContinue).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Continue' }));
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
  expect(workWakeRetry).not.toHaveBeenCalled();
});

it('mg5_c2c_another_device', async () => {
  await show({ state: 'superseded' });
  expect(text()).toBe('Continued on another device');
  expect(buttons()).toEqual(['Track here']);
  fireEvent.click(screen.getByRole('button', { name: 'Track here' }));
  expect(vi.mocked(workContinue).mock.calls).toEqual([[]]);
  expect(workWakeRetry).not.toHaveBeenCalled();
});

it('mg5_c3a_offline_and_not_ready', async () => {
  await show({ state: 'offline' });
  expect(text()).toBe('Time tracking offline');
  expect(tone()).toBe('warn');
  expect(buttons()).toEqual([]);
  await show({ state: 'not_ready' });
  expect(text()).toBe('Manager is not ready yet');
  expect(tone()).toBe('warn');
  expect(buttons()).toEqual([]);
});

it('mg5_c3b_unavailable_refused', async () => {
  const refused: Partial<WorkState>[] = [
    { state: 'off', note: 'key_refused' }, { state: 'off', note: 'worker_refused' }, { state: 'off', note: 'reason_refused' },
    { state: 'off', note: 'invalid_request' }, { state: 'wake_refused' },
  ];
  for (const [index, state] of refused.entries()) {
    await show(state);
    expect(text()).toBe('Time tracking unavailable');
    expect(tone()).toBe('error');
    expect(buttons()).toEqual(['Settings']);
    fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
    expect(vi.mocked(openSettingsSection).mock.calls).toEqual(Array(index + 1).fill(['manager']));
  }
  expect(workContinue).not.toHaveBeenCalled();
});

it('mg5_c3c_off', async () => {
  for (const [index, note] of ['disabled', 'not_configured'].entries()) {
    await show({ state: 'off', note });
    expect(text()).toBe('Time tracking off');
    expect(tone()).toBe('neutral');
    expect(openSettingsSection).toHaveBeenCalledTimes(index);
    fireEvent.click(screen.getByText('Time tracking off'));
    expect(vi.mocked(openSettingsSection).mock.calls).toEqual(Array(index + 1).fill(['manager']));
  }
});

it('mg5_c4a_waking_with_its_phase', async () => {
  const phases: [string | null, string][] = [
    ['database', 'Starting the database'], ['server', 'Starting the server'], ['application', 'Starting Manager'],
    ['health_check', 'Final checks'], [null, 'Starting…'],
  ];
  for (const [phase, words] of phases) {
    await show({ state: 'waking', phase });
    expect(text()).toBe(WAKING_TEXT);
    expect(detail()).toBe(words);
    expect(tone()).toBe('busy');
    expect(buttons()).toEqual([]);
  }
});

it('mg5_c4b_wake_failed', async () => {
  await show({ state: 'wake_failed', needs_operator: false });
  expect(text()).toBe("Manager couldn't start");
  expect(detail()).toBeNull();
  expect(buttons()).toEqual(['Try again']);
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(vi.mocked(workWakeRetry).mock.calls).toEqual([[]]);
  expect(workContinue).not.toHaveBeenCalled();
  await show({ state: 'wake_failed', needs_operator: true });
  expect(text()).toBe("Manager couldn't start");
  expect(detail()).toBe('contact the Manager admin');
  expect(buttons()).toEqual(['Try again']);
});

it('mg5_c4c_too_long_and_unknown', async () => {
  await show({ state: 'wake_too_long' });
  expect(text()).toBe('Manager is taking too long to start');
  expect(tone()).toBe('error');
  expect(buttons()).toEqual([]);
  await show({ state: 'unavailable' });
  expect(text()).toBe('Manager unavailable');
  expect(tone()).toBe('error');
  expect(buttons()).toEqual([]);
});

it('mg5_c5a_follows_the_backend', async () => {
  const shown = await show({ state: 'idle' });
  expect(shown.container).toBeEmptyDOMElement();
  await workChanged(TRACKING);
  expect(text()).toBe('Tracking · PSMT-01');
  expect(workState).toHaveBeenCalledTimes(2);
});

it('mg5_c5b_no_time_computed', async () => {
  const intervals = vi.spyOn(globalThis, 'setInterval');
  const states: Partial<WorkState>[] = [
    TRACKING, { ...TRACKING, kind: 'published' }, { ...TRACKING, note: 'no_task' }, { ...TRACKING, note: 'cannot_tell' },
    { state: 'resumed' }, { state: 'stopped_in_manager' }, { state: 'superseded' }, { state: 'offline' }, { state: 'not_ready' },
    { state: 'waking', phase: 'database' }, { state: 'wake_failed', needs_operator: true }, { state: 'wake_too_long' },
    { state: 'wake_refused' }, { state: 'unavailable' }, { state: 'off', note: 'disabled' }, { state: 'off', note: 'key_refused' },
  ];
  for (const state of states) {
    const shown = await show(state);
    const before = shown.container.textContent ?? '';
    expect(before).not.toBe('');
    expect(before.split('PSMT-01').join('')).not.toMatch(/\d/);
    await pass(5 * 60 * 1000);
    // Five minutes on, the same words: nothing counts.
    expect(shown.container.textContent).toBe(before);
    expect(vi.getTimerCount()).toBe(0);
  }
  expect(intervals).not.toHaveBeenCalled();
  expect(workState).toHaveBeenCalledTimes(states.length);
});

it('mg5_c5c_long_sku', async () => {
  const sku = 'PSMT-'.padEnd(60, 'X');
  expect(sku).toHaveLength(60);
  await show({ ...TRACKING, sku });
  const full = `Tracking · ${sku}`;
  // One line with the kit's ellipsis: the whole text is the single `.sk-status-text` (nowrap, ellipsis in kit.css).
  expect(document.querySelectorAll('.sk-status-text')).toHaveLength(1);
  expect(text()).toBe(full);
  expect(screen.getByTitle(full)).toContainElement(pill());
});
