import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { RedoStatus } from '@/services/illustrations';

// DS10·C4–C6 (plan DS10_illustrator_screens; book 08D MC-DI11, §32 points 1 and 12): Settings › Illustrator has no
// Exported shape and has Redo published drawings, its progress, how it ended and the sessions that need attention.

const redoListeners: Array<() => void> = [];
vi.mock('@/services/illustrations', () => ({
  illustratorSettingsGet: vi.fn(), illustratorSettingsSave: vi.fn(), illustratorExamples: vi.fn(async () => []), illustrationUrl: (path: string) => path,
  illustratorRedoPublished: vi.fn(), illustratorRedoStatus: vi.fn(),
  onIllustratorRedoChanged: vi.fn(async (handler: () => void) => { redoListeners.push(handler); return () => undefined; }),
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustratorRedoPublished, illustratorRedoStatus, illustratorSettingsGet, illustratorSettingsSave } from '@/services/illustrations';
import { IllustratorSection } from '../IllustratorSection';
import { RedoPublished } from '../RedoPublished';

const IDLE: RedoStatus = { running: false, total: 0, redone: 0, attention: [] };
const TEAK = { session_id: 41, title: 'Teak sideboard', needs: ['Side: Waiting for measurements: Depth', 'Top: Set up this view in Settings › Views'] };
/** What the Mac answers now, and its message that the pass moved on. */
let mac: RedoStatus;
const moves = async (next: RedoStatus) => { mac = next; await act(async () => { redoListeners.forEach(listener => listener()); }); };

/** The engine's settings with a shape an earlier version stored. */
const stored = {
  auto: true, needs_approval: true, max_corrections: 5, export: { shape: '4:5' }, style: { instruction: 'House', examples: [] },
  models: { style: { model: 'm', quality: 'low' }, check: { model: 'm', effort: 'low' }, spots: { model: 'm', effort: 'low' } }, prices: [],
};

beforeEach(() => {
  redoListeners.length = 0;
  mac = IDLE;
  window.location.hash = '#/settings';
  vi.mocked(illustratorRedoStatus).mockImplementation(async () => mac);
  vi.mocked(illustratorRedoPublished).mockImplementation(async () => { mac = { ...IDLE, running: true }; });
  vi.mocked(illustratorSettingsGet).mockResolvedValue(stored);
  vi.mocked(illustratorSettingsSave).mockImplementation(async patch => ({ ...stored, ...patch }));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); window.location.hash = ''; });

it('ds10_c4_no_exported_shape_and_another_setting_saves_without_it', async () => {
  render(<IllustratorSection active />);
  const auto = await screen.findByRole('switch', { name: 'Draw automatically' });
  expect(screen.queryByText('Exported shape')).toBeNull();
  expect(screen.queryByRole('combobox', { name: 'Exported shape' })).toBeNull();
  fireEvent.click(auto);
  await waitFor(() => expect(vi.mocked(illustratorSettingsSave).mock.calls).toEqual([[{ auto: false }]]));
  expect(await screen.findByRole('button', { name: 'Redo published drawings' })).toBeEnabled();
});

it('ds10_c5_one_press_shows_the_progress_and_ends_with_the_counts', async () => {
  render(<RedoPublished />);
  const button = await screen.findByRole('button', { name: 'Redo published drawings' });
  expect(screen.queryByRole('status')).toBeNull();
  fireEvent.click(button);
  fireEvent.click(button);
  // Until the Mac has counted the sessions there is no "0 of 0".
  await waitFor(() => expect(button).toHaveTextContent('Looking…'));
  expect(button).toBeDisabled();

  await moves({ running: true, total: 4, redone: 1, attention: [TEAK] });
  await waitFor(() => expect(button).toHaveTextContent(/^2 of 4$/));
  expect(button).toBeDisabled();
  expect(screen.queryByRole('status')).toBeNull();

  await moves({ running: false, total: 4, redone: 3, attention: [TEAK] });
  expect(await screen.findByRole('status')).toHaveTextContent(/^3 redone, 1 need attention$/);
  expect(button).toHaveTextContent('Redo published drawings');
  expect(button).toBeEnabled();
  expect(illustratorRedoPublished).toHaveBeenCalledTimes(1);
});

it('ds10_c6_each_session_that_needs_attention_is_listed_and_opens', async () => {
  mac = { running: false, total: 4, redone: 2, attention: [TEAK, { session_id: 52, title: 'Round table', needs: ['Publishing now'] }] };
  render(<RedoPublished />);
  const list = await screen.findByRole('list', { name: 'Need attention' });
  const rows = within(list).getAllByRole('listitem');
  expect(rows.map(row => Array.from(row.querySelectorAll('b, span')).map(part => part.textContent))).toEqual([
    ['Teak sideboard', 'Side: Waiting for measurements: Depth', 'Top: Set up this view in Settings › Views'],
    ['Round table', 'Publishing now'],
  ]);
  fireEvent.click(within(rows[1]).getByRole('button'));
  expect(window.location.hash).toBe('#/session/52');
});
