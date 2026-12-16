import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/illustrations', () => ({
  illustratorSettingsGet: vi.fn(), illustratorSettingsSave: vi.fn(), illustratorExamples: vi.fn(), illustratorExampleAdd: vi.fn(), pickStyleExample: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustratorExamples, illustratorSettingsGet, illustratorSettingsSave } from '@/services/illustrations';
import { IllustratorSection, type IllustratorSettings } from '../IllustratorSection';

const TITLE = 'Use the local drawing when the AI drawing cannot be made';
const SUB = 'Off: the drawing waits for Redraw. The local drawing is a rough outline.';

/** Settings as an engine from before UCa answers them: no `local_fallback` field at all. */
const slot = (): IllustratorSettings => ({
  auto: true, needs_approval: true, max_corrections: 5,
  export: { shape: '1:1' },
  style: { instruction: 'House style.', examples: [] },
  models: { style: { model: 'gpt-image-2', quality: 'medium' }, check: { model: 'gpt-5.4-mini', effort: 'low' }, spots: { model: 'gpt-5.4-mini', effort: 'low' } },
  prices: [],
});
let stored: IllustratorSettings;

beforeEach(() => {
  stored = slot();
  vi.mocked(illustratorSettingsGet).mockImplementation(async () => stored);
  vi.mocked(illustratorSettingsSave).mockImplementation(async patch => { stored = { ...stored, ...patch } as IllustratorSettings; return stored; });
  vi.mocked(illustratorExamples).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('ucb_c1a_local_drawing_switch_off_when_missing', async () => {
  render(<IllustratorSection active />);
  const toggle = await screen.findByRole('switch', { name: TITLE });
  expect(toggle).toHaveAttribute('aria-checked', 'false');
  const row = toggle.closest('.illustrator-row') as HTMLElement;
  expect(row).toHaveTextContent(TITLE);
  expect(row).toHaveTextContent(SUB);
});

it('ucb_c1b_turning_it_on_saves_and_shows_the_answer_a_refusal_shows_in_the_row', async () => {
  render(<IllustratorSection active />);
  const toggle = await screen.findByRole('switch', { name: TITLE });
  await act(async () => { fireEvent.click(toggle); });
  expect(vi.mocked(illustratorSettingsSave).mock.calls).toEqual([[{ local_fallback: true }]]);
  expect(screen.getByRole('switch', { name: TITLE })).toHaveAttribute('aria-checked', 'true');

  // The answer decides what is shown: an engine answering off shows off.
  vi.mocked(illustratorSettingsSave).mockImplementationOnce(async () => ({ ...stored, local_fallback: true }));
  vi.mocked(illustratorSettingsSave).mockRejectedValueOnce({ code: 'invalid_value', message: 'invalid_value: local_fallback must be true or false' });
  await act(async () => { fireEvent.click(screen.getByRole('switch', { name: TITLE })); });
  expect(screen.getByRole('switch', { name: TITLE })).toHaveAttribute('aria-checked', 'true');
  await act(async () => { fireEvent.click(screen.getByRole('switch', { name: TITLE })); });
  const row = screen.getByRole('switch', { name: TITLE }).closest('.illustrator-row') as HTMLElement;
  expect(row.querySelector('[role="alert"]')).toHaveTextContent('invalid_value: local_fallback must be true or false');
  expect(screen.getByRole('switch', { name: TITLE })).toHaveAttribute('aria-checked', 'true');
});
